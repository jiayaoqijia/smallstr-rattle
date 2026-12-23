// Copyright 2026 The smallstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crate `smallstr` 0.3.1, one a line:
//
//     N OPS|ANSWERS = BYTES S
//
// N is the inline size, 4, 8 or 23, of a SmallString that starts empty. Numbers are hexadecimal; bytes are
// hexadecimal two digits each, `-` for none. OPS are tokens split by spaces: a letter, then its arguments. ANSWERS
// has one token for each op: `.` when there is nothing to say, a number, `-` for None, or `P` when the crate
// panics, which leaves the string as it was: the crate checks before it changes anything. BYTES are the string's
// bytes at the end, and S is 1 if it spilled, or x after a `g` (see below).
//
//     u BYTES    push_str              c CODE     push
//     p          pop                   t LEN      truncate
//     i IDX CODE insert                j IDX BYTES insert_str
//     r IDX      remove                x          clear
//     s          shrink_to_fit         v ADD      reserve
//     l          len                   q          spilled
//     e          is_empty              g          into_string, then from_string
//     f BYTES    from_str              n          into_inner: 1 and from_buf back, or 0; x after a `g`
//     b BYTES    from_buf of N bytes: 1, or 0 and the string as it was
//
// The first argument names the file to write; the folder is made if need be. A second, a seed, changes the cases.

