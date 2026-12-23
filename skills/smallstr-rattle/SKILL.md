---
name: smallstr-rattle
description: "Use smallstr-rattle, proved small strings for Rattle, with the interface of the Rust crate `smallstr`: SmallString<N>, which keeps up to N bytes in place and the rest on the heap, with String's methods (push, push_str, pop, truncate, insert, insert_str, remove, clear, as_str, into_string, from_buf) and its contracts. Use when Rattle code (.rt files) needs many short strings without an allocation each, when porting Rust code that uses `smallstr`, or when a proof has to say what bytes a short string holds."
license: GPL-3.0-only
---

# smallstr-rattle

Small strings as the Rust crate `smallstr` 0.3.1 has them, over a proved `SmallVec<u8, N>`. Their contracts are
those of Rattle's `String`, and are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `smallstr-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/smallstr-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "smallstr_rattle")
   local_path_override(module_name = "smallstr_rattle", path = "../smallstr-rattle")
   ```

3. Add `"@smallstr_rattle//smallstr"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use smallstr::SmallString;

let mut s: SmallString<16> = SmallString::from_str("name");
s.push('-');                     // in place while there are 16 bytes or fewer
s.push_str("tag");
s.insert_str(0, "a ");           // panics unless 0 is a boundary of a character
let c = s.remove(0);             // panics at the end, or inside a character
s.truncate(4);                   // panics unless 4 is a boundary; a place past the end isn't one
let last: Option<char> = s.pop();
let text: &str = s.as_str();
let owned: String = s.into_string();
```

- **The size is a number**, `SmallString<16>`, where the crate takes an array, `SmallString<[u8; 16]>`.
- `from_buf([u8; N])` gives `Err(FromUtf8Error)` for bytes that aren't UTF-8; `into_inner` gives the array only when
  all `N` bytes are there and in place.
- It derefs to `str`, and has `Clone`, `Default`, `From<&str>`, `From<String>`, `From<char>`, `FromStr`, the
  comparisons, `Hash`, `fmt::Write`, `Display` and `Debug`.
- No `drain`, `retain`, `as_mut_str`, `as_mut_vec`, `from_buf_unchecked`, `Extend`, `FromIterator` or `serde`.

## Prove with it

In a clause, a `SmallString` is the list of its bytes, as a `String` is, and the words are those of
`Rattle.core.specs.Text.Str` and `Rattle.core.specs.Text.Utf8`:

| Call | Contract |
|:--|:--|
| `from_str s`, `from_string s` | `result ≡ s.now`, `result ≡ s` |
| `push ch`, `push_str s` | `self.new ≡ self.old ++ encode ch`, `self.new ≡ self.old ++ s.now` |
| `pop` | `Takes IsLast self.old result self.new` |
| `truncate len` | `self.new ≡ take len self.old`; panics only if `¬ (IsBoundary self.old len)` |
| `insert_str idx s` | `self.new ≡ (take idx self.old ++ s.now) ++ drop idx self.old`; the same panic |
| `remove idx` | the character that starts at `idx`, and the bytes around it; panics also at the end |
| `from_buf buf` | `Ok text` with `IsUtf8 buf × (text ≡ buf)`, or `Err e` with `¬ (IsUtf8 buf) × (e.buf ≡ buf)` |
| `as_str` | `result.now ≡ self.now`, and `is_utf8 self.now ≡ true` |
| `spilled` | `N < length self.now → result ≡ true`, and nothing for fewer bytes |

For a contract over joined texts, add `with_lists` and `append_assoc` to the rule set, as the example does.

## Don't

- Don't call `truncate` with a length past the end, as you could with a `String`: it panics.
- Don't rely on `spilled` being `false` for a short string. It is only tested, and after `from_string` a short string
  may be in place here and on the heap in the crate.
- Don't take the time of a call as independent of the data. It isn't proved.
