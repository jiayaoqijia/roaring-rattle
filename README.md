<p align="center"><img src="docs/logo.svg" width="112" alt="" /></p>
<h1 align="center">roaring-rattle</h1>
<p align="center">
  <strong>Compressed integer sets with proved set algebra and ordered iteration</strong><br />
  A Rattle port of the core set methods in <a href="https://docs.rs/roaring/0.12.0/roaring/">roaring 0.12.0</a><br />
  32-bit keys only. No serialization, rank or select. Binary operations scan 65,536 page slots.
</p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen"
    alt="Machine-checked proofs" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="No added axioms" />
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="No unsafe code" />
  <a href="#tests"><img src="https://img.shields.io/badge/operations-185%2C776-blue"
    alt="185,776 operations compared with Rust" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange"
    alt="Unaudited research" /></a><br />
  <img src="https://img.shields.io/badge/Rattle-3237c1496-blue" alt="Rattle commit 3237c1496" />
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555" alt="x86-64 Linux" />
  <a href="#ai-skill"><img src="https://img.shields.io/badge/AI%20skill-included-d97757"
    alt="AI skill included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-a42e2b"
    alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Formal verification</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a> · <a href="#faq">FAQ</a>
</p>

> [!WARNING]
> This is unaudited research. Rattle is a research preview. Do not use this in production.

Insert a range across a page boundary and remove one key. The length drops by one, the range is no longer
contained and all the other keys keep their membership. These statements hold for sparse arrays, packed
bitmaps and runs of consecutive integers.

From the [example](example/src/main.rt), the keys 65,534 and 65,535 share one page. The next three use another.

```rust
use roaring::RoaringBitmap;

let mut ids = RoaringBitmap::new();
assert!(ids.insert_range(65534..65539) == 5);
assert!(ids.remove(65536));
assert!(!ids.contains_range(65534..65539));
assert!(ids.len() == 4);

let mut selection = RoaringBitmap::new();
selection.insert_range(65535..65538);
let common = ids.intersection(&selection);
let mut it = common.iter();
assert!(it.next() == Some(65535));
assert!(it.next() == Some(65537));
assert!(it.next().is_none());
```

| Basis | Claim |
|:--|:--|
| **Proved** | Every public operation terminates without panic under Rattle's assumptions. |
| **Proved** | Point and range operations have the [set semantics](roaring/specs/Lib.antt) below. |
| **Proved** | The cached length equals the count of members among all 2³² keys. |
| **Proved** | Each binary operation gives the correct membership at every 32-bit key. |
| **Proved** | Each cursor step yields the least remaining key or reports exhaustion. |
| **Tested** | 185,776 operations and 1,494 ordered snapshots agree with the reference. |
| **No claim** | Identical layout, optimal compression, bounded memory use or equivalence with the Rust source. |

## Features

- All `u32` keys, including `u32::MAX`, with a `u64` count.
- Insertion, removal and membership tests for single keys and half-open ranges.
- Union, intersection, difference and symmetric difference on compressed pages.
- Borrowed ascending cursor with `next()`, plus `min()` and `max()`.
- An adaptive representation for each group of keys with a shared high half.
- No runtime dependencies beyond the Rattle standard library.

## Quickstart

Use x86-64 Linux with AVX2, GCC, Python 3, Rust and Bazelisk installed as `bazel`. Build
[Rattle](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md)
once, with enough time and memory for the compiler and standard library. The two checkouts are siblings.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/roaring-rattle.git
cd roaring-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/in.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/in.bin"
(cd tests/set_oracle && cargo run --release -- ../vectors/sets.bin)
bazel run //tests/set_test -- "$PWD/tests/vectors/sets.bin"
```

## Formal verification

The [contracts](roaring/src/lib.rt) refer to the [set model](roaring/specs/Lib.antt) written in AnTT.
The compiler generates obligations for each function, and the checker verifies the
[proofs](roaring/proofs) as part of the build. A successful `bazel build //...` is the verdict.
The development target is for diagnostics only.

```mermaid
flowchart LR
    S["RoaringBitmap API"] -->|human interpretation| M["AnTT model"]
    M --> C["Function contracts"]
    C --> G["Proof obligations"]
    R["Rattle implementation"] --> G
    G --> A["AnTT checker"]
    L["Invariants and lemmas"] --> A
    A --> B["Build verdict"]
```

### What is proved

A set is its membership function. The [definitions](roaring/specs/Lib.antt) use two operations to express updates.
At key `x`, `assign f x b` gives `b`. At every other key it gives the original `f`. The expression
`fill f lo hi b` does the same for all keys from `lo` up to but excluding `hi`.

