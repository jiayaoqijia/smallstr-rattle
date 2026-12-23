# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** that the port gives the same results as the Rust crate (200,000 cases); when the bytes
> are in place, of which the contracts say only that more than `N` bytes are on the heap; and what `Display`, `Debug`
> and `utf8_error` print. **Missing:** `drain`, `drain_range`, `retain`, `grow`, `as_mut_str`, `as_mut_vec`,
> `into_boxed_str`, `from_buf_unchecked`, the comparisons with other string types, `Extend`, `FromIterator` and
> `serde`. **Neither proved nor tested:** anything about time.

## What is proved

**A `SmallString` is the list of its bytes, and they are always UTF-8.** The struct holds a ghost field with the proof
`is_utf8 bytes ≡ true`, so every method that makes or changes one has to prove it again. The contracts in
[`smallstr/src/lib.rt`](smallstr/src/lib.rt) are those of Rattle's `String`, and use its words from
`Rattle.core.specs.Text`:

- `new` and `with_capacity` give no bytes; `from_str` and `from_string` the bytes of the text.
- `from_buf` gives `Ok` with the buffer exactly when it is UTF-8 (`IsUtf8`), and else `Err` with the buffer.
- `push` appends `encode ch`, the UTF-8 of the character, and `push_str` the bytes of the text.
- `pop` gives the last character and leaves the rest (`Takes IsLast`), or `None` and no change for an empty string.
- `truncate len` keeps `take len` of the bytes, and panics only when `len` isn't a boundary of a character
  (`IsBoundary`), which a place past the end isn't.
- `insert` and `insert_str` put the bytes at the place, and panic only when it isn't a boundary.
- `remove idx` gives the character that starts at `idx` and leaves the bytes before and after it, and panics exactly
  when `idx` isn't a boundary or is the end.
- `len`, `is_empty`, `inline_size`, `as_str`, `as_bytes`, `into_string`, `into_inner`, `reserve`, `reserve_exact`,
  `shrink_to_fit` and `clear` say what they give in terms of the bytes; `capacity` is at least the length, and
  `spilled` is `true` when there are more than `N` bytes.
- `FromUtf8Error`'s `as_bytes` and `into_buf` give the buffer.

**The traits keep their laws.** `PartialEq`, `Eq`, `PartialOrd` and `Ord` compare the bytes as Rattle compares text,
`Hash` hashes them as it hashes text, and [`smallstr/proofs/Impls.antt`](smallstr/proofs/Impls.antt) proves that they
are an equivalence and a total order, and that equal strings hash alike. `Clone` and `From` give the same bytes.

**`as_str` is safe.** Its one `unsafe` call, `str::from_utf8_unchecked`, needs UTF-8, which the invariant gives.

**They never panic but where the contracts say, and always end.** Every index, every subtraction and every cast is
proved to be in range.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, `smallvec` included, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does it behave as the Rust crate does? | 200,000 cases give the same results. The contracts say nothing of the crate |
| Are the bytes in place when there are `N` or fewer? | The tests compare `spilled` with the crate, but after `into_string` and `from_string` the two may differ, since Rust's `Vec` then chooses the capacity |
| Is the text of `Display`, `Debug` and an error right? | The example prints some. No contract |
| Does the time depend on the data? | Yes: on the length, and on where a string moves to the heap |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are those
  of Rattle's `String`.
- **`smallvec`**, a copy of [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle), whose contracts the
  same build proves.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The contracts of Rattle's standard library**, for `str`, `String`, `char` and the traits, and its model of the
  processor and of Linux.

## How the build was checked

Bugs were planted in the code, one at a time, and the build was run on each: see [the README](README.md#tests). A bug
counts only if the build refused it with an open goal or a proof that a value breaks.
