// Copyright 2026 The roaring-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Both compilers run this file, with identical keys.
use roaring::RoaringBitmap;
use std::hint::black_box;
use std::time::Instant;

fn keys(mode: u8) -> Vec<u32> {
    let mut out = Vec::new();
    for i in 0..65536u32 {
        let x = if mode == 0 {
            i
        } else if mode == 1 {
            // Sixteen distinct low halves per page.
            (i % 4096) * 65536 + (i / 4096) * 43
        } else {
            i * 103 % 65536
        };
        out.push(x);
    }
    out
}

fn bench(mode: u8, name: &str, insert: bool) {
    let xs = keys(mode);
    let mut base = RoaringBitmap::new();
    for &x in &xs { base.insert(x); }
    assert!(base.len() == 65536);
    let mut best = u64::MAX;
    let rounds = 16;
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..rounds {
            if insert {
                let mut set = RoaringBitmap::new();
                for &x in black_box(&xs) { set.insert(x); }
                black_box(set);
            } else {
                let mut seen = 0u32;
                for &x in black_box(&xs) { seen += base.contains(x) as u32; }
                black_box(seen);
            }
        }
        let ns = start.elapsed().as_nanos() as u64;
        if ns < best { best = ns; }
    }
    let rate = 65536 * rounds * 10000 / best;
    let action = if insert { "insert" } else { "contains" };
    println!("{} {} | {}.{} M/s", name, action, rate / 10, rate % 10);
}

pub fn all() {
    for insert in [true, false] {
        bench(0, "consecutive", insert);
        bench(1, "sparse", insert);
        bench(2, "scrambled", insert);
    }
}
