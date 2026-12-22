# Scope of the proofs

## Claims

No [public method](roaring/src/lib.rt) has a precondition. The library is total under Rattle's model.
The proof covers termination, arithmetic, indexing and casts.

The [set model](roaring/specs/Lib.antt) is a function from natural numbers to Booleans. Its universe of interest
is 0 through 2³² − 1. The equations for updates fix the entire function, even at keys the caller never queries.

- `new` and `clear` give a constantly false function. `contains` evaluates the function at the supplied key.
- `insert` sets just that key to true. `remove` sets it to false. Both return true exactly when a change occurs.
- The range updates set just the keys in the half-open interval and return the absolute difference in cardinality,
  with the direction of the difference proved separately for insertion and removal.
- `contains_range` returns true if and only if all keys in the interval are present. This includes empty intervals.
- `len` is the number of keys present in the universe. `is_empty` and `is_full` compare that count with 0 and 2³².

- Each binary result fixes membership at every key below 2³² by the Boolean truth table of its operation.
  The outer loop proves that all earlier pages are correct and later pages remain empty.
- [Cursor search](roaring/specs/Iter.antt) starts at zero. Each step either certifies absence through the
  end or returns the least remaining member and advances to its successor. Its position can reach 2³².
  Reverse ranks give the greatest member for `max`. No sorted-array assumption enters these proofs.

## How representation enters the proof

For any key, `contents` uses its high 16 bits to select a page, then the low 16 bits to test membership.
An absent page represents the empty set. For a present page, `local` inspects the representation.

- A run uses an inclusive comparison against each endpoint.
- An array asks whether any element equals the low half. The set semantics need neither sorting nor uniqueness.
- A bitmap tests the selected bit of one of 1,024 words. A [word update](roaring/proofs/Words.antt)
  accounts for other bits of the same word as well as every other word.

All three satisfy the same equation for an update. The directory proof uses the standard hash map's lookup
contracts to account for other pages. The cached cardinality equals a mathematical sum of membership bits.
The [change lemma](roaring/specs/Lemmas.antt) proves the effect of assignment by induction on the sum's length.
The replacement lemma counts each page's overlap with an arbitrary prefix and specializes to the
entire domain. [Page count](roaring/proofs/PageCount.antt) connects run arithmetic and word populations
to the same sum. [Word masks](roaring/proofs/Combining.antt) establish the meaning of packed combinations.
The [example proof](example/proofs/Lib.antt) uses the public equations to undo an insertion of a fresh key.

## Limits

The proof concerns membership, order and cardinality. It does not establish a canonical representation, the order
of internal arrays, an optimal compression ratio, an exact memory footprint or acceptable latency.
The model is a human reading of the API. Agreement with the Rust crate on all inputs remains unproved.
The Rust comparison, the benchmark and the example's I/O and assertions are experiments.

A full traversal can yield over four billion keys. A set can keep allocated pages after their last members
are removed. Memory and stack exhaustion can stop execution. These failures lie outside the totality model.
For less trusted inputs, bound the range lengths and number of distinct pages according to available resources.

## Trusted components

Read Rattle's
[threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
The specification, contracts, front end, AnTT checker, machine and operating system models, standard library
contracts and build tools must all be trusted. Compiler mistakes can cause the verified program to differ from
the source the reader sees. Caches can also be stale. Rattle is a research preview and the port has no security audit.

No target in this repository adds an axiom or skips a proof. There is no unsafe code or foreign call in the library.
The executable checks concern the binaries built here. A consumer needs to build and verify its own target.
Only a successful `bazel build //...` gives the complete verdict. See the [quickstart](README.md#quickstart).
