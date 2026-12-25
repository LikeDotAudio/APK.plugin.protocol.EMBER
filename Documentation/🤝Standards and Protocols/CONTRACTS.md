# LIB.EMBER contracts

## Rust API

| Item | Kept at |
|---|---|
| `tree::read_tlv(&[u8]) -> Result<(BerTlv, &[u8]), BerError>` | `SRC/src/tree.rs:56` |
| `BerTlv { tag: u32, is_constructed: bool, class: u8, value: BerValue }` | `SRC/src/tree.rs:25` |
| `BerValue::{Primitive(&[u8]), Constructed(Vec<BerTlv>)}` | `SRC/src/tree.rs:35` |
| `BerError(String)`, implements `Display` and `Error` | `SRC/src/tree.rs:42-50` |
| `self_test::MODULE = "ember"` | `SRC/src/self_test.rs:32` |
| `self_test::self_test(Depth) -> Report` | `SRC/src/self_test.rs:43` |
| `self_test::self_test_json(depth_word) -> String` | `SRC/src/self_test.rs:112` |

## Python module (feature `python`, not enabled by any crate)

Module `oaembertree_rs`, class `EmberParser`, method `parse_ber_payload(bytes)`. The result is `{tag, is_constructed, class, value}`, where `value` is `bytes` or a list of the same shape, or `None` when the bytes do not parse (`SRC/src/py.rs:17-59`).

## Self test (shared contract)

The report shape, the depth words, and the topics come from `apkaudio_contracts::self_test` (SDK tag `sdk-v2.5`, `SRC/Cargo.toml`). Three checks run at depth `Own`: `landing_spots_build`, `config_section_still_names_this_module`, `a_ber_tlv_is_read` (`SRC/src/self_test.rs:43-72`). The crate does not connect to a broker; the program that links it answers `selftest_run`.

## Config file

`SRC/config.ini` has one section, `[ember]`, and no keys. The section name must be `ember`; the self test checks it (`SRC/src/self_test.rs:94`). The host that walks the config files derives `APK.audio/System/Protocols/ember` from the section name and publishes `/config`, `/status`, `/host` there, retained (`SRC/config.ini` comments).

## Fixture format

`SRC/fixtures/getdir-root-reply.hex`: space-separated hex bytes; lines that start with `#` are comments. The bytes are one S101 frame. The bench provider `PROTOCOL.DEV.EMBER` checks a new reply against the same file (`SRC/tests/provider_getdirectory.rs`).

## External standards

| Standard | How far |
|---|---|
| ITU-T X.690 (BER) | tag (low and high form), length (short and long), constructed values; no indefinite length |
| Ember+ / Glow (Lawo) | tags returned as numbers; no Glow model |
| S101 framing | not in the library; only the test de-frames it |

## Parse rules

| Rule | Kept at |
|---|---|
| Tag class: 0 universal, 1 application, 2 context, 3 private. High tag numbers use 7-bit groups; the tag is a `u32` | `SRC/src/tree.rs:29-30`, `:66-88` |
| An indefinite length (`0x80`) is refused | `tree.rs:91-97` |
| A value shorter than its length is an error (`BerError`, text starts with `BER: `) | `tree.rs:44-63`, `:117` |
| Bytes after the first top-level TLV are returned by `read_tlv` and dropped by `parse_ber_payload` | `tree.rs:56-59`, `py.rs:28-33` |

There is no limit on nesting depth (`tree.rs:119-132`), so deeply nested input can exhaust the stack. A tag or a length that is larger than its integer type loses its high bits without an error (`tree.rs:79`, `:105-108`). Do not give this reader bytes from an untrusted peer before these limits exist. No crate links it now.

## Self-test topics and build

- The check `landing_spots_build` builds `engage_topic`, `run_topic` and `module_incoming` for the result and report leaves (`SRC/src/self_test.rs:76-85`).
- Crate `apkaudio-ember` 2.0.0, edition 2024; `nom` 7.1; `pyo3` 0.21.2 behind feature `python` (`SRC/Cargo.toml`).

## Test frame format (scaffolding only)

`SRC/tests/provider_getdirectory.rs`: S101 frame `0xFE` ... `0xFF`, `0xFD` escapes the next byte (XOR `0x20`), CRC-16/X-25 low byte first (`:26-58`). Then slot, message type `0x0E`, command `0x00`, version, flags, DTD `0x01` (Glow), application byte count, application bytes, BER (`:60-68`).

## Audit coverage

Read completely: `SRC/Cargo.toml`, `SRC/config.ini`, `SRC/src/lib.rs`, `py.rs`, `self_test.rs`, `tree.rs`, `SRC/tests/provider_getdirectory.rs`, the hex fixture, `.gitignore`.
Not read: `README.md` and the other pages in `Documentation/`.
