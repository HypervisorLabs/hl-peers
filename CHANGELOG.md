# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
versions follow [SemVer](https://semver.org/), except that a field the API itself
no longer sends may leave the types in a minor version. Per-package entries are in
`elixir/CHANGELOG.md`, `typescript/CHANGELOG.md`, `rust/CHANGELOG.md` and
`python/CHANGELOG.md`.

## [Unreleased]

## [1.3.1] — 2026-12-29 — The TypeScript `hl-peers` command

- **TypeScript: the installed `hl-peers` command did nothing** and exited 0. It
  works now. The library was not affected.
- Python, Rust and Elixir: no change besides the version.

## [1.3.0] — 2026-12-29 — Fixes to `gossip update`, and today's API fields

All four packages move to 1.3.0. If you use `gossip update` or
`update_gossip_config`, please update.

Fixed:

- **A node meant to stay on fixed peers could keep looking for new ones.**
  `try_new_peers` was ignored when a config was updated (Python and Rust on every
  file, TypeScript on an existing file). Rust also ignored `n_gossip_peers`.
- **A Testnet config could be filled with Mainnet peers.** All four clients now
  refuse peers of another chain than the config, and write nothing.
- **The API key could follow a redirect to another host** (Python). Redirects are
  no longer followed.
- A badly formed API key is refused and never quoted in an error (all four clients).
- `gossip update --path FILE --stdout` starts from that file instead of ignoring
  it. Without `--path` or `--stdout` it is a usage error (Python and Rust).
- Python: a saved config keeps its owner and group, two backups in one second
  are both kept, and a cut-off answer or an unreadable file is a proper error.

Changed:

- `mempool` follows the API of today: read `serves` (`true`: seen sending mempool
  transactions in the last 7 days). `last_checked`, `first_frame_ms` and `source`
  are gone from the types, because the API no longer sends them. **Breaking if
  your code names one of them.** The other fields are always null.
- `auction` gains `label`, the status as display text.
- The OpenAPI copy, the fixtures and the docs match the API of 2026-12-29.
- Elixir: the lock file moves to `mint` and `hpax` versions with their published
  security fixes.
- Release automation: `.github/workflows/release.yml` publishes all four packages
  from CI on a `v*` tag, only when the `HL_PEERS_PUBLISH` repository variable
  and that registry's credential are present (`RELEASING.md`). The TypeScript
  package is no longer `private` and the Rust crate no longer `publish = false`.
  No library change.

## [1.2.0] — 2026-11-18 — Testnet (beta) and mempool freshness

All four packages move to 1.2.0.

- `serves` now reflects recent confirmations; see field reference. `mempool`
  gains `last_confirmed` and `last_attempted` in all four clients; `verdict` may
  be `served_previously`.
- `format=gossip_config`: new `split_client_blocks` query parameter in all four
  clients (`splitClientBlocks` / `split_client_blocks`). With
  `serves_mempool=true` the server defaults it to `true` and `try_new_peers` to
  `false`; an explicit value wins.
- Simplified the source fields; see field reference.
- **Testnet (beta).** All four clients take an optional `network` (`mainnet` |
  `testnet`) on every route, per call or as a client-wide default; unset sends
  nothing, so mainnet requests are unchanged. Envelopes decode `network`;
  testnet rows carry `version` (the node's hardfork version) and the same
  geo/ASN fields as mainnet. `400 network-not-served` is a `BadRequest` with
  `parameter: "network"`. The CLIs take `--network`. Known gaps are listed in
  `docs/concepts.md` ("Networks").
- Contract: `CLIENT_SPEC.md` §10 D-U, the `Network` parameter in
  `spec/peer-api-v1.openapi.yaml`, six testnet fixtures (`*_testnet`,
  `error_400_network_not_served`) and the matching `tools/cross_check`
  programmes.
- TypeScript example `typescript/examples/05-peer-management.ts`: the Peer API as
  part of your own peer management (scheduled candidate refresh, per-ASN and
  per-country diversity, checking the roots already in your file, one-at-a-time
  rotation with a floor and a backup, and poll timing with backoff). Executed
  against the fixtures by `test/examples.test.ts`. No library change.

## [1.1.0] — 2026-10-20 — Initial release

Client libraries for the Hyperliquid Peer API at `https://api.hypervisor.gg`, in
Elixir (`:hl_peers`), TypeScript (`hl-peers`), Rust (`hl-peers`) and Python
(`hl-peers`), all at 1.1.0 and all implementing one contract, `CLIENT_SPEC.md`.

- The query surface: `list_peers`, `iter_peers`, `get_peer`, `facets`,
  `network_map_graph` / `network_map_summary` and `list_peers_as_gossip_config`,
  with a typed query builder and the `tier1()`, `sentries()`, `not_full()` and
  `mempool_servers()` presets.
- Typed models for peers (including the `mempool` and `auction` signals and city
  clusters), envelopes, facets and the network map; unknown fields are kept.
- The `RateLimit-*` and `API-Version` headers on every result and error; a typed
  error taxonomy; an ETag cache; retries off by default.
- `GossipConfig`: an offline, deterministic editor for
  `override_gossip_config.json` with byte-identical output across the four
  languages, validation (including the refusal to write an empty root list) and an
  atomic `save`.
- An optional `hl-peers` CLI (TypeScript, Rust, Python).
- `spec/`: a redacted copy of the public OpenAPI document, the generated field
  list and the gossip-config JSON Schema.
- `fixtures/`: the language-neutral conformance suite (38 HTTP fixtures, 76 gossip
  cases), `tools/mock_server.py`, and `tools/cross_check`, the differential test
  that drives all four clients through one input set.
- MIT licence.
