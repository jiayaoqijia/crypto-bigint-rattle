# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `crypto-bigint`

Copyright (c) 2021-2026 The RustCrypto Project Developers, as its license file says, under the
[MIT](licenses/crypto-bigint/LICENSE-MIT) or [Apache-2.0](licenses/crypto-bigint/LICENSE-APACHE) license, as you
choose. Its source is at [RustCrypto/crypto-bigint](https://github.com/RustCrypto/crypto-bigint).

| Files | Follow |
|:--|:--|
| `crypto_bigint/src` | The interface of version 0.7.12: the names, the signatures and what each function does |

The code inside is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is
in this repository.

## `digits`, from num-bigint-rattle

The package `digits`, with its code, contracts and proofs, is a copy of the one in
[num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle), by the same authors as this repository and under
the same license. That one follows the interface of the Rust crate `num-bigint`, Copyright (c) 2014 The Rust Project
Developers, under the [MIT](licenses/num-bigint/LICENSE-MIT) or [Apache-2.0](licenses/num-bigint/LICENSE-APACHE)
license.

It was changed here in these places:

- `IsModulus` in `digits/specs/Lib.antt` no longer asks that the top limb of a modulus isn't 0, and the proofs in
  `digits/proofs/Montgomery.antt` were changed to fit. A `U256` with a small value has zeros at the top.
- `table` in `digits/src/montgomery.rt` asks for such a modulus instead, as it did before through `IsModulus`.
- `multiply`, `inverse_of`, `reduce`, `product_mod`, `settle` and `raised` are public.

## Algorithms

- Long division is algorithm D in D. E. Knuth, *The Art of Computer Programming*, volume 2, section 4.3.1.
- Multiplication modulo an odd number is by P. L. Montgomery, "Modular multiplication without trial division".

## The random numbers of the tests

`tests/vector_test/src/cases.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
