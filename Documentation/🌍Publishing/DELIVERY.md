# Delivery — LIB.EMBER

← [Wiki home](../README.md)

A library, so it ships inside the binaries that link it:

| Where | How |
|---|---|
| `apk-plugins:local` (`DISCOVERY.Engine`) | workspace member through the link `DISCOVERY.Engine/SRC/members/LIB.EMBER`; `DISCOVERY.Engine/Docker/Dockerfile` line 61 copies `LIBRARY/` whole |
| `node-baremetal:local` (`NODE.BareMetal`) | `NODE.BareMetal/Docker/Dockerfile` line 68 copies `SRC/`; compiled as a member of the plugin workspace; oaRustCore (`NODE.BareMetal/SRC/Core/Cargo.toml`) no longer links it |

Rebuild after a change: `PODS/POD.manager/MANAGER.Docktor/K8/up-stack.sh DISCOVERY.Engine` and `… NODE.BareMetal`.

Test (the one check — no CI, by the root's deliberate choice): `cd PODS/POD.THICK/LIBRARY/LIB.EMBER/SRC && cargo test` (standalone) or `cd PODS/POD.THICK/DISCOVERY.Engine/SRC && cargo test -p apkaudio-ember` (12 + 1 pass), and `cargo check -p apkaudio-ember --features python`. Smoke: `python3 .apk.scripts/smoke.py PODS/POD.THICK/LIBRARY/LIB.EMBER` (root; repo pushed) — [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

**Names:** folder `LIB.EMBER` = crate `apkaudio-ember` = GitHub remote `APK.plugin.protocol.EMBER` (the remote keeps its pre-library name; renaming it is a GitHub setting, left to the owner).

**Not automated:** no CI; no gate runs its tests; `--keep-going` in the plugin image means a compile failure here would not stop that build. No live URL.

## Delivered 2026-10-31: portable file names (no `:` `|` or case twins)

- The monorepo now checks out on Windows and macOS: no tracked name holds `<>:"|?*`, a trailing dot or space, a device name or a case-only twin. Colon folders became dot folders (the POD.x convention).
- References to the renamed folders updated (`ORCHESTRATOR.hunter.VISA`, `CORE.engine.RUST`). Docs/comments only, no behaviour change.

## Delivered from the 2026-10-30 audit

- **Consumer or dormant: decided dormant** — README, crate doc and Cargo `description` say DORMANT, with the exit named (LIB.NCP-style retirement if nothing adopts it). Kept rather than retired because it is the candidate shared BER reader: `tree::read_tlv` and `BerTlv`/`BerValue` are now public (with `nom` behind a `BerError`), ready for PLUGIN.TRENDNET's `read_tlv` or the PROTOCOL.DEV.EMBER probe to adopt.
- **PyO3 adapter split out** — `EmberParser`, `to_py_dict` and `#[pymodule] oaembertree_rs` moved from `tree.rs` to `SRC/src/py.rs`, compiled only with `python`; `tree.rs` is pure BER (the `dead_code` allowances it needed are gone; the crate-wide lint allow is now only under `python`). Verified `cargo test -p apkaudio-ember` 12 pass (new `the_public_door_agrees_with_the_walker_and_hides_nom`), `cargo check -p apkaudio-ember --features python` clean.
- **Tests run per change as one command** — no workflow here (the root CI verifies nothing on purpose); the check is the two commands under "Test" above.
- **Glow node model** — Kept by design: written with the first consumer, against what it reads ("write the reader first", PRINCIPLES), not guessed ahead of one.
- **Remote name vs folder/crate** — mapping recorded above under "Names" (renaming the GitHub repository is an owner action).
- **Builds from its own repository** — `SRC/Cargo.toml` names no workspace, sets `edition = "2024"` and takes `apkaudio-contracts` from APK.plugin.SDK by tag (`sdk-v0.5` when it landed, `sdk-v0.7` today) (the `.apk.scripts/plugin_standalone.py` shape); `.gitignore` keeps the standalone `Cargo.lock` out. The DISCOVERY.Engine workspace reaches it through the link `SRC/members/LIB.EMBER` (landed with this change). Verified: a copy of `SRC/` alone runs `cargo test --offline` green against `sdk-v0.5` (12 tests); the check is now `cargo test` in `SRC/`. The pin has since moved to `sdk-v0.6` (`89671d4`) and `sdk-v0.7` (`2f96c0b`, the tag every plugin now takes); measured 2026-10-31: `cargo test` in `SRC/` against `sdk-v0.7`, 12 + 1 pass.
- **Consumer-driven contract test against the real provider** — `SRC/tests/provider_getdirectory.rs` parses `SRC/fixtures/getdir-root-reply.hex` (copied from PROTOCOL.DEV.EMBER `SRC/fixtures/`, the bench provider's root GetDirectory reply, TREE_LAYOUT_VERSION 1): S101 de-framing and CRC-16 check (test scaffolding), the EmBER header, then `read_tlv` through Glow Root → RootElementCollection → 3 Nodes, asserting numbers 1..3 named `Control Surface 1..3` in order. The provider's `SRC/test.sh` checks a fresh reply against the same file. Verified: `cargo test` standalone and `cargo test -p apkaudio-ember` in the engine (12 + 1 pass).
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`. Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC` — 13 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 (ROAD-3731: contracts 2.4.0 published) (`77f09cf`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
