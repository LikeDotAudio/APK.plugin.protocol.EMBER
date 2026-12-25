# Architecture — LIB.EMBER

← [Wiki home](../README.md)

Crate `apkaudio-ember` (`SRC/Cargo.toml`), standalone (SDK by tag), and a member of the `DISCOVERY.Engine/SRC` workspace through the link `SRC/members/LIB.EMBER`. A BER (ASN.1 TLV) walker for Ember+ payloads. No socket, no MQTT client, no port.

## Files

| File | What |
|---|---|
| `SRC/src/lib.rs` | `pub mod tree; pub mod self_test;` and the feature notes |
| `SRC/src/tree.rs` | pure BER, no PyO3: `parse_tag` (incl. high-tag-number form), `parse_length` (short and long form; `0x80` indefinite refused), `parse_ber_tlv` (crate-private, `nom`; constructed TLVs recurse); public `read_tlv` → `(BerTlv, rest)` or `BerError`; `self_test_tlv` |
| `SRC/src/py.rs` | `--features python` only: `EmberParser.parse_ber_payload(bytes)` → nested dicts `{tag, is_constructed, class, value}` or `None`, and the PyO3 module `oaembertree_rs` |
| `SRC/src/self_test.rs` | `self_test(Depth)` and `self_test_json(word)` under `apkaudio_contracts::self_test`, module name `ember` |
| `SRC/config.ini` | `[ember]` section with no keys; the host derives `APK.audio/System/Protocols/ember` from the section name |

## Data flow

bytes → `parse_ber_tlv` → `BerTlv { tag, is_constructed, class, value | children }` → (Python feature) dict tree. Only the first top-level TLV of a buffer is returned. No S101 framing, no Glow DTD decoding — tags come back as numbers.

## On the bus (not by this crate)

The BareMetal orchestrator walks `POD.THICK/LIBRARY/`, derives the module topic from the `[ember]` section of this `config.ini`, and publishes retained `…/ember/config` (the file as JSON), `…/ember/status` (`online`) and `…/ember/host`. The self test is reached through the contract's `outgoing/selftest_run`.

## Use

```rust
use apkaudio_ember::tree::{read_tlv, BerTlv, BerValue};
let (tlv, rest) = read_tlv(&bytes)?;   // BerError on truncation / indefinite length
// the `python` pyclass (src/py.rs) is opt-in; oaRustCore no longer mounts it
```

```sh
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test  -p apkaudio-ember                     # 12 unit + 1 contract test — the one check
# SRC/tests/provider_getdirectory.rs walks SRC/fixtures/getdir-root-reply.hex (PROTOCOL.DEV.EMBER's
# recorded root GetDirectory reply): S101 de-framed + CRC checked, then read_tlv → 3 Nodes, Control Surface 1..3
cargo check -p apkaudio-ember --features python
```
