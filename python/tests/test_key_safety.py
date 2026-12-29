"""The API key goes to the configured host and nowhere else: not into an error
message, and not to the target of a redirect. Loopback sockets only."""

from __future__ import annotations

import asyncio
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from typing import Any, Dict, Iterator, List, Mapping, Tuple

import pytest

from hl_peers import HlPeersError, Invalid, PeerApiClient
from hl_peers.transport import HttpResponse, UrllibTransport

KEY = "made-up-test-key"


class CaptureTransport:
    def __init__(self) -> None:
        self.headers: List[Mapping[str, str]] = []

    def request(
        self, method: str, url: str, headers: Mapping[str, str], timeout: float
    ) -> HttpResponse:
        self.headers.append(headers)
        return HttpResponse(200, {}, b'{"version": "v1", "available": true, "peers": []}')


# ---------------------------------------------------------------------------
# a badly formed key
# ---------------------------------------------------------------------------
@pytest.mark.parametrize("ending", ["\r", "\n", "\r\n", " "])
@pytest.mark.parametrize("source", ["argument", "environment"])
def test_a_stray_line_ending_is_stripped_from_the_key(ending: str, source: str) -> None:
    transport = CaptureTransport()
    kw: Dict[str, Any] = (
        {"api_key": KEY + ending, "env": {}}
        if source == "argument"
        else {"env": {"HL_PEER_API_KEY": KEY + ending}}
    )
    PeerApiClient("https://peers.test.invalid", transport=transport, **kw).list_peers()
    assert transport.headers[0]["Authorization"] == "Bearer " + KEY


def transports() -> List[Any]:
    out: List[Any] = [UrllibTransport()]
    try:
        from hl_peers.httpx_transport import HttpxTransport

        out.append(HttpxTransport())
    except ImportError:
        pass
    return out


@pytest.mark.parametrize("bad", ["\ufeff" + KEY, KEY + "\u2019", KEY + "\u00e9"])
def test_a_key_that_is_not_ascii_is_refused_without_quoting_it(bad: str) -> None:
    for transport in transports():
        client = PeerApiClient("http://127.0.0.1:9", api_key=bad, transport=transport, env={})
        with pytest.raises(Invalid) as excinfo:
            client.list_peers()
        assert excinfo.value.parameter == "api_key"
        assert KEY not in str(excinfo.value) and KEY not in repr(excinfo.value)


@pytest.mark.parametrize("control", ["\r", "\n", "\r\nX-Other: 1", "\x00", "\x0b", "\x7f"])
def test_a_control_character_inside_the_key_is_refused_without_quoting_it(control: str) -> None:
    bad = KEY + control + "tail"
    for transport in transports():
        client = PeerApiClient("http://127.0.0.1:9", api_key=bad, transport=transport, env={})
        with pytest.raises(HlPeersError) as excinfo:
            client.list_peers()
        assert isinstance(excinfo.value, Invalid)
        assert excinfo.value.parameter == "api_key"
        assert KEY not in str(excinfo.value) and KEY not in repr(excinfo.value)
        assert excinfo.value.__cause__ is None


def test_the_async_client_refuses_the_same_key() -> None:
    pytest.importorskip("httpx", reason="the [httpx] extra is not installed")
    from hl_peers import AsyncPeerApiClient

    async def main() -> None:
        async with AsyncPeerApiClient(
            "http://127.0.0.1:9", api_key=KEY + "\r\ntail", env={}
        ) as client:
            await client.list_peers()

    with pytest.raises(Invalid) as excinfo:
        asyncio.run(main())
    assert excinfo.value.parameter == "api_key"
    assert KEY not in str(excinfo.value)


# ---------------------------------------------------------------------------
# redirects
# ---------------------------------------------------------------------------
Seen = List[Mapping[str, str]]


@pytest.fixture
def two_hosts() -> Iterator[Tuple[str, Seen, Dict[str, Any]]]:
    """A server that redirects to a second server; what the second one saw."""
    seen: Seen = []
    setup: Dict[str, Any] = {"status": 302}

    class Target(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            seen.append(dict(self.headers.items()))
            body = b'{"version": "v1", "available": true, "peers": []}'
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args: Any) -> None:
            pass

    target = HTTPServer(("127.0.0.1", 0), Target)

    class Redirector(Target):
        def do_GET(self) -> None:
            self.send_response(setup["status"])
            self.send_header("Location", "http://localhost:%d/peers" % target.server_port)
            self.send_header("Content-Length", "0")
            self.end_headers()

    front = HTTPServer(("127.0.0.1", 0), Redirector)
    threads = [threading.Thread(target=s.serve_forever, daemon=True) for s in (target, front)]
    for thread in threads:
        thread.start()
    try:
        yield "http://127.0.0.1:%d" % front.server_port, seen, setup
    finally:
        for server in (front, target):
            server.shutdown()
            server.server_close()
        for thread in threads:
            thread.join(timeout=10)


@pytest.mark.parametrize("status", [301, 302, 303, 307, 308])
def test_a_redirect_is_an_error_and_never_carries_the_key_away(
    two_hosts: Tuple[str, Seen, Dict[str, Any]], status: int
) -> None:
    base_url, seen, setup = two_hosts
    setup["status"] = status
    client = PeerApiClient(base_url, api_key=KEY, env={})
    with pytest.raises(HlPeersError) as excinfo:
        client.list_peers()
    assert seen == []
    assert excinfo.value.status == status
    assert KEY not in str(excinfo.value)
