---
name: roaring-rattle
description: Combine compressed u32 sets, update ranges and prove cardinality and ordered traversal with RoaringBitmap.
license: GPL-3.0-only
---

# roaring-rattle

Use this library in research programs on x86-64 Linux. It is unaudited. The proofs target Rattle commit
`3237c1496bb7566637d2bacf51c67d8c984d4e56`.

## Build

Check for sibling checkouts of `rattle` and `roaring-rattle`. Set the consumer's `MODULE.bazel` with the actual paths.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "roaring_rattle")
local_path_override(module_name = "roaring_rattle", path = "../roaring-rattle")
```

Add `"@roaring_rattle//roaring"` and `"@rattle//library/std"` to the consumer's dependencies. See the
[example](../../example/src/main.rt) for a complete program. Run `bazel build //...` in the consumer checkout
to verify that program.

## Choose an operation

Import `roaring::RoaringBitmap` and construct an empty set with `RoaringBitmap::new()`.
Use `contains(x)` for membership. Calls to `insert(x)` and `remove(x)` return whether membership changed.
Use `len()` for the cardinality, which can reach 2³². Preserve its `u64` type.
Use `is_empty()`, `is_full()` or `clear()` directly.

The range methods take half-open `Range<u32>`. Empty and reversed ranges are always contained and change
nothing. The endpoint 2³² cannot be written as a `u32`. Use a separate point operation for `u32::MAX`.
Both range updates return the number of changes. Updates combine one interval per affected page.
Use `a.union(&b)`, `a.intersection(&b)`, `a.difference(&b)` and `a.symmetric_difference(&b)` to
construct new sets. Each checks 65,536 directory slots. Plan memory for dense output.
Use `let mut it = a.iter();` and call `it.next()` for ascending keys. This is a borrowed cursor with
an inherent method. Use `a.min()` and `a.max()` for extrema. All three queries return `Option<u32>`.
[Cursor contracts](../../roaring/specs/Iter.antt) exclude skipped members. Sparse pages are rescanned.

## Reason from the contract

Use [the model](../../roaring/specs/Lib.antt) from `Rattle.roaring.specs`. A set maps each natural number
to a Boolean. Restrict queries to the unsigned 32-bit universe. For point operations `assign f x b` returns
`b` at `x` and agrees with `f` elsewhere. For range updates `fill f lo hi b` does the same on `lo ≤ i < hi`.
Apply function extensionality to show that an update sequence leaves every membership bit unchanged,
as in [the caller proof](../../example/proofs/Lib.antt). The [lemmas](../../roaring/specs/Lemmas.antt)
relate assignment to cardinality without unfolding the full count.

Use the [quickstart](../../README.md#quickstart) to compare with Rust. See the
[scope](../../README.md#what-is-missing) before porting trait-based iterators, rank, select or serialization.