1. **Single keys.** Insertion assigns true and removal assigns false. Each tells you whether a change occurred.
   The [caller](example/src/main.rt) uses these contracts to temporarily insert a key. Whether or not the key
   was already present, its [proof](example/proofs/Lib.antt) shows that the entire set is restored.
2. **Ranges.** Each update fills exactly the requested interval. The result counts only the changed keys.
   A range test succeeds exactly when every key in that interval belongs to the set.
3. **Cardinality.** The [count](roaring/specs/Lemmas.antt) is the sum of all membership bits in the universe.
   Changing a key subtracts its previous bit from the count and adds the new bit. This gives the invariant
   that makes a constant-time length query possible. Replacing a page subtracts its old population
   and adds the replacement's population. This holds across changes of representation.
4. **Set algebra.** For every `u32` key, union uses logical OR, intersection uses AND, difference
   keeps members only on the left and symmetric difference selects unequal membership bits.
5. **Order.** The [search contract](roaring/specs/Iter.antt) excludes every skipped key. The cursor
   advances one past each result, including `u32::MAX`. The extrema are absent exactly for empty sets.

No public method needs a precondition. The library uses `#![total]`, including for range loops and conversions
between page representations.

### What the proofs rest on

The model is a human reading of the upstream API. Readers need to judge that translation. The proof relies
on the Rattle front end, AnTT checker, standard library contracts, machine model and build environment.
Running out of stack or heap can still stop a program. See [SOUNDNESS.md](SOUNDNESS.md).

## Design

```mermaid
flowchart TD
    X["32-bit key"] --> H["High 16 bits choose a page"]
    X --> L["Low 16 bits choose a value"]
    H --> P{"Page representation"}
    P --> A["Array of 16-bit values"]
    P --> B["Bitmap of 1,024 words"]
    P --> R["Inclusive run"]
    P --> E["Missing page"]
    A --> M{"Present?"}
    B --> M
    R --> M
    L --> M
    E --> N["Absent"]
```

The directory is a hash map. A new page starts as a single run. A neighboring insertion extends the run.
Two separated keys use an array. A larger run that splits or gains a distant key converts to a bitmap.
An array converts when inserting a new value beyond 4,096 entries. At that threshold the 16-bit values
occupy as many bytes as a complete bitmap, excluding allocation overhead.

A lookup in a bitmap selects a word by division by 64. It selects one bit by the remainder.
The [word proof](roaring/proofs/Words.antt) shows that setting this bit preserves every other bit.
An array tests for equality with any element. Its [insertion proof](roaring/proofs/Arrays.antt) works at
any insertion position. The implementation uses binary search to choose the position.

Range updates split input at page boundaries. Each piece becomes an inclusive run, then a page union
or difference. Contiguous results can stay in run form. Mixed dense operations use 64-bit masks.
A complete page test uses run endpoints or counts the bits of a packed page. Partial bitmap checks count complete words between the unaligned edges. Sparse arrays can
expand into temporary bitmaps. The directory can retain empty pages.

```mermaid
flowchart LR
    X["Two sets"] --> P["Match high halves"]
    P --> E["Skip missing pairs"]
    P --> R["Combine runs directly"]
    P --> W["Combine 64-bit words"]
    R --> C["Replace page and adjust length"]
    W --> C
```

## API

All methods belong to `roaring::RoaringBitmap`.

| Method | Result |
|:--|:--|
| `new()` | An empty bitmap |
| `len()` | Number of members as `u64` |
| `is_empty()`, `is_full()` | Whether the length equals 0 or 2³², respectively |
| `clear()` | Removes every key |
| `contains(x)` | Whether `x` is present |
| `insert(x)`, `remove(x)` | Whether membership changed |
| `contains_range(lo..hi)` | Whether every key in the range is present |
| `insert_range(lo..hi)`, `remove_range(lo..hi)` | Number of changes as `u64` |
| `union(&other)`, `intersection(&other)` | A new set of keys in either input or in both |
| `difference(&other)`, `symmetric_difference(&other)` | A new set of left-only keys or keys in exactly one input |
| `min()`, `max()` | Smallest or largest key as `Option<u32>` |
| `iter()` | A borrowed `Iter` whose `next()` returns `Option<u32>` in ascending order |

Keys and endpoints are `u32`. If `lo >= hi`, range updates change nothing and `contains_range` returns true.
Use a separate point operation for the maximum key, since its exclusive upper bound cannot fit in a `u32`.

## What is missing

