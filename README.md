# APK:lib:EMBER

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

**Status: DORMANT** — no crate or process depends on it (decided 2026-10-30: kept as the candidate shared BER reader, retired LIB.NCP-style if nothing adopts it). Ember+ — the Lawo control protocol — as a Rust library. Today that means one thing: a BER (ASN.1 TLV) walker that turns an Ember+ payload into a tree of tags, and hands it to Python when built with `--features python`.

| | |
|---|---|
| **Recipe** | none — a library, not a container: it is linked into the binaries that use it |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.protocol.EMBER.git; the remote keeps its pre-library name, folder `LIB.EMBER` = crate `apkaudio-ember` = remote `APK.plugin.protocol.EMBER`) — crate `apkaudio-ember` (opt-in feature `python`; nothing enables it) |
| **Used by** | no crate depends on it; oaRustCore no longer mounts `ember_tree`. A member of the plugin workspace, so the shared plugin image compiles it |
| **Workspace** | none of its own — builds standalone (`cargo test` in `SRC/`, SDK by tag `sdk-v2.5`); the DISCOVERY.Engine workspace reaches it through the link `SRC/members/LIB.EMBER` |
| **Family / Category** | LIBRARY — protocol library; no MQTT client, no socket, no port |

Was `APK:BareMetal/PLUGINS/PLUGIN:protocol:EMBER`. The Ember+ bench server is a different thing: `PODS/POD.protocols/PROTOCOL.DEV.EMBER`.

## What it does

| File | What is in it |
|---|---|
| `SRC/src/tree.rs` | pure BER: `read_tlv(bytes) -> Result<(BerTlv, rest), BerError>` (public; `nom` stays inside) — tag (incl. high-tag-number form), length (short and long form), value; constructed TLVs recurse into children (`BerTlv { tag, is_constructed, class, value: BerValue::{Primitive, Constructed} }`). |
| `SRC/src/py.rs` | feature `python` only: `EmberParser.parse_ber_payload(bytes)` returns the tree as nested dicts `{tag, is_constructed, class, value}`, or `None` when the bytes do not parse; `oaembertree_rs` is the PyO3 module entry. |
| `SRC/src/self_test.rs` | `self_test(Depth)` and `self_test_json(depth_word)` — the crate's self test under the `apkaudio_contracts::self_test` contract, module name `ember` |
| `SRC/config.ini` | `[ember]` — `topic` only (the orchestrator's address for the retained config) |

What it does **not** do, and the tests in `tree.rs` pin it so a change shows up red: no S101 framing, no Glow DTD decoding (tags come back as numbers), an indefinite length (`0x80`) is refused, and only the first top-level TLV of a buffer is returned — the rest is dropped.

## On the bus

The crate links no MQTT client. The orchestrator (`NODE.BareMetal/SRC/Core/ORCHESTRATOR.hunter.VISA/src/mqtt.rs`) walks `POD.THICK/LIBRARY/`, parses this `config.ini` and publishes, retained:

| Topic | Payload |
|---|---|
| `APK.audio/System/Protocols/ember/config` | the whole `config.ini` as JSON `{value, path, source: "backend"}` |
| `APK.audio/System/Protocols/ember/status` | `online` |
| `APK.audio/System/Protocols/ember/host` | the machine name (only on a broker the bench owns) |

The self test is reached through the contract's `outgoing/selftest_run` input; whatever supervises the crate runs `self_test_json` and files the answer.

The Python half (`--features python`) is NOT mounted: oaRustCore dropped it, because no Python under `PODS/` imported it (`NODE.BareMetal/SRC/Core/CORE.engine.RUST/lib.rs`, the "NOT MOUNTED" comment), and no Cargo.toml in the tree enables the `python` feature. A Python caller re-adds the dependency with `features = ["python"]` and its `add_submodule!` in the same commit as the import.

## Build and test

```sh
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test  -p apkaudio-ember                    # 12 unit tests (8 BER walker, 4 self test) + 1 contract test on the provider's recorded GetDirectory reply
# or, standalone: cd PODS/POD.THICK/LIBRARY/LIB.EMBER/SRC && cargo test
cargo check -p apkaudio-ember --features python  # the PyO3 half still compiles
```

Checked 2026-10-30: `cargo test -p apkaudio-ember` — 12 + 1 passed; `--features python` checks clean.

## Philosophy

- **The self test is a plain function, not a bus loop.** Many crates in the workspace link no MQTT client, so whatever runs their self test is not them; a function over the crate's own machinery runs under the orchestrator, under `cargo test` and at a terminal, with no broker up (`SRC/src/self_test.rs`, header).
- **Bake in, don't look up.** `config.ini` is read with `include_str!` so a self test cannot pass at a terminal and fail under the supervisor because of the working directory (`SRC/src/self_test.rs`, `CONFIG_INI`) — Bare Metal rule 6.
- **Write the reader first.** `config.ini` declares no `topic_listen` / `topic_ignore` / `topic_publish`, because the bus ledger renders them as subscriptions and this crate subscribes to nothing (`SRC/config.ini`, closing comment).
- **Refusal over fabrication.** A payload that does not parse comes back to Python as `None`, not as a partial tree; a truncated value is an error, not a short read (`SRC/src/tree.rs`, `parse_ber_payload` and `a_truncated_value_is_an_error_and_not_a_short_read`).
- **Pin the limit, don't hide it.** The tests write down what the walker cannot do yet — indefinite lengths, trailing TLVs — so changing either arrives as a red test instead of silence (`SRC/src/tree.rs`, `mod tests` header).
- **Only what needs the interpreter is gated.** The walker compiles in the default feature set; only the `EmberParser` pyclass sits behind `python` (`SRC/src/lib.rs`, `SRC/Cargo.toml`).
- **A workspace boundary is a serialization boundary.** `self_test_json` takes a word and returns JSON so the `Core` workspace, with its own lockfile, never has to share a Rust type with this one (`SRC/src/self_test.rs`).

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->

## Documentation

- [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) (Simplified Technical English, with screenshot)
- [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md)
- [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md)
- [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)
