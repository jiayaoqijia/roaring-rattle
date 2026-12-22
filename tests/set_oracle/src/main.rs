// Copyright 2026 The roaring-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Write pairs of construction histories followed by ordered keys for both operands
//! and each binary result. Cross-check the crate against ordered standard sets.
use roaring::RoaringBitmap;
use std::collections::BTreeSet;
use std::io::{BufWriter, Write};

type History = Vec<(u32, u32, u32)>;

fn put(out: &mut impl Write, value: u32) {
    out.write_all(&value.to_le_bytes()).unwrap();
}

fn build(out: &mut impl Write, ops: &History) -> (RoaringBitmap, BTreeSet<u32>) {
    let mut set = RoaringBitmap::new();
    let mut tree = BTreeSet::new();
    put(out, ops.len().try_into().unwrap());
    for &(op, x, y) in ops {
        for v in [op, x, y] { put(out, v); }
        let old = tree.len();
        let changed = match op {
            0 => { tree.insert(x); set.insert(x) as u64 }
            1 => { tree.remove(&x); set.remove(x) as u64 }
            2 => { tree.extend(x..y); set.insert_range(x..y) }
            3 => { for k in x..y { tree.remove(&k); } set.remove_range(x..y) }
            _ => unreachable!(),
        };
        assert_eq!(changed, old.abs_diff(tree.len()) as u64);
        put(out, changed.try_into().unwrap());
    }
    (set, tree)
}

fn snapshot(out: &mut impl Write, set: &RoaringBitmap, tree: &BTreeSet<u32>) -> u64 {
    assert_eq!(set.len(), tree.len() as u64);
    assert_eq!(set.min(), tree.first().copied());
    assert_eq!(set.max(), tree.last().copied());
    assert!(set.iter().eq(tree.iter().copied()));
    put(out, set.len().try_into().unwrap());
    for x in set.iter() { put(out, x); }
    set.len()
}

fn main() {
    let mut out = BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut pairs = 0;
    let mut keys = 0;
    let mut emit = |left: &History, right: &History| {
        let (a, x) = build(&mut out, left);
        let (b, y) = build(&mut out, right);
        keys += snapshot(&mut out, &a, &x);
        keys += snapshot(&mut out, &b, &y);
        keys += snapshot(&mut out, &(&a | &b), &(&x | &y));
        keys += snapshot(&mut out, &(&a & &b), &(&x & &y));
        keys += snapshot(&mut out, &(&a - &b), &(&x - &y));
        keys += snapshot(&mut out, &(&a ^ &b), &(&x ^ &y));
        pairs += 1;
    };
    let top = u32::MAX;
    let boundary = vec![0, 1, 63, 64, 65, 65535, 65536, 65537, 0x80000000, top - 1, top];
    let mut shapes: Vec<History> = vec![
        vec![], vec![(0, top, 0)], vec![(0, 0, 0), (1, 0, 0)],
        boundary.into_iter().rev().map(|x| (0, x, 0)).collect(),
        vec![(2, 0, 65536)], vec![(2, 65532, 65540), (3, 65535, 65537)],
        vec![(2, top - 65535, top), (0, top, 0), (1, top - 63, 0)],
        vec![(2, 8, 2), (2, 0, 65536), (3, 0, 65536), (3, top, 0)],
    ];
    for n in [4095, 4096, 4097] {
        shapes.push((0..n).map(|i| (0, (i * 103) % 65536, 0)).collect());
    }
    for a in &shapes {
        for b in &shapes { emit(a, b); }
    }
    let mut state = 0x524f4152u32;
    let mut next = || { state = state.wrapping_mul(1664525).wrapping_add(1013904223); state };
    for i in 0..128 {
        let mut random_side = || -> History {
            (0..40).map(|_| {
                let op = next() >> 30;
                let n = next();
                let x = match i % 4 {
                    0 => n % 512,
                    1 => 65536 - 256 + n % 512,
                    2 => top - n % 512,
                    _ => n,
                };
                (op, x, x.saturating_add(next() % 129))
            }).collect()
        };
        emit(&random_side(), &random_side());
    }
    out.flush().unwrap();
    println!("{pairs} pairs, {} snapshots, {keys} ordered keys", pairs * 6);
}
