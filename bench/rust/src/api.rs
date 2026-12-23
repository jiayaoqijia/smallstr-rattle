// Copyright 2026 The smallstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for the Rust crate. ../../src/api.rs has them for the port.

use smallstr::SmallString;

type Small = SmallString<[u8; 16]>;

// A copy of each word, in place.
pub fn from_strs(words: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for w in words {
        let s = Small::from_str(w.as_str());
        let s = std::hint::black_box(s);
        sum = sum.wrapping_add(s.len() as u64);
    }
    sum
}

// Each word, a character at a time.
pub fn pushes(words: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for w in words {
        let mut s = Small::new();
        for c in w.chars() {
            s.push(c);
        }
        sum = sum.wrapping_add(s.len() as u64);
    }
    sum
}

// Each word three times, which spills the longer ones.
pub fn push_strs(words: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for w in words {
        let mut s = Small::new();
        s.push_str(w.as_str());
        s.push_str(w.as_str());
        s.push_str(w.as_str());
        sum = sum.wrapping_add(s.len() as u64);
    }
    sum
}

// Each word, then its characters popped from the end.
pub fn pops(words: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for w in words {
        let mut s = Small::from_str(w.as_str());
        while let Some(c) = s.pop() {
            sum = sum.wrapping_add(c as u64);
        }
    }
    sum
}

// A prefix put in front of each word, and its first character removed.
pub fn edits(words: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for w in words {
        let mut s = Small::from_str(w.as_str());
        s.insert_str(0, "ab");
        let c = s.remove(0);
        sum = sum.wrapping_add(c as u64 + s.len() as u64);
    }
    sum
}

// Each word into a String.
pub fn into_strings(words: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for w in words {
        let s = Small::from_str(w.as_str());
        sum = sum.wrapping_add(s.into_string().len() as u64);
    }
    sum
}
