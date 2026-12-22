---
name: crypto-bigint-rattle
description: "Use crypto-bigint-rattle, proved fixed-size unsigned integers for Rattle. Use when Rattle code (.rt files) needs numbers of 64 to 8192 bits (U256, U2048 and the like): sums and products that wrap or are checked, carries, division, arithmetic modulo a number, Montgomery's form and powers modulo an odd number, or bytes in and out; when porting Rust code that uses the `crypto-bigint` crate; or when a proof has to say what such a number is."
license: GPL-3.0-only
---

# crypto-bigint-rattle

`Uint<LIMBS>` and its aliases `U64` to `U8192`, `NonZero`, `Odd`, and `FixedMontyParams` with `FixedMontyForm`. The
contracts are proved, so your own proofs can build on them.

**Timing is not proved.** Addition, subtraction, multiplication, the comparisons, `is_zero`, `add_mod`, `sub_mod`,
`neg_mod`, `double_mod` and all of `FixedMontyForm` are written so that branches and addresses don't depend on values,
in the source only; that the compiled program keeps to it is neither proved nor measured. The `_vartime` functions,
`bits`, the shifts and reading bytes do depend on values: give them public numbers only.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `crypto-bigint-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/crypto-bigint-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "crypto_bigint_rattle")
   local_path_override(module_name = "crypto_bigint_rattle", path = "../crypto-bigint-rattle")
   ```

3. Add `"@crypto_bigint_rattle//crypto_bigint"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use crypto_bigint::{FixedMontyForm, FixedMontyParams, NonZero, Odd, U256};

let a = U256::from_words([1, 2, 3, 4]);                 // the lowest limb first
let b = U256::from_u64(7);
let sum = a.wrapping_add(&b);                           // modulo 2^256
let (low, high) = a.widening_mul(&b);                   // the whole product
let maybe = a.checked_sub(&b);                          // an Option, not a CtOption
let (q, r) = a.div_rem_vartime(&NonZero::new(b).unwrap());

let p = Odd::new(U256::from_u64(1_000_003)).unwrap();
let params = FixedMontyParams::new_vartime(p);
let x = FixedMontyForm::new(&a, &params);
let y = x.pow(&b).retrieve();                           // a ^ 7 % p
```

- **`NonZero<LIMBS>` and `Odd<LIMBS>`** take the number of limbs, where the crate has `NonZero<Uint<LIMBS>>`. Their
  `new` gives an `Option`.
- **`checked_*` give an `Option`, `bit`, `is_zero` and `is_odd` a `bool`**, and `carrying_add` and `borrowing_sub`
  take and give a `u64`, not a `Limb`.
- **`add_mod`, `sub_mod`, `neg_mod` and `double_mod` ask** for numbers below `p`, as the crate's documentation says.
  A program that can't show it doesn't build.
- **`shl` and `shr` ask** for a shift below the bits of the type. The crate panics there.
- **`from_le_slice` and `from_be_slice` ask** for exactly `8 * LIMBS` bytes. `to_le_bytes` gives a `Vec<u8>`.
- **`add`, `sub` and `mul` of two forms ask** that both have the same modulus.
- `FixedMontyForm` and `FixedMontyParams` are at the top of the crate, not in `modular`.

## Prove with it

A clause sees a `Uint<LIMBS>` as the natural number `x.now` that its limbs write, and `specs.size LIMBS` is
2^(64 * LIMBS). A `NonZero` or an `Odd` is its number too. A `FixedMontyForm` is the pair of what it keeps and its
modulus, so `f.now.1` is the modulus.

| Function | Promise |
|:--|:--|
| `wrapping_add`, `wrapping_sub`, `wrapping_mul` | `(a + b) % size`, `(a + size - b) % size`, `a * b % size` |
| `carrying_add`, `borrowing_sub` | The sum or difference and what goes over: `(a + b + c) / size`, or `2^64 - 1` if `a < b + borrow / 2^63` |
| `checked_add`, `checked_sub`, `checked_mul` | `Some` of the exact result exactly if it fits |
| `widening_mul`, `widening_square` | `(a * b % size, a * b / size)` |
| `div_rem`, `rem` | `(a / b, a % b)` |
| `add_mod`, `sub_mod`, `neg_mod`, `double_mod`, `mul_mod`, `square_mod` | `(a + b) % p`, `(a + p - b) % p`, `(p - a) % p`, `(a + a) % p`, `a * b % p`, `a * a % p` |
| `bits`, `bit_width`, `bit`, `shl`, `shr` | `specs.IsWidth`, `specs.test_bit`, `a * 2^s % size`, `a / 2^s` |
| `from_le_slice`, `to_le_bytes` and the `be` ones | `specs.lowest_first 256 bytes` and `specs.highest_first 256 bytes` |
| `FixedMontyForm::new(x, params)` | `specs.Represents LIMBS result x`, and `result.1 ≡ params.now` |
| `add`, `sub`, `neg`, `mul`, `square`, `pow` | For every `x` and `y` that the forms represent, the result represents `x + y`, `x + m - y % m`, `m - x % m`, `x * y`, `x * x` or `x ^ e` |
| `retrieve` | `x % m`, for every `x` that the form represents |

`Represents LIMBS form x` is `form.0 ≡ x * size LIMBS % form.1`. To get from `pow` and `retrieve` to
`result ≡ base ^ e % m`, copy the proof in [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt).

Rattle's own [skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) say
how to write the proofs.
