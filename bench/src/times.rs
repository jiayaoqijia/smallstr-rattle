// Copyright 2026 The smallstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the calls over 1,000 words of 1 to 20 bytes. This file also compiles against the Rust crate `smallstr`,
// with which it compares, through rust/src/api.rs: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

fn words(n: usize) -> Vec<String> {
    let pick = ['a', 'z', 'q', 'é', '€', 'ß', 'k', '😀', 'm', ' '];
    let mut out: Vec<String> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let len = 1 + (state >> 59) as usize % 12;
        let mut w = String::new();
        for _ in 0..len {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            w.push(pick[(state >> 60) as usize % pick.len()]);
        }
        out.push(w);
    }
    out
}

const RUNS: usize = 9;
const WORDS: usize = 1000;
const ROUNDS: u64 = 20;

fn best(f: &dyn Fn() -> u64) -> u64 {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let t = Instant::now();
        for _ in 0..ROUNDS {
            black_box(f());
        }
        best = best.min(t.elapsed().as_nanos() as u64);
    }
    best
}

fn report(name: &str, best: u64) {
    // Nanoseconds for each word, in tenths.
    let tenths = best * 10 / (ROUNDS * WORDS as u64);
    println!("{:<14} {:>6}.{} ns/word", name, tenths / 10, tenths % 10);
}

pub fn all() {
    let w = words(WORDS);
    let start = Instant::now();
    while start.elapsed().as_millis() < 300 {
        black_box(api::push_strs(black_box(&w)));
    }
    report("from_str", best(&|| api::from_strs(black_box(&w))));
    report("push", best(&|| api::pushes(black_box(&w))));
    report("push_str x3", best(&|| api::push_strs(black_box(&w))));
    report("pop", best(&|| api::pops(black_box(&w))));
    report("insert_str", best(&|| api::edits(black_box(&w))));
    report("into_string", best(&|| api::into_strings(black_box(&w))));
}
