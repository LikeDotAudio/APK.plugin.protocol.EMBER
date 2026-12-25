# LIB.EMBER manual

This manual uses ASD-STE100 Simplified Technical English.

## Purpose

LIB.EMBER is a Rust library with the crate name `apkaudio-ember`. It reads BER (Basic Encoding Rules) data, which Ember+ uses. It turns the bytes into a tree of tags.

No crate uses the library now. It is DORMANT. It has no screen, no port, and no bus connection.

## Before you start

- You must have a Rust tool chain that supports edition 2024.
- Cargo must be able to get `apkaudio-contracts` from the SDK repository, or you must use the engine workspace.
- For the Python module, you must have the `python` feature and a Python interpreter.

## Read one value

1. Add `apkaudio-ember` to your program.
2. Call `tree::read_tlv` with the BER bytes.
3. Use the returned `BerTlv` to read the tag, the class, and the value.
4. Use the second return value to read the next TLV.

CAUTION: The input must be BER only. Remove the S101 frame before you call the library.

## Run the tests

1. Open a terminal in `SRC/`.
2. Run `cargo test`.
3. Read the result. There are 13 tests.

## Recorded reply

The library has no interface. This picture shows the recorded reply that one test reads. It is a `GetDirectory` reply from the bench Ember+ provider.

![The recorded Ember+ GetDirectory reply in hexadecimal](../%F0%9F%93%B8Shots/recorded-reply.png)

*Output of `cat SRC/fixtures/getdir-root-reply.hex`.*

The test removes the S101 frame and checks the CRC. It then reads three nodes, `Control Surface 1` to `Control Surface 3`.

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| `BER:` error on a full reply. | The bytes still have the S101 frame. | Remove the frame and the CRC first. |
| Error on a stream with length `0x80`. | The library refuses an indefinite length. | Send a definite length. |
| A second value is not in the tree. | `read_tlv` reads one TLV only. | Call it again with the rest. |
| The Python call returns `None`. | The payload does not parse. | Check the bytes. |
| The tags are only numbers. | The library has no Glow names. | Map the numbers in your program. |

## Limits

- The library does not handle S101 framing.
- The library does not decode the Glow schema.
- The library does not set a limit on the depth of nested values. Do not give it data from an unknown source.
