// Copyright 2026 The roaring-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use roaring::RoaringBitmap;

fn field(bytes: &[u8], pos: &mut usize) -> u32 {
    let i = *pos;
    *pos += 4;
    u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]])
}

fn replay(bytes: &[u8], pos: &mut usize) -> RoaringBitmap {
    let mut set = RoaringBitmap::new();
    let count = field(bytes, pos);
    for _ in 0..count {
        let op = field(bytes, pos);
        let x = field(bytes, pos);
        let y = field(bytes, pos);
        assert!(op < 4);
        let changed = match op {
            0 => set.insert(x) as u64,
            1 => set.remove(x) as u64,
            2 => set.insert_range(x..y),
            _ => set.remove_range(x..y),
        };
        assert!(changed == field(bytes, pos) as u64);
    }
    set
}

fn check(bytes: &[u8], pos: &mut usize, set: &RoaringBitmap) -> u64 {
    let len = field(bytes, pos) as u64;
    assert!(len == set.len());
    assert!(set.is_empty() == (len == 0));
    let mut cursor = set.iter();
    let mut first = None;
    let mut last = None;
    for i in 0..len {
        let expected = field(bytes, pos);
        assert!(cursor.next() == Some(expected));
        if i == 0 {
            first = Some(expected);
        }
        last = Some(expected);
    }
    assert!(cursor.next().is_none());
    assert!(cursor.next().is_none());
    assert!(set.min() == first);
    assert!(set.max() == last);
    len
}

fn full_domain() {
    // A u32 endpoint cannot express 2^32. Complete the final page explicitly.
    let top = u32::MAX;
    let mut keys = RoaringBitmap::new();
    assert!(keys.insert_range(0..top) == top as u64);
    assert!(keys.contains_range(0..top));
    assert!(!keys.contains(top));
    assert!(keys.insert(top));
    assert!(keys.is_full());
    assert!(keys.len() == 4294967296u64);
    assert!(keys.insert_range(0..top) == 0);
    assert!(keys.remove_range(1..top) == 4294967294u64);
    assert!(!keys.contains_range(0..top));
    assert!(keys.len() == 2);
    assert!(keys.min() == Some(0));
    assert!(keys.max() == Some(top));
    let mut cursor = keys.iter();
    assert!(cursor.next() == Some(0));
    assert!(cursor.next() == Some(top));
    assert!(cursor.next().is_none());
}

fn partial_words() {
    let mut set = RoaringBitmap::new();
    assert!(set.insert_range(0..65536) == 65536);
    assert!(set.remove(256));
    assert!(set.contains_range(1..256));
    assert!(!set.contains_range(1..320));
    assert!(set.contains_range(257..65535));
    assert!(!set.contains_range(192..257));
    assert!(set.remove_range(0..65536) == 65535);
    assert!(!set.contains_range(64..128));
    assert!(set.is_empty());
}

fn main() {
    let bytes = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut pos = 0;
    let mut pairs = 0;
    let mut keys = 0u64;
    while pos < bytes.len() {
        let a = replay(&bytes, &mut pos);
        let b = replay(&bytes, &mut pos);
        keys += check(&bytes, &mut pos, &a);
        keys += check(&bytes, &mut pos, &b);
        keys += check(&bytes, &mut pos, &a.union(&b));
        keys += check(&bytes, &mut pos, &a.intersection(&b));
        keys += check(&bytes, &mut pos, &a.difference(&b));
        keys += check(&bytes, &mut pos, &a.symmetric_difference(&b));
        pairs += 1;
    }
    assert!(pairs == 249);
    assert!(keys == 10739942);
    partial_words();
    full_domain();
    println!("{} ordered snapshots passed, 0 failed", pairs * 6);
    println!("{} keys checked, full domain passed", keys);
}
