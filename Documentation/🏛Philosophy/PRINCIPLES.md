# Principles — LIB.EMBER

The rules this library keeps, each with the code that keeps it. Ecosystem rules are cited, not copied: [Bare Metal](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Bare%20Metal/goldenrule.md) (rule 6, bake in), [Refusal over fabrication](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Refusal%20over%20fabrication.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **The self test is a plain function, not a bus loop.** It runs under the orchestrator, `cargo test` and a terminal with no broker. | `SRC/src/self_test.rs` header; `self_test()` line 43 | — |
| **Bake in, don't look up.** `config.ini` is `include_str!`, so the self test cannot pass at a terminal and fail under a supervisor because of the working directory. | `SRC/src/self_test.rs` `CONFIG_INI` line 40 | — |
| **Write the reader first.** A config key is declared only when a named function reads it: no `topic_listen`/`topic_ignore`/`topic_publish` (the bus ledger would render them as subscriptions), and no `enabled`/`host`/`port` (nothing opens a socket). | `SRC/config.ini` comments | — |
| **Refusal over fabrication.** An unparseable payload reaches Python as `None`, not a partial tree; a truncated value is an error, not a short read. | `SRC/src/tree.rs` `parse_ber_payload` (line 34); test `a_truncated_value_is_an_error_and_not_a_short_read` | — |
| **Pin the limit, don't hide it.** Tests record what the walker cannot do — indefinite lengths, trailing TLVs — so a change shows red. | `SRC/src/tree.rs` `mod tests` (line 177), `an_indefinite_length_is_refused_and_that_is_a_limit_not_a_decision` (line 258) | — |
| **Only what needs the interpreter is gated.** The walker is plain Rust; only the `EmberParser` pyclass and `oaembertree_rs` module sit behind `python`. | `SRC/src/tree.rs` `#[cfg(feature = "python")]` (lines 11–26, 168); `SRC/Cargo.toml` `[features]` | — |
| **A workspace boundary is a serialization boundary.** `self_test_json` takes a word and returns JSON, so the `Core` workspace never shares a Rust type with this one. | `SRC/src/self_test.rs` `self_test_json()` line 112 | — |
| **Ship what is used.** | — | the Python half is opt-in and not mounted: oaRustCore dropped it, because no Python under `PODS/` imported it (`NODE.BareMetal/SRC/Core/CORE:engine:RUST/lib.rs`, the "NOT MOUNTED" comment), and no Cargo.toml in the tree enables the `python` feature. A Python caller re-adds the dependency with `features = ["python"]` and its `add_submodule!` in the same commit as the import (LOOSE-ember, closed) |
