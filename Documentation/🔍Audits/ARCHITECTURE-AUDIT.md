# 🔍 Architecture audit — LIB.EMBER (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
Ember+ (Lawo) BER/ASN.1 TLV decoding as a Rust library crate `apkaudio-ember` 0.1.0. It has an optional PyO3 face (`--features python`) and a self test under the `apkaudio_contracts::self_test` contract. 523 lines of Rust across 3 files, plus `config.ini`. No socket, no MQTT client. No crate or Python module consumes it today.

**Sampled:** all tracked source (`SRC/Cargo.toml`, `SRC/config.ini`, `SRC/src/lib.rs`, `tree.rs`, `self_test.rs`), `README.md`, the workspace member line in `DISCOVERY.Engine/SRC/Cargo.toml`, the root `.github/workflows/ci.yml`, and other BER readers in the tree (`PLUGIN.TRENDNET`, `PROTOCOL.DEV.EMBER`).

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| `NODE.BareMetal` contracts crate `apkaudio-contracts` | Cargo `path = "../../../NODE.BareMetal/SRC/contracts/rust"` (`SRC/Cargo.toml`) | Shared Kernel (by path, not version) |
| `DISCOVERY.Engine` workspace | `workspace = "../../../DISCOVERY.Engine/SRC"`; listed as member at `DISCOVERY.Engine/SRC/Cargo.toml:183` | Customer–Supplier (workspace host) |
| Orchestrator (`NODE.BareMetal/.../ORCHESTRATOR:hunter:VISA/src/mqtt.rs`) | reads `SRC/config.ini` and publishes retained `APK.audio/System/Protocols/ember/{config,status,host}` | Published Language (config.ini → bus) |
| Plugin runner (`DISCOVERY.Engine/SRC/RUNNER`) | calls `self_test_json(depth_word)` → JSON | Published Language (JSON across workspaces) |
| `PROTOCOL.DEV.EMBER` (bench server) | none in code; its `ember_probe.py` comments name this crate's `parse_length` | Separate Ways |
| `nom`, `pyo3` | crate deps | Third-party |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 1 | Both the workspace and the only internal dependency are `../../../` paths into two other repos. The crate cannot build from its own checkout. The domain itself is cohesive. |
| Boundary Integrity | 3 | `nom` stays behind the public `read_tlv`/`BerError`; the PyO3 adapter is its own module (`py.rs`); the Glow model waits for its first consumer by design. |
| Duplication Control | 2 | BER TLV reading is re-implemented in `PLUGIN.TRENDNET` (`read_tlv`) and, shallowly, in `PROTOCOL.DEV.EMBER`. The `MODULE` constant and the `config.ini` section are kept in step by a test (good). |
| Testing & Contracts | 2 | 12 unit tests pin both what the walker does and what it cannot do; one command runs them; still no consumer to contract-test against. |
| Change management | 3 | Marked DORMANT in README, crate doc and Cargo `description`, with the exit named; the remote/folder/crate mapping is recorded in DELIVERY. |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good: honest limits, pinned by tests.** `SRC/src/tree.rs` tests (from about line 201) assert that indefinite length `0x80` is refused, that a truncated value is an error, and that only the first top-level TLV is returned, so any change in these limits shows up as a red test.
2. **Good: the cross-workspace boundary is serialized.** `self_test_json` takes a word and returns JSON (`SRC/src/self_test.rs`), so the Core workspace never shares a Rust type with this one. `CONFIG_INI` is `include_str!("../config.ini")` (`self_test.rs`, about line 40), so the self test does not depend on the working directory.
3. **Good: the config publishes no false subscriptions.** `SRC/config.ini` deliberately declares only `topic` and explains why it has no `topic_listen` / `topic_publish` keys (the bus ledger would show them as live subscriptions).
4. **Path coupling into two sibling repos (open — waiting on DISCOVERY.Engine).** `SRC/Cargo.toml:2` `workspace = "../../../DISCOVERY.Engine/SRC"` and `:8` `apkaudio-contracts = { path = "../../../NODE.BareMetal/SRC/contracts/rust" }`. A standalone clone of `APK.plugin.protocol.EMBER` does not resolve. The contracts crate is a real Shared Kernel, but it is consumed by relative path with no version.
5. **Duplicated BER readers (LIB side ready).** `PODS/POD.THICK/PLUGINS/PLUGIN.TRENDNET/SRC/apkaudio-trendnet/src/snmp.rs:421` defines its own `read_tlv`, and `:309` `encode_tlv`, for SNMP BER. `PODS/POD.protocols/PROTOCOL.DEV.EMBER/SRC/ember_probe.py` (about line 98) has a "deliberately shallow" Glow reader. BER is the same ASN.1 encoding in each case. This crate is the obvious shared home, but nothing uses it.
6. **No consumer — now marked DORMANT.** README, crate doc and Cargo `description` say so; `read_tlv` is public so a BER reader elsewhere can adopt it.
