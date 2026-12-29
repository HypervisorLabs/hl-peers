# Changelog — hl-peers (Python)

## Unreleased

## 1.3.1 — 2026-12-29

- No change besides the version, which all four packages share.

## 1.3.0 — 2026-12-29

- The `mempool` fields the API no longer sends are gone: `last_checked`,
  `first_frame_ms` and `source`. Read `serves` instead. **Breaking if your code
  names one of them.** `last_tx_seen` is new, but like `verdict`,
  `last_confirmed` and `last_attempted` it is deprecated and always null.
- `auction` gains `label`, the status as display text.
- `update_gossip_config(try_new_peers=…)` and `gossip update --try-new-peers` /
  `--no-try-new-peers` now reach the file. They were ignored without a warning.
- `update_gossip_config` and `gossip update` raise `Invalid` on `chain`, and write
  nothing, when the peers are for another chain than the config: a Testnet file
  could end up with Mainnet roots only.
- `save` keeps the owner and group of an existing file and of its backup, and
  warns `owner_not_preserved` where the system does not allow it.
- Two saves with `backup=True` in one second keep both backups; the second is
  named `….1.bak`.
- An API key with a trailing line ending works, and one with a control or
  non-ASCII character inside is refused with `Invalid` on `api_key`. The error text used to quote the
  whole key.
- The default transport no longer follows redirects, so the API key never goes to
  another host. A `3xx` raises `HlPeersError`, as with the httpx transport.
- `gossip update --path FILE --stdout` starts from that file, so the output keeps
  what the file has besides the roots, and `--mode append` its roots. The path was
  ignored.
- `gossip update` with neither `--path` nor `--stdout` is a usage error. It wrote
  nothing and said `no change`.
- A response body cut short is a `TransportError` with the default transport too,
  and is retried when retries are on. A tier that is not a number is `Invalid`.
  The CLI reports a file it cannot read or write as an `Io` error with exit code 1.
- Packaging only: publishable from CI by `release.yml` (`RELEASING.md`).

## 1.2.0 — 2026-11-18

- `serves` now reflects recent confirmations; see field reference. The mempool
  object decodes `last_confirmed` and `last_attempted`.
- `PeerQuery.split_client_blocks()` for `format=gossip_config` (with `serves_mempool=true` the server
  defaults it to `true` and `try_new_peers` to `false`).
- Simplified the source fields; see field reference.
- **Testnet (beta)** — CLIENT_SPEC §10 D-U. A `network` option, the closed
  case-sensitive enum `"mainnet"` | `"testnet"`: `PeerQuery.network()` on
  `/peers` and `/peers/facets`, a `network=` keyword on `get_peer`,
  `network_map_graph` and `network_map_summary`, and a client-level default
  (`PeerApiClient(network=…)`, also on `AsyncPeerApiClient`); a per-call value
  wins. Unset sends no `network` key, so mainnet request URLs are unchanged. An
  out-of-enum value (`"Testnet"`, `"devnet"`) is `Invalid` with
  `parameter == "network"` before any request.
- Every result decodes the body's `network` (`"testnet"`, or `None` = mainnet):
  `PeerPage`, `PeerDetail`, `Facets` (via `Envelope.network`),
  `NetworkMapGraph` and `NetworkMapSummary`.
- `Peer.version` is documented as the node's hardfork version on testnet
  (an opaque string, `None` when not reported) and `None` on mainnet.
- `400 network-not-served` raises the existing `BadRequest` with
  `parameter == "network"`; no new error class.
- CLI: `--network mainnet|testnet` on `query`, `facets`, `peer` and
  `gossip update`.

## 1.1.0 — 2026-10-20 — Initial release

- `PeerApiClient` (stdlib `urllib`, zero runtime dependencies) and
  `AsyncPeerApiClient` (optional `[httpx]` extra) for `https://api.hypervisor.gg`:
  `list_peers`, `iter_peers`, `get_peer`, `facets`, `poll_peers`,
  `list_peers_as_gossip_config`, `network_map_graph`, `network_map_summary`.
- A typed, immutable `Query` builder with the presets `tier1()`, `sentries()`,
  `not_full(cc=…|region=…)` and `mempool_servers()`; closed-enum filters checked
  locally.
- Typed results: `Peer` (with `mempool`, `auction`, `city`), `PeerPage`,
  `PeerDetail`, `Facets`, `NetworkMapGraph` / `NetworkMapSummary` with
  `CityCluster`; unknown keys preserved in `extra`.
- An ETag cache, `RateLimit-*` / `API-Version` exposure on every result and
  error, a typed error hierarchy, and opt-in retries (off by default).
- `GossipConfig`: a pure, offline editor for `override_gossip_config.json` with
  byte-exact serialization, `validate()`, `merge_peers()`, `from_peers()` and an
  atomic `save()`; `update_gossip_config()` joins it to the client.
- The `hl-peers` CLI.
