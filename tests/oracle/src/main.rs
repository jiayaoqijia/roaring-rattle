// Copyright 2026 The roaring-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Emit the Rust result and the state after each operation, including failed updates.
use roaring::RoaringBitmap;
use std::io::{BufWriter, Write};

fn main() {
    let mut out = BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut set = RoaringBitmap::new();
    let mut run = |op: u32, x: u32, y: u32| {
        let result = match op {
            0 => set.insert(x) as u64,
            1 => set.remove(x) as u64,
            2 => set.contains(x) as u64,
            3 => set.insert_range(x..y),
            4 => set.remove_range(x..y),
            5 => set.contains_range(x..y) as u64,
            _ => { set.clear(); 0 }
        };
        let flags = set.contains(x) as u32
            + 2 * set.contains(y) as u32
            + 4 * set.is_empty() as u32
            + 8 * set.is_full() as u32;
        for v in [op, x, y, u32::try_from(result).unwrap(), u32::try_from(set.len()).unwrap(), flags] {
            out.write_all(&v.to_le_bytes()).unwrap();
        }
    };

    for x in [0, 1, 63, 64, 65535, 65536, 0x80000000, u32::MAX] {
        for op in [2, 0, 0, 2, 1, 1, 2] { run(op, x, x.wrapping_add(1)); }
    }
    for (a, b) in [(0, 0), (8, 2), (65533, 65539), (0, 65536), (0xffff0000, u32::MAX)] {
        for op in [5, 3, 5, 3, 4, 5, 4] { run(op, a, b); }
    }
    // Fragment a run, then check the entire page.
    run(3, 0, 65536);
    run(1, 64, 0);
    run(5, 0, 65536);
    for i in 0..65536 { run(2, i, 65535-i); }
    run(6, 0, 0);
    // Cross the array threshold in scrambled order.
    for i in 0..4608 { run(0, (i * 103) % 65536, i); }
    for i in 0..65536 { run(2, i, 65535-i); }
    run(6, 0, 0);
    let mut seed = 20261221u32;
    for i in 0..50000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = if i % 3 == 0 { seed } else { seed % 70000 };
        let y = x.saturating_add((seed >> 16) % 20);
        run((seed >> 27) % 6, x, y);
    }
}
