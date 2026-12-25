# Principles — LIB.EMBER

The rules this library keeps, each with the code that keeps it. Ecosystem rules are cited, not copied: [Bare Metal](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Bare%20Metal/goldenrule.md) (rule 6, bake in), [Refusal over fabrication](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Refusal%20over%20fabrication.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **The self test is a plain function, not a bus loop.** It runs under the orchestrator, `cargo test` and a terminal with no broker. | `SRC/src/self_test.rs` header; `self_test()` line 43 | — |
| **Bake in, don't look up.** `config.ini` is `include_str!`, so the self test cannot pass at a terminal and fail under a supervisor because of the working directory. | `SRC/src/self_test.rs` `CONFIG_INI` line 40 | — |
| **Write the reader first.** A config key is declared only when a named function reads it: no `topic_listen`/`topic_ignore`/`topic_publish` (the bus ledger would render them as subscriptions), and no `enabled`/`host`/`port` (nothing opens a socket). | `SRC/config.ini` comments | — |
| **Refusal over fabrication.** An unparseable payload reaches Python as `None`, not a partial tree; a truncated value is an error, not a short read. | `SRC/src/py.rs` `parse_ber_payload`; test `a_truncated_value_is_an_error_and_not_a_short_read` | — |
| **Pin the limit, don't hide it.** Tests record what the walker cannot do — indefinite lengths, trailing TLVs — so a change shows red. | `SRC/src/tree.rs` `mod tests` (`SRC/src/tree.rs:143`), `an_indefinite_length_is_refused_and_that_is_a_limit_not_a_decision`  | — |
| **Only what needs the interpreter is gated — in its own module.** The walker (`tree.rs`) is plain Rust with no PyO3 at all; the `EmberParser` pyclass and `oaembertree_rs` module are the adapter `py.rs`, compiled only with `python`. `nom` stays behind `read_tlv`. | `SRC/src/lib.rs` `#[cfg(feature = "python")] mod py`; `SRC/src/py.rs`; `SRC/Cargo.toml` `[features]` | — |
| **Write the reader first: no Glow model before its consumer.** The node model above the raw TLV (number, identifier, value) is defined with the first consumer, against what it reads — not guessed now (kept by design, 2026-10-30 audit item 5). | `SRC/src/tree.rs` header | — |
| **Dormant, and says so.** No consumer: README, crate doc and Cargo `description` say DORMANT; the exit is a LIB.NCP-style retirement if nothing adopts it. | `README.md`, `SRC/src/lib.rs`, `SRC/Cargo.toml` | — |
| **A workspace boundary is a serialization boundary.** `self_test_json` takes a word and returns JSON, so the `Core` workspace never shares a Rust type with this one. | `SRC/src/self_test.rs` `self_test_json()` line 112 | — |
| **Ship what is used.** | — | the Python half is opt-in and not mounted: oaRustCore dropped it, because no Python under `PODS/` imported it (`NODE.BareMetal/SRC/Core/CORE.engine.RUST/lib.rs`, the "NOT MOUNTED" comment), and no Cargo.toml in the tree enables the `python` feature. A Python caller re-adds the dependency with `features = ["python"]` and its `add_submodule!` in the same commit as the import (LOOSE-ember, closed) |