Ranges accept `Range<u32>` only. The cursor has an inherent `next` method. There is no `Iterator` trait
implementation, rank, select, operator overloading, serialization, SIMD API or 64-bit treemap.
Each run page holds one interval. Bitmaps may stay dense after deletions, and empty pages may persist until
`clear`. The Rust
[implementation](https://github.com/RoaringBitmap/roaring-rs/tree/f845305c4b6df310ad4aab9e355749c6badd56e4/roaring)
makes different storage choices.

## AI skill

The [skill](skills/roaring-rattle/SKILL.md) explains the Bazel dependency, range limits and reasoning about
membership in a caller. The plugin metadata is in [`.claude-plugin`](.claude-plugin).

## Layout

| Directory | Contents |
|:--|:--|
| [roaring/src](roaring/src) | Library and contracts |
| [roaring/specs](roaring/specs) | Set model and cardinality lemmas |
| [roaring/proofs](roaring/proofs) | Array, bitmap, directory and loop proofs |
| [example](example) | A caller that restores the original set |
| [tests](tests) | Rust oracle and Rattle comparison |
| [bench](bench) | Shared benchmark source |

## Tests

The [Rust oracle](tests/oracle/src/main.rs) records 185,776 operations. After each one, the
[Rattle test](tests/vector_test/src/main.rs) compares the return value, length, membership at two keys
and the empty and full flags. Cases include duplicate updates, the extreme keys, invalid and empty ranges,
a run crossing a page boundary, and 50,000 mixed operations. Two complete page scans check every low half
after splitting a run and after crossing the array threshold.

The [second oracle](tests/set_oracle/src/main.rs) checks Rust Roaring against `BTreeSet`. It generates
249 pairs of update histories and six ordered snapshots per pair, covering both operands and all four
results. The [replay](tests/set_test/src/main.rs) checks all 10,739,942 emitted keys, lengths, extrema,
change counts and repeated exhaustion. A separate test fills the 2³²-key domain, then deletes the
interior and checks that only the two endpoints remain.

### Planted bugs

The original point and range implementation rejected 16 deliberate errors, including returning
length modulo 256, checking the wrong key, swapping insertion with removal, and using the adjacent key in
a range loop. Three more kept the first key of a run after removing it, retained the wrong array elements
or made it impossible to clear a set bit. After optimizing the search and update paths, we also inverted the
array comparison and read the wrong bit before an update. Restoring the original code restored passing builds.

During the expansion we changed word masks, run endpoints, set operations, page counts, search direction
and page-boundary behavior. The builds left contract goals open or failed on specific values. A missing
method in an attempted population-count mutation was excluded.

## Benchmarks

Point-operation measurements from revision `a0a2c6e`. Millions of operations per second, best of seven runs on a shared x86-64 Linux machine. Both Rust builds
use Rust 1.97.1, release mode, LTO and one code generation unit. Rattle uses `o3` and assumes AVX2.
The [same source](bench/src/times.rs) serves both compilers.

| Keys | Operation | Rattle | Rust | Rust + AVX2 |
|:--|:--|--:|--:|--:|
| Consecutive | insert | 37.4 | 61.9 | 65.5 |
| Sparse | insert | 15.1 | 11.9 | 12.3 |
| Scrambled | insert | 24.0 | 56.2 | 61.7 |
| Consecutive | contains | 104.5 | 291.4 | 175.5 |
| Sparse | contains | 43.1 | 17.2 | 22.1 |
| Scrambled | contains | 105.4 | 139.6 | 144.6 |

Each sample makes 16 passes over 65,536 distinct keys. Insertion builds and drops a fresh set per pass.
Membership tests query a complete set, so all lookups succeed. Consecutive keys form a single run.
The sparse input spreads 16 keys apiece over 4,096 pages. Scrambled keys use the same page as the run,
in a different order, exercising array insertion and bitmap promotion.

The sparse workload favors this port. On a single page Rust is faster for both operations.
A hash lookup to find the page is still required here, even when every key shares the same high half.
These rates depend on the machine load and the key distribution.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Why 64 bits for the length?** A full bitmap has 4,294,967,296 keys. Its length exceeds the largest `u32`.

**What does a failed range test mean?** At least one key in the half-open interval is absent.
The method stops at the first page that fails the containment check.

**Does a compressed representation make a huge range inexpensive?** A full page can fit in a single run,
but disjoint runs on many pages can produce a large bitmap. Set algebra checks all 65,536 directory slots.
Iteration rescans a sparse page to find its next key, which can take quadratic time in that page’s population.

## Security

This research implementation is unaudited. See [SECURITY.md](SECURITY.md) for private reporting and
[SOUNDNESS.md](SOUNDNESS.md) for assumptions and exclusions.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Include a test and a successful complete build with changes.

## License and credits

[GPL-3.0-only](LICENSE). Thanks to the roaring-rs developers for the API and comparison implementation
and to the Rattle and AnTT developers for the tools. See [THIRD_PARTY.md](THIRD_PARTY.md).
