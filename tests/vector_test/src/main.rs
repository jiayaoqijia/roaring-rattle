// Copyright 2026 The roaring-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use roaring::RoaringBitmap;

fn field(s: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]])
}

fn main() {
    let s = std::fs::read(&std::env::args().nth(1).unwrap()).unwrap();
    let mut set = RoaringBitmap::new();
    let mut at = 0;
    while at < s.len() {
        let x = field(&s, at + 4);
        let y = field(&s, at + 8);
        let result = match field(&s, at) {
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
        assert!(result == field(&s, at + 12) as u64);
        assert!(set.len() == field(&s, at + 16) as u64);
        assert!(flags == field(&s, at + 20));
        at += 24;
    }
    assert!(at / 24 == 185776);
    println!("{} operations passed, 0 failed", at / 24);
}
