# Changelog — `hl-peers` (Rust)

The contract is [`CLIENT_SPEC.md`](../CLIENT_SPEC.md).

## Unreleased

## 1.3.1 — 2026-12-29

- No change besides the version, which all four packages share.

## 1.3.0 — 2026-12-29

- The `mempool` fields the API no longer sends are gone: `last_checked`,
  `first_frame_ms` and `source`. Read `serves` instead. **Breaking if your code
  names one of them.** `last_tx_seen` is new, but like `verdict`,
  `last_confirmed` and `last_attempted` it is deprecated and always null.
- `auction` gains `label`, the status as display text.
- `update_gossip_config` and `gossip update --try-new-peers` /
  `--no-try-new-peers` now write `try_new_peers`. The option was ignored without
  a warning.
- `update_gossip_config` and `gossip update` return `Invalid` on `chain`, and write
  nothing, when the peers are for another chain than the config: a Testnet file
  could end up with Mainnet roots only.
- `gossip update --n-gossip-peers` now reaches the file and the `--dry-run` diff,
  and an out-of-range value is refused before anything is written. It was only
  shown by `--stdout`. In the library: `UpdateOpts::with_n_gossip_peers`.
- `gossip update --path FILE --stdout` starts from that file, so the output keeps
  what the file has besides the roots, and `--mode append` its roots. The path was
  ignored.
- `gossip update` with neither `--path` nor `--stdout` is a usage error. It wrote
  nothing and said `no change`.
- Packaging only: publishable from CI by `release.yml` (`RELEASING.md`).

## 1.2.0 — 2026-11-18

- `serves` now reflects recent confirmations; see field reference. The mempool
  object decodes `last_confirmed` and `last_attempted`.
- `PeerQuery::split_client_blocks()` for `format=gossip_config` (with `serves_mempool=true` the server
  defaults it to `true` and `try_new_peers` to `false`).
- Simplified the source fields; see field reference.
- **Testnet (beta)** — `network` (`CLIENT_SPEC.md` §10 D-U). A new
  `Network` enum (`Mainnet` | `Testnet`, wire `mainnet` | `testnet`; parsing is
  case-sensitive and an unknown value is `Error::Invalid { parameter: "network" }`).
  It is a field and setter on `PeerQuery` (so `list_peers`, `iter_peers`,
  `facets`, `list_peers_as_gossip_config` and `update_gossip_config` take it) and
  on `NetworkMapOpts`; a per-call option on the new `Client::get_peer_with(ip,
  &GetPeerOpts)` (`get_peer` is unchanged); and a client-level default,
  `ClientBuilder::network` / `BlockingClientBuilder::network` (default unset).
  A per-call value wins. Unset sends no `network` key, so every mainnet URL is
  byte-identical to 1.1.0.
- Every result exposes `network: Option<String>` (`Envelope`,
  `NetworkMapGraph`, `NetworkMapSummary`): `Some("testnet")` on a testnet body,
  `None` on mainnet. `Peer::version` is the node's hardfork version on testnet
  (an opaque string), `None` on mainnet.
- `400 network-not-served` is `Error::BadRequest` with `parameter ==
  Some("network")` — no new error variant.
- CLI: `--network mainnet|testnet` on `query`, `facets`, `peer` and
  `gossip update`.
- All additions are additive: the touched public structs were already
  `#[non_exhaustive]`.

## 1.1.0 — 2026-10-20 — Initial release

- `Client` (feature `client`, default) — the async Peer API client:
  `list_peers`, `iter_peers`, `get_peer`, `facets`,
  `list_peers_as_gossip_config`, `network_map_graph`, `network_map_summary`
  and `poll_peers`; a blocking facade behind feature `blocking`.
- `PeerQuery` — a typed, immutable query builder with the presets `tier1()`,
  `sentries()`, `not_full(Geo)` and `mempool_servers()`; closed enums are typed.
- Typed results: `Peer` (with `PeerMempool`, `PeerAuction`, `city`),
  `PeerList`, `Facets`, `NetworkMapGraph` / `NetworkMapSummary` /
  `CityCluster`, with `rate_limit` and `api_version` on every result and error.
  Public structs and enums are `#[non_exhaustive]`.
- An ETag cache, RFC 9457 problem+json error mapping (`Error`), and an opt-in
  retry policy (`max_retries`, default `0`) that honours `Retry-After` in
  seconds or as an HTTP-date.
- `GossipConfig` — a pure, offline editor for `override_gossip_config.json`
  (available with `default-features = false`): byte-exact serialization,
  `validate`, `merge_peers`, `from_peers` and an atomic `save`. It refuses an
  empty root list.
- `update_gossip_config`, which joins a query to a config file, and the
  `hl-peers` CLI (feature `cli`).
- Defaults: `https://api.hypervisor.gg`, plain paths at the host root, anonymous
  access, user agent `hl-peers-rust/<version>`.
