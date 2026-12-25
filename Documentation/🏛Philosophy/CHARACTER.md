# LIB.EMBER character

## What it cares about

Honesty about what it cannot do. The crate calls itself dormant in three places: the README, the crate comment and the `Cargo.toml` description ("DORMANT — a BER TLV walker for Ember+; no consumer yet").

## Its voice

- "They PIN what this BER reader does rather than certify it against a Lawo device" (`SRC/src/tree.rs:145`).
- "Nothing has ever put a Lawo frame through this." (`SRC/src/tree.rs`, test `an_indefinite_length_is_refused_and_that_is_a_limit_not_a_decision`).
- "it is written down because nothing else says it" (same file, last test).
- "A reader that returned what fitted would hand a half-read parameter upward as though it were whole." (same file).
- "a check that passed at a terminal and failed in the container would be worse than no check" (`SRC/src/self_test.rs:37-39`).

## Odd choices and their scars

| Choice | Reason in the code |
|---|---|
| `config.ini` has no keys. | Declared keys that nothing read made the shell "state a falsehood" (`SRC/config.ini`). |
| No `topic` key on purpose. | The exact string reads to the contracts validator as an old status topic (`SRC/config.ini`). |
| The Python half is in its own file. | The walker must compile with no PyO3 (`SRC/src/py.rs:9`). |
| The repository name differs from the crate name. | The remote keeps its pre-library name (`README.md`). |