use smallstr::SmallString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::panic::{self, AssertUnwindSafe};

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    // A character of one to four bytes.
    fn char(&mut self) -> char {
        let pick = [
            'a', 'Z', '0', ' ', '\u{7f}', '\u{80}', 'é', '\u{7ff}', '\u{800}', '€', '\u{ffff}', '\u{10000}', '😀',
            '\u{10ffff}',
        ];
        match self.below(3) {
            0 => pick[self.below(pick.len() as u64) as usize],
            1 => (b'a' + self.below(26) as u8) as char,
            _ => loop {
                if let Some(c) = char::from_u32(self.below(0x11_0000) as u32) {
                    break c;
                }
            },
        }
    }
    fn text(&mut self, most: u64) -> String {
        let n = self.below(most + 1);
        (0..n).map(|_| self.char()).collect()
    }
    // A place in the text, a boundary or not, or past its end.
    fn place(&mut self, len: usize) -> usize {
        self.below(len as u64 + 3) as usize
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn quiet<R>(f: impl FnOnce() -> R) -> Option<R> {
    panic::catch_unwind(AssertUnwindSafe(f)).ok()
}

fn case<const N: usize>(rnd: &mut Random) -> String {
    let mut s: SmallString<[u8; N]> = SmallString::new();
    let mut ops = Vec::new();
    let mut answers = Vec::new();
    // After into_string and from_string, whether the bytes are in place depends on the capacity that Rust's
    // `collect` gives a Vec, which the port's Vec doesn't share; from then on `spilled`, and
    // `into_inner`, which gives the array only in place, are written as x.
    let mut moved = false;
    let count = 1 + rnd.below(14);
    for _ in 0..count {
        let len = s.len();
        let (op, answer) = match rnd.below(18) {
            0 | 1 => {
                let t = rnd.text(6);
                s.push_str(&t);
                (format!("u {}", hex(t.as_bytes())), ".".to_string())
            }
            2 | 3 => {
                let c = rnd.char();
                s.push(c);
                (format!("c {:x}", c as u32), ".".to_string())
            }
            4 => (
                "p".to_string(),
                match s.pop() {
                    Some(c) => format!("{:x}", c as u32),
                    None => "-".to_string(),
                },
            ),
            5 => {
                let at = rnd.place(len);
                let a = match quiet(|| s.truncate(at)) {
                    Some(()) => ".".to_string(),
                    None => "P".to_string(),
                };
                (format!("t {:x}", at), a)
            }
            6 => {
                let at = rnd.place(len);
                let c = rnd.char();
                let a = match quiet(|| s.insert(at, c)) {
                    Some(()) => ".".to_string(),
                    None => "P".to_string(),
                };
                (format!("i {:x} {:x}", at, c as u32), a)
            }
            7 => {
                let at = rnd.place(len);
                let text = rnd.text(5);
                let a = match quiet(|| s.insert_str(at, &text)) {
                    Some(()) => ".".to_string(),
                    None => "P".to_string(),
                };
                (format!("j {:x} {}", at, hex(text.as_bytes())), a)
            }
            8 | 9 => {
                let at = rnd.place(len);
                let a = match quiet(|| s.remove(at)) {
                    Some(c) => format!("{:x}", c as u32),
                    None => "P".to_string(),
                };
                (format!("r {:x}", at), a)
            }
            10 => {
                s.clear();
                ("x".to_string(), ".".to_string())
            }
            11 => {
                s.shrink_to_fit();
                ("s".to_string(), ".".to_string())
            }
            12 => {
                let add = rnd.below(40) as usize;
                s.reserve(add);
                (format!("v {:x}", add), ".".to_string())
            }
            13 => match rnd.below(3) {
                0 => ("l".to_string(), format!("{:x}", s.len())),
                1 => ("q".to_string(), if moved { "x".to_string() } else { format!("{}", s.spilled() as u8) }),
                _ => ("e".to_string(), format!("{}", s.is_empty() as u8)),
            },
            14 => {
                s = SmallString::from_string(std::mem::replace(&mut s, SmallString::new()).into_string());
                moved = true;
                ("g".to_string(), ".".to_string())
            }
            15 => {
                let t = rnd.text(12);
                s = SmallString::from_str(&t);
                (format!("f {}", hex(t.as_bytes())), ".".to_string())
            }
            16 => match std::mem::replace(&mut s, SmallString::new()).into_inner() {
                Ok(buf) => {
                    s = SmallString::from_buf(buf).ok().unwrap();
                    ("n".to_string(), if moved { "x" } else { "1" }.to_string())
                }
                Err(back) => {
                    s = back;
                    ("n".to_string(), if moved { "x" } else { "0" }.to_string())
                }
            },
            _ => {
                // N bytes: often a text that fills them, sometimes random bytes.
                let mut buf = [0u8; N];
                if rnd.below(2) == 0 {
                    for b in buf.iter_mut() {
                        *b = rnd.next() as u8;
                    }
                } else {
                    let mut t = String::new();
                    while t.len() < N {
                        let c = rnd.char();
                        if t.len() + c.len_utf8() <= N {
                            t.push(c);
                        } else {
                            t.push('a');
                        }
                    }
                    buf.copy_from_slice(t.as_bytes());
                }
                let a = match SmallString::<[u8; N]>::from_buf(buf) {
                    Ok(t) => {
                        s = t;
                        "1".to_string()
                    }
                    Err(_) => "0".to_string(),
                };
                (format!("b {}", hex(&buf)), a)
            }
        };
        ops.push(op);
        answers.push(answer);
    }
    let spilled = if moved { "x".to_string() } else { format!("{}", s.spilled() as u8) };
    format!("{:x} {}|{} = {} {}", N, ops.join(" "), answers.join(" "), hex(s.as_bytes()), spilled)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("name the file to write");
    let seed: u64 = args.get(2).map(|s| s.parse().expect("a number")).unwrap_or(1);
    if let Some(dir) = std::path::Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).expect("make the folder");
        }
    }
    panic::set_hook(Box::new(|_| {}));
    let mut rnd = Random(seed);
    let mut out = String::new();
    let cases = 200_000;
    for k in 0..cases {
        let line = match k % 3 {
            0 => case::<4>(&mut rnd),
            1 => case::<8>(&mut rnd),
            _ => case::<23>(&mut rnd),
        };
        writeln!(out, "{}", line).unwrap();
    }
    std::fs::File::create(path).expect("create").write_all(out.as_bytes()).expect("write");
    println!("oracle: {} cases", cases);
}
