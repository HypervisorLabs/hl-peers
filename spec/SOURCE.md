# Where `peer-api-v1.openapi.yaml` comes from

`spec/peer-api-v1.openapi.yaml` is a copy of the producer's public Peer API
OpenAPI document, the one served at `https://api.hypervisor.gg/openapi.yaml`.

| fact | value |
|---|---|
| source | the public Peer API OpenAPI document, as served at `/openapi.yaml` |
| copied on | 2026-12-29 |
| `info.version` | `1.0.0` (the API document's own version, not the clients') |
| `info.license` | MIT, like the rest of this repository; the one field that differs from the source |

Four peer states the document no longer lists (`open`, `full`, `syncing`,
`listening`) are still accepted as a filter; `tools/gen_spec_fields.py` keeps them
in the generated field list.

## Refreshing the copy

The served document is written for the public, so the copy is taken as it is. The
one change is `info.license`, set to MIT.

```bash
curl -s https://api.hypervisor.gg/openapi.yaml > spec/peer-api-v1.openapi.yaml
# set info.license to MIT
npx --yes @redocly/cli@latest lint spec/peer-api-v1.openapi.yaml
python3 tools/gen_spec_fields.py && python3 tools/gen_fixtures.py && python3 tools/check_fixtures.py
```

Never hand-edit the copy for *content*. If the spec is wrong, it is fixed at the
source and re-copied. If the spec is *ambiguous* for a client author, the
resolution belongs in `CLIENT_SPEC.md` §10 "Resolved ambiguities", not in this
file.

## Status

The API is live at `https://api.hypervisor.gg` (the clients' default base URL).
The document lists that host in `servers`, its problem `type` URIs and
`signup_url`; clients match problem types by their last path segment, so the host
does not matter to them. Every client is tested against `fixtures/` and
`tools/mock_server.py` only — the default test run never touches the network.
