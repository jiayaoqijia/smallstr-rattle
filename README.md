<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">smallstr-rattle</h1>

<p align="center">
  <strong>Small strings, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/murarth/smallstr"><code>smallstr</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/UTF--8-proved-brightgreen" alt="UTF-8: proved" />
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20smallstr%200.3.1-200%2C000%20cases-blue" alt="tested against smallstr 0.3.1: 200,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/murarth/smallstr"><img src="https://img.shields.io/badge/port%20of-smallstr-dea584?logo=rust&amp;logoColor=white" alt="port of: smallstr" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** every method gives exactly the bytes, the character or the error that a short contract says, in the words
> of Rattle's own `String`; the bytes are always UTF-8; and a method panics only at a place that isn't a boundary of a
> character, as the crate does. **Only tested, not proved:** that the port gives the same results as the Rust crate, in
> 200,000 cases; when the bytes are in place or on the heap (`spilled`), of which the contract says only that more than
> `N` bytes are on the heap; when `into_inner` gives the array and when the string; and the traits' output. **Missing:** `drain`, `drain_range`, `retain`, `grow`,
> `as_mut_str`, `as_mut_vec`, `into_boxed_str`, `from_buf_unchecked`, the comparisons with `str`, `String`, `OsStr` and
> `Cow`, indexing by ranges, `Extend` and `FromIterator`, and `serde`. **Limits:** after `into_string` and `from_string`
> the crate may keep a short string on the heap where the port keeps it in place; see [Benchmarks](#benchmarks) for the
> speed.

`smallstr` gives a `SmallString`, a string that keeps up to `N` bytes in the value itself, and moves to the heap
only when it has more, so short strings need no allocation. It is a `SmallVec` of bytes that are always UTF-8. This
port has the same type over [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle)'s proved `SmallVec`,
with the methods of `String`, and the same contracts as Rattle's `String`.

```rust
use smallstr::SmallString;

let mut s: SmallString<16> = SmallString::from_str("crate");
s.push('-');
s.push_str("v1");               // "crate-v1", 8 bytes, in place
s.insert_str(0, "small-");      // "small-crate-v1"
assert!(!s.spilled());
s.push_str(" and longer than sixteen bytes");
assert!(s.spilled());           // now on the heap
s.truncate(11);                 // panics if 11 isn't a boundary of a character
assert!(s.pop() == Some('e'));
let text: String = s.into_string();
```

| Claim | Basis |
|:--|:--|
| `from_str`, `from_string`, `push`, `push_str`, `insert`, `insert_str`, `truncate`, `clear` give exactly the bytes of the contract | **Proved**, for every input |
| `pop` and `remove` give the last or the given character and leave exactly the rest | **Proved** |
| `from_buf` accepts exactly the buffers that are UTF-8, and gives back the others | **Proved** |
| The bytes are always UTF-8, so `as_str` is safe | **Proved** |
| `truncate`, `insert`, `insert_str` and `remove` panic only at a place that isn't a boundary, or `remove` at the end | **Proved** |
| Nothing else panics, every call ends, and no memory is read or written that shouldn't be | **Proved** |
| It gives the same results as the Rust crate, in 200,000 cases | **Tested** |
| When the bytes are in place | **Tested**, and proved only for more than `N` bytes |
| As fast as the crate or faster, but `insert_str` 1.9× and `pop` 1.1× slower | **Measured**, on one machine |

## Features

- **Up to `N` bytes in place**, for any `N`, and on the heap past them; `shrink_to_fit` moves them back.
- **The methods of `String`**, with its contracts: `push`, `push_str`, `pop`, `truncate`, `insert`, `insert_str`,
  `remove`, `clear`, `reserve`, `as_str`, `into_string`, and `from_str`, `from_string`, `from_buf`, `into_inner`.
- **The traits of `String`**: `Deref` to `str`, `Clone`, `Default`, `From<&str>`, `From<String>`, `From<char>`,
  `FromStr`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `fmt::Write`, `Display` and `Debug`, with the laws
  that Rattle proves for text.
- **The UTF-8 invariant is proved**, so a proof of yours can rely on `as_str` without a check: the
  [example](example) has two.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/smallstr-rattle.git
cd smallstr-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 10 minutes here. This
library's own proofs, with those of `smallvec`, take about 15 minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "smallstr_rattle")
local_path_override(module_name = "smallstr_rattle", path = "../smallstr-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@smallstr_rattle//smallstr",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a
`SmallString` as the list of its bytes, as it sees a `String`, and the struct carries the invariant that they are
UTF-8. These are the contracts, from [`smallstr/src/lib.rt`](smallstr/src/lib.rt), with `old` and `new` the bytes
before and after:

```
from_str s           = the bytes of s                  push c       : new = old ++ encode c
push_str s           : new = old ++ s                  pop          : Takes IsLast old result new
truncate len         : new = take len old, and it panics only when len isn't a boundary of old
insert_str i s       : new = (take i old ++ s) ++ drop i old, and it panics only when i isn't a boundary
remove i             : IsFirst (drop i old) result rest, and new = take i old ++ rest; it panics only when i
                       isn't a boundary or is the end
from_buf buf         = Ok of buf when buf is UTF-8, else Err with buf
into_string          = a String of the same bytes
```

`encode`, `Takes`, `IsLast`, `IsFirst` and the boundaries are those of Rattle's library, in
`Rattle.core.specs.Text.Utf8` and `Rattle.core.specs.Text.Str`, so a fact proved about a `String` holds for a
`SmallString` too.

```mermaid
flowchart LR
    src["<b>smallstr/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    vec["<b>smallvec</b><br/>proved SmallVec"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>smallstr/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new`, `with_capacity` | No bytes |
| `from_str`, `from_string` | The bytes of the text or the `String` |
| `from_buf` | `Ok` of the buffer when it is UTF-8, else `Err` with the buffer |
| `len`, `is_empty`, `inline_size`, `capacity` | The length, whether it is 0, `N`, and a capacity at least the length |
| `spilled` | `true` when there are more than `N` bytes |
| `as_str`, `as_bytes` | The bytes, and that they are UTF-8 |
| `push`, `push_str` | The bytes of the character or the text after the others |
| `pop` | The last character and the rest, or `None` for an empty string |
| `truncate`, `clear` | The first `len` bytes, panicking only when `len` isn't a boundary; no bytes |
| `insert`, `insert_str` | The character or the text at the place, panicking only when it isn't a boundary |
| `remove` | The character at the place and the rest, panicking only when it isn't a boundary or is the end |
| `reserve`, `reserve_exact`, `shrink_to_fit` | The same bytes |
| `into_string`, `into_inner` | A `String` of the same bytes; the array or the string itself |

Nothing panics but those, and every call ends. Every method keeps the bytes UTF-8, which is what makes `as_str`'s
one `unsafe` call, `str::from_utf8_unchecked`, proved safe. [`example`](example) has `tagged`, whose contract says
what a name joined to a tag is, and `same_text`, whose contract says that a text turned into a `SmallString` and back
into a `String` is the same text.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review, in [`smallstr/src`](smallstr/src); they are those of Rattle's `String`, and the 200,000 cases
  check them against the crate.
- **`smallvec`.** The port calls the proved methods of a copy of
  [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle), which the same build checks.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, of `smallstr` alone:

| Code | Contracts | Names of Rattle's specs | Proofs of the code and the laws |
|--:|--:|--:|--:|
| 289 | 63 | 7 | 215 |

Little of it was new. The contracts are those of Rattle's `String`, and so are the proofs of the hard parts, the
boundary of a character and the last character; the UTF-8 lemmas are Rattle's too. What was left was to carry the
UTF-8 invariant through the calls of `SmallVec`, whose contracts speak of clones, and one splice of `split_off`,
`truncate` and two appends, which `remove` and `insert_str` share.

## Design

A `SmallString<N>` holds a `SmallVec<u8, N>` and a ghost field that says its bytes are UTF-8. Each method calls the
`SmallVec` and gives the proof that the bytes stay UTF-8. `remove`, `insert` and `insert_str` go through one splice:
`split_off` at the end of the range, `truncate` to its start, then the new text and the tail appended. The crate
moves the tail in place with `ptr::copy`, and so does no allocation; the port's `split_off` makes a second
`SmallVec`, which is in place too when the tail fits `N`.

## API

| Part | Available |
|:--|:--|
| Building | `new`, `with_capacity`, `from_str`, `from_string`, `from_buf`, and `From<&str>`, `From<String>`, `From<char>`, `FromStr`, `Default`, `Clone` |
| Reading | `len`, `is_empty`, `capacity`, `inline_size`, `spilled`, `as_str`, `as_bytes`, `Deref` to `str` |
| Changing | `push`, `push_str`, `pop`, `truncate`, `clear`, `insert`, `insert_str`, `remove`, `reserve`, `reserve_exact`, `shrink_to_fit`, `fmt::Write` |
| Giving up | `into_string`, `into_inner` |
| Comparing | `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, as text |
| Showing | `Display`, `Debug` |
| `FromUtf8Error<N>` | `as_bytes`, `into_buf`, `utf8_error` |

`SmallString<N>` takes the size where the crate takes an array type: `SmallString<16>` for `SmallString<[u8; 16]>`.

### What is missing

- `drain` and `drain_range`, `retain` (which takes a closure), `grow`, `as_mut_str`, the unsafe `as_mut_vec` and
  `from_buf_unchecked`, and `into_boxed_str`.
- Comparisons with `str`, `&str`, `String`, `OsStr`, `OsString` and `Cow`, indexing by ranges, `Extend` and
  `FromIterator`, `AsRef`, `Borrow`, and the `serde` feature.

## Use it with an AI model

[`skills/smallstr-rattle`](skills/smallstr-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/smallstr-rattle
/plugin install smallstr-rattle@smallstr-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/smallstr-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the names of my table's columns in small strings of 24 bytes, build each from a prefix and a number, and prove
> that every name starts with its prefix.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`smallstr/src`](smallstr/src) | The code, with its contracts |
| [`smallstr/specs`](smallstr/specs) | The names of Rattle's text specs that the contracts use |
| [`smallstr/proofs`](smallstr/proofs) | The proofs of the code, and the laws of the traits |
| [`smallvec`](smallvec) | The copy of smallvec-rattle's `SmallVec`, with its proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 200,000 cases, and compares each with what the Rust crate 0.3.1 gave: a third each with
`N` of 4, 8 and 23. Each case starts empty and makes 1 to 14 calls, chosen at random among all of those in the API
table, with texts of up to 12 characters of one to four bytes, places that are boundaries, inside a character or past
the end, and buffers of `N` bytes that are UTF-8 or random. It compares the answer of each call, which includes
whether the crate panicked, and the bytes and `spilled` at the end. After `into_string` and `from_string`, a case no
longer compares `spilled` and `into_inner`, since whether the crate keeps the bytes in place then depends on the
capacity that Rust's `Vec` gave them. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>16 planted bugs, and the build refused each of them</b></summary>

Each bug went into a copy of the code, one at a time, and the build was run on it. Here are those that the build
refused with an open goal of a contract, or with a proof that a value breaks:

| Bug | What refused it |
|:--|:--|
| `from_str` copies nothing | The goal `result ≡ s.now` of `from_str` |
| `push` writes one byte for every character below 256 | The goal `self.new ≡ self.old ++ encode ch` |
| `push_str` appends the text twice | The goal `self.new ≡ self.old ++ s.now` |
| `pop` gives `None` and still drops a character | The proof of `Takes IsLast`, over an empty rest |
| `truncate` keeps half of the bytes | The goal `self.new ≡ take len self.old`, and the proof of UTF-8 at `len = 1` |
| `insert` puts the character one byte after the place | The goal that it panics only where `insert_str` does, and an overflow |
| `insert_str` puts the text over the front | The goal `self.new ≡ (take idx self.old ++ s.now) ++ drop idx self.old` |
| `remove` takes one byte too few | The goal `IsRange` of the splice |
| `char_range`, under `remove`, ends one byte early | The proof of where the character ends, at a 3-byte text |
| `clear` keeps the first byte | The goals `self.new ≡ []` and UTF-8 |
| `is_empty` is true for one byte | The goal `result ≡ eqb (length self.now) 0` |
| `from_buf` accepts every buffer | The goals of UTF-8 and of `Err` |
| `into_inner` never gives the array | The goal of `into_inner` |
| `clone` gives an empty string | The goal `is_clone` |
| `write_str` writes the text twice | The goal of `fmt::Write` |
| `From<char>` pushes the character twice | The goal `from_gives` |

Three harmless changes were accepted, as they should be: the bound of `push` written `128` for `0x80`, `clear` as
`truncate(0)`, and another `String` in the arm of `into_string` that can't happen. Eight other bugs were refused only
because a proof no longer fit the code, and aren't counted: they were in `pop` (two), `truncate` (two), `char_range`,
`into_string` and the splice (two).

</details>

## Benchmarks

Nanoseconds for each word, and the lower the better, over 1,000 words of 1 to 12 characters, some of two to four
bytes, in a `SmallString` of 16 bytes. `Rust` is `smallstr` 0.3.1, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. Each figure is the best of three runs,
each the best of nine, of 20 rounds.

| Call | Port | Rust | Rust, AVX2 | Port against the faster Rust |
|:--|--:|--:|--:|:--|
| `from_str` | 10.6 | 13.7 | 15.3 | 1.3× faster |
| `push`, a character at a time | 102.0 | 114.9 | 132.5 | 1.1× faster |
| `push_str` three times, which spills | 60.9 | 138.0 | 133.8 | 2.2× faster |
| `pop` to the end | 123.0 | 116.0 | 107.5 | **1.14× slower** |
| `insert_str` at 0, then `remove(0)` | 91.9 | 50.4 | 47.7 | **1.9× slower** |
| `into_string` | 54.1 | 54.4 | 55.3 | the same |

`insert_str` and `remove` are slower because the port splits the tail off into a second `SmallVec` and appends it back,
where the crate moves it in place with `ptr::copy`. `pop` decodes the last character with Rattle's proved
`chars().next_back()`. The Rust figures vary from run to run by up to two times in `push_str`; the best is shown. Run
it on your machine with the commands of the [quickstart](#quickstart).

## FAQ

**Why does `truncate` panic past the end, when `String::truncate` doesn't?** The crate checks that the length is a
boundary of a character, and a place past the end isn't one, so it panics; the port does the same, and its contract
says so.

**Is the UTF-8 checked at run time?** No, it is proved. `from_buf` checks the bytes it is given, as the crate does,
and every other method keeps them UTF-8 by its proof, so `as_str` needs no check.

**Is it constant time?** No. Don't use it for secrets where the time can be measured.

**Which of the crate's advisories does this rule out?** RustSec lists one, RUSTSEC-2026-0215, which says that
`smallstr` is no longer maintained. It is not about a bug, and this port doesn't change it: the port follows the
crate's interface, and isn't a maintained fork of it.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/smallstr-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface is that of the Rust crate
[`smallstr`](https://github.com/murarth/smallstr) by Murarth, under MIT or Apache-2.0, whose notices are in
[`licenses/smallstr`](licenses/smallstr). The `SmallVec` is [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle)'s.
[THIRD_PARTY.md](THIRD_PARTY.md) has the details.
