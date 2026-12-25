# LIB.EMBER development ideas

Directions that the code and comments show. Work items are only in the monorepo `roadmap.htm`.

## One BER reader for the bench

The crate stays because it can be the one shared reader. `PLUGIN.TRENDNET` and the Ember+ bench probe each have their own (`SRC/src/lib.rs:8-13`).

## A node model arrives with its first consumer

There is no Glow model above the raw TLV. The comment says that it is written against what the consumer reads, not guessed (`SRC/src/tree.rs:11-13`).

## An exit is part of the design

If nothing adopts the crate, it is retired as `LIB.NCP` was: a pointer README that names the last source commit (`SRC/src/lib.rs:11-13`).

## Consumer-driven fixtures

The provider and the reader check the same recorded bytes. A layout change on either side fails a test (`SRC/tests/provider_getdirectory.rs`).
