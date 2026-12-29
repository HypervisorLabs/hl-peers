# Changelog — `hl-peers` (TypeScript)

## Unreleased

## 1.3.1 — 2026-12-29

- The `hl-peers` command did nothing, and exited 0, when started through the link
  that npm makes (`npx hl-peers`, `node_modules/.bin/hl-peers`). It works now.

## 1.3.0 — 2026-12-29

- The `mempool` fields the API no longer sends are gone: `last_checked`,
  `first_frame_ms` and `source`. Read `serves` instead. **Breaking if your code
  names one of them.** `last_tx_seen` is new, but like `verdict`,
  `last_confirmed` and `last_attempted` it is deprecated and always null.
- `auction` gains `label`, the status as display text.
- `updateGossipConfig({ tryNewPeers })` and `gossip update --try-new-peers` /
  `--no-try-new-peers` now also change an existing file. They were applied to a
  new file only.
- `updateGossipConfig` and `gossip update` raise `Invalid` on `chain`, and write
  nothing, when the peers are for another chain than the config: a Testnet file
  could end up with Mainnet roots only.
- `gossip update --path FILE --stdout` starts from that file, so the output keeps
  what the file has besides the roots, and `--mode append` its roots. The path was
  ignored.
- Packaging only: publishable from CI by `release.yml` (`RELEASING.md`).

## 1.2.0 — 2026-11-18

- `serves` now reflects recent confirmations; see field reference. The mempool
  object decodes `last_confirmed` and `last_attempted`.
- `PeerQuery.splitClientBlocks()` for `format=gossip_config` (with `serves_mempool=true` the server
  defaults it to `true` and `try_new_peers` to `false`).
- Simplified the source fields; see field reference.
- **Testnet (beta), `network`** (CLIENT_SPEC §10 D-U): a closed
  `'mainnet' | 'testnet'` option (new `Network` type). Builder field
  `peerQuery().network(…)` on `listPeers` / `iterPeers` / `facets` /
  `listPeersAsGossipConfig`; per-call option on `getPeer` and
  `networkMapGraph` / `networkMapSummary`; client-level default
  `new PeerApiClient({ network })`, where a per-call value wins. Unset sends
  nothing, so mainnet requests are byte-identical to 1.1.0. An out-of-enum value
  is `InvalidError` with `parameter: "network"` before any request.
- Every envelope (`Envelope`, `NetworkMapEnvelope`) decodes `network`
  (`"testnet"` or `null`). `Peer.version` is documented as the hardfork version
  on testnet (`null` on mainnet).
- `400 network-not-served` is the existing `BadRequestError` with
  `parameter === "network"`; no new error class.
- CLI: `--network mainnet|testnet` on `query`, `facets`, `peer` and
  `gossip update`.
- `examples/06-testnet.ts`: list testnet peers and their hardfork versions.
- `examples/05-peer-management.ts`: candidate refresh, diversity, root checks,
  one-at-a-time rotation with a floor and backup, poll timing. Example only; no
  API change.

## 1.1.0 — 2026-10-20 — Initial release

- `PeerApiClient` for `https://api.hypervisor.gg` (built-in `fetch`, zero runtime
  dependencies, ESM and CJS): `listPeers`, `iterPeers`, `getPeer`, `facets`,
  `pollPeers`, `listPeersAsGossipConfig`, `networkMapGraph`, `networkMapSummary`.
- An immutable `peerQuery()` builder with the presets `tier1()`, `sentries()`,
  `notFull({cc|region})` and `mempoolServers()`; closed-enum filters checked
  locally.
- Typed results: `Peer` (with `mempool`, `auction`, `city`), page, facets and
  network-map types with `CityCluster`; unknown keys preserved in `extra`.
- An ETag cache, `RateLimit-*` / `API-Version` exposure on every result and
  error, typed error classes, and opt-in retries (off by default).
- `GossipConfig`: a pure, offline editor for `override_gossip_config.json` with
  byte-exact serialization, `validate()`, `mergePeers()` and `fromPeers()`; the
  `hl-peers/gossip-fs` entry point adds an atomic `save()`, `load()` and
  `updateGossipConfig()`.
- The `hl-peers` CLI.
