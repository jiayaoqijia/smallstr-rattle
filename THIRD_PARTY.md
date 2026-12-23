# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `smallstr`

Copyright (c) Murarth, and the authors of [murarth/smallstr](https://github.com/murarth/smallstr), under the
[MIT](licenses/smallstr/LICENSE-MIT) or [Apache-2.0](licenses/smallstr/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `smallstr/src` | The interface of version 0.3.1: `SmallString` over a `SmallVec` of bytes, its methods with their names and what each does, the boundary checks and their panics, `FromUtf8Error`, and the traits |

The code inside is new: the crate moves bytes with raw pointers and `set_len`, and this port calls the proved
methods of `SmallVec`.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## `smallvec-rattle`

The folder `smallvec` is a copy of the `smallvec` package of [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle),
with its proofs, unchanged. It is under the same license and has the same authors. Its own sources are the Rust
crate `smallvec` (Copyright (c) 2018 The Servo Project Developers, under [MIT](licenses/smallvec/LICENSE-MIT) or
[Apache-2.0](licenses/smallvec/LICENSE-APACHE)) and parts of Rattle's library, as its THIRD_PARTY.md says.

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE).

| Files | Come from |
|:--|:--|
| `char_range` in `smallstr/src/lib.rt`, and `past_first`, `char_range-prove`, `took_front` and `spliced_text` in `smallstr/proofs/Text.antt` | Rattle's `String`, in `library/std/src/string/splicing.rt`, `library/std/proofs/Splicing.antt` and `library/std/proofs/Text.antt` |
| The contracts of `pop`, `truncate`, `remove`, `insert` and `insert_str`, the ghost members of the traits, and `smallstr/proofs/Impls.antt` | The same of `String`, so that a `SmallString` can stand where a `String` does |

## The shape of the repository

The shape of `tests/vector_test`, `bench`, `example` and the documents, and the script of the planted bugs, are
adapted from [bitstream-io-rattle](https://github.com/jiayaoqijia/bitstream-io-rattle) and
[base62-rattle](https://github.com/jiayaoqijia/base62-rattle), under the same license and by the same authors.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
