<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">crypto-bigint-rattle</h1>

<p align="center">
  <strong>Fixed-size unsigned integers and Montgomery arithmetic, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/crypto-bigint"><code>crypto-bigint</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20crypto--bigint%200.7.12-140%2C000%20cases-blue" alt="tested against crypto-bigint 0.7.12: 140,000 cases" /></a>
  <img src="https://img.shields.io/badge/constant%20time-in%20the%20source%2C%20not%20proved-yellow" alt="constant time: in the source, not proved" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/crypto-bigint"><img src="https://img.shields.io/badge/port%20of-crypto--bigint-dea584?logo=rust&amp;logoColor=white" alt="port of: crypto-bigint" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security.

> [!IMPORTANT]
> **Proved:** that each operation gives the number its contract says: the arithmetic, the division, the arithmetic
> modulo a number, Montgomery's form and the bytes. **Only tested:** that the results are also those of the Rust crate.
> **Timing:** addition, subtraction, multiplication, squaring, the comparisons, `is_zero`, `add_mod`, `sub_mod`,
> `neg_mod`, `double_mod`, all of `FixedMontyForm` (`new`, `retrieve`, `add`, `sub`, `neg`, `mul`, `square`, `pow`),
> `to_le_bytes` and `to_be_bytes` are written so that branches and addresses don't depend on values, in the source;
> that the compiled program keeps to it is neither proved nor measured. The `_vartime` functions, `bits`, the shifts
> and reading bytes do depend on values, so give them only public numbers.
> **Speed:** about that of the crate for most operations, but a Montgomery `pow` takes 2.3 times as long, and writing
> and reading bytes about 75 times.
> **Missing:** the constant-time `div_rem`, `rem`, `mul_mod`, `square_mod` and `FixedMontyParams::new`, inverses
> (`invert_odd_mod` among them), square roots, `BoxedUint`, `ConstMontyForm`, the signed `Int` and the traits of
> `subtle`. The [whole list](#what-is-missing) is below.

`crypto-bigint` is the big-number arithmetic under RustCrypto's `rsa`, `dsa` and elliptic curves. Its numbers have a
size fixed by the type, such as `U256` or `U2048`, and most of what these libraries do with them is arithmetic modulo a
large odd number, in Montgomery's form. Here it is proved that every operation gives the exact number that it should:
the sum and the carry, the whole product, the quotient and the remainder, and for Montgomery's form that `pow` and
`retrieve` give `base ^ exponent % modulus`.

```rust
use crypto_bigint::{FixedMontyForm, FixedMontyParams, NonZero, Odd, U256};

let a = U256::from_words([1, 2, 3, 4]);                // the lowest limb first
let (low, high) = a.widening_mul(&a);                  // the whole product
let (quotient, rest) = a.div_rem_vartime(&NonZero::new(U256::from_u64(7)).unwrap());

let params = FixedMontyParams::new_vartime(Odd::new(U256::from_u64(1_000_003)).unwrap());
let power = FixedMontyForm::new(&a, &params).pow(&U256::from_u64(65537)).retrieve();
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly the number that its contract says, for every input, and nothing reads or writes memory that it shouldn't | **Proved** |
| A Montgomery form stands for a number modulo its modulus, and `add`, `sub`, `neg`, `mul`, `square` and `pow` give the form of the sum, the difference, the negation, the product, the square and the power | **Proved** |
| It gives the same results as the Rust crate, in 140,000 cases | **Tested** |
| It takes about as long as the Rust crate for addition, multiplication, `mul_mod` and Montgomery's `mul`, 2.3 times as long for `pow`, and much longer for the bytes | **Measured**, on one busy machine |
| In the source, the operations named above don't branch, loop or read memory by the values | **Written so**, and checked by reading; not proved |
| The compiled program takes the same time for any values | **Neither proved nor measured** |

The Rust crate is widely used. On 23 December 2026, crates.io counted 412 million downloads of it and 240 crates that
depend on it, among them `rsa`, `elliptic-curve`, `primeorder` and `dsa`.

## Features

- **Proved from a definition with numbers.** A `Uint<LIMBS>` is the number that its limbs write in base 2<sup>64</sup>.
  The contracts say nothing of limbs or bits.
- **`U64` to `U8192`**, and `Uint<LIMBS>` for any number of limbs.
- **Wrapping, carrying, checked and widening** addition, subtraction and multiplication, division with remainder,
  shifts and bits.
- **Arithmetic modulo a number**: `add_mod`, `sub_mod`, `neg_mod`, `double_mod`, and `mul_mod_vartime` and
  `square_mod_vartime`, which divide.
- **Montgomery's form** for an odd modulus, with `FixedMontyParams` and `FixedMontyForm`: `new`, `retrieve`, `add`,
  `sub`, `neg`, `mul`, `square` and `pow`, whose loops don't depend on the values. `pow` goes over every bit of the
  exponent's type, four at a time, and reads all 16 entries of its table each time.
- **Bytes**, the lowest or the highest first.
- **The interface of the Rust crate**, with the same names. Where the types differ, [below](#what-is-different) says how.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/crypto-bigint-rattle.git
cd crypto-bigint-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/crypto-bigint.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/crypto-bigint.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about ten minutes more, most of them those of `digits`.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "crypto_bigint_rattle")
local_path_override(module_name = "crypto_bigint_rattle", path = "../crypto-bigint-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@crypto_bigint_rattle//crypto_bigint",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on these
definitions, from [`crypto_bigint/specs/Lib.antt`](crypto_bigint/specs/Lib.antt) and
[`digits/specs/Lib.antt`](digits/specs/Lib.antt). `×` means "and":

```
value limbs = limbs[0] + limbs[1] * 2^64 + limbs[2] * 2^128 + ...     -- what a Uint stands for
size LIMBS = 2 ^ (64 * LIMBS)                                         -- every Uint<LIMBS> is below it

-- A form, the pair of what it keeps and its modulus m, stands for every x with the same rest modulo m:
Represents LIMBS form x = form.0 ≡ x * size LIMBS % form.1

-- What the parameters of an odd modulus keep:
AreParams LIMBS m one r2 inverse =
    (m % 2 ≡ 1) × (m < size LIMBS) × (one ≡ size LIMBS % m) × (r2 ≡ size LIMBS * size LIMBS % m)
    × ((m * inverse + 1) % 2 ^ 64 ≡ 0)
```

And these are some of the contracts, from [`crypto_bigint/src`](crypto_bigint/src):

```rust
pub fn carrying_add(&self, rhs: &Self, carry: u64) -> (Self, u64)
    ensures { result.0 ≡ (self.now + rhs.now + carry) % specs.size LIMBS }
    ensures carry { result.1 ≡ (self.now + rhs.now + carry) / specs.size LIMBS }

pub fn div_rem_vartime(&self, rhs: &NonZero<LIMBS>) -> (Self, Self)
    ensures quotient { result.0 ≡ self.now / rhs.now }
    ensures remainder { result.1 ≡ self.now % rhs.now }

pub fn mul(&self, rhs: &Self) -> Self                                 // of FixedMontyForm
    requires { rhs.now.1 ≡ self.now.1 }
    ensures { result.1 ≡ self.now.1 }
    ensures {
        (x y : ℕ) → specs.Represents LIMBS self.now x → specs.Represents LIMBS rhs.now y
          → specs.Represents LIMBS result (x * y)
    }

pub fn retrieve(&self) -> Uint<LIMBS>
    ensures { (x : ℕ) → specs.Represents LIMBS self.now x → result ≡ x % self.now.1 }
```

```mermaid
flowchart LR
    src["<b>crypto_bigint/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>crypto_bigint/specs</b><br/>what a number is"] --> rattle
    digits["<b>digits</b><br/>limbs, proved"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>crypto_bigint/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `zero`, `one`, `max`, `from_u64`, `from_words`, `to_words`, `as_words`, `is_zero`, `is_odd` | The number, its limbs, and the test |
| `carrying_add`, `wrapping_add`, `checked_add` | The sum modulo `size`, and what goes over. `checked_add` is `Some` exactly if the sum fits |
| `borrowing_sub`, `wrapping_sub`, `checked_sub` | The difference modulo `size`, and a borrow of `2^64 - 1` exactly if it went below 0. Only the top bit of the borrow that goes in counts, as in the crate |
| `widening_mul`, `wrapping_mul`, `checked_mul`, `widening_square`, `wrapping_square` | The lower and the upper half of the product |
| `div_rem_vartime`, `rem_vartime` | The quotient and the remainder, for a divisor that isn't 0 |
| `add_mod`, `sub_mod`, `neg_mod`, `double_mod`, `mul_mod_vartime`, `square_mod_vartime` | The rest modulo `p`. The first four ask for what the crate's documentation asks |
| `bits`, `bit_width`, `bit`, `shl`, `shr` | How many bits the number takes, one bit, and the number times or divided by a power of two |
| `from_le_slice`, `from_be_slice`, `to_le_bytes`, `to_be_bytes` | The number that `8 * LIMBS` bytes write, the lowest or the highest first, and back |
| `NonZero::new`, `Odd::new` | `Some` exactly if the number isn't 0, or is odd |
| `FixedMontyParams::new_vartime` | Parameters that hold what `AreParams` says |
| `FixedMontyForm::new`, `retrieve`, `zero`, `one` | The form that stands for the number, and the number below the modulus that a form stands for |
| `add`, `sub`, `neg`, `mul`, `square`, `pow` | The form of the sum, the difference, the negation, the product, the square or the power of what the forms stand for |
| `Eq`, `Ord` | The order of the numbers |

Nothing panics. Where the crate panics, as for a shift that is too large or for bytes of the wrong length, the
function asks for what it needs, and a program that can't show it doesn't build. Every call ends. A type of 2<sup>26</sup>
limbs or more, which the crate can't have, makes `bits` stop the program as if memory had run out.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`crypto_bigint/src`](crypto_bigint/src), and the definitions above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, and here it depends on the values. A program can still end because
it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `crypto_bigint` | 495 | 143 | 884 |
| `digits`, from [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle) | 1,209 | 580 | 5,725 |

The work on limbs, such as Knuth's division and Montgomery's reduction, is in `digits`, which came with its proofs from
the port of `num-bigint`. Here it learned a modulus with zeros in its top limbs, since a `U256` with a small value has
them. The longest new proofs are those of Montgomery's form: that cancelling `R` is the same as dividing by it modulo an
odd number, and that the loop of `pow` keeps the power of the bits that it has read. Then `digits` got its module
`constant`, about 300 lines of code and contracts and 600 of proofs: subtraction and masked addition over whole slices, choosing by
masks, reading a table row by row, and the windowed `pow`.

## Design

**A `Uint<LIMBS>` is an array of limbs**, and each operation hands them to `digits` as a slice. `digits` works on
numbers of any length, with the lowest limb first, so `U64` and `U8192` share one proof.

**Montgomery's form** keeps `x * R % m`, with `R = 2^(64 * LIMBS)`. A product of two forms is then `x * y * R * R`, and
one reduction divides by `R` modulo `m` without a division:

```mermaid
flowchart LR
    x["x"] --> new["<b>new</b><br/>x * R² , reduced"]
    new --> form["x * R % m"]
    form --> ops["<b>add, sub, neg</b><br/>as rests modulo m"]
    form --> mul["<b>mul, square</b><br/>product, reduced"]
    mul --> form
    ops --> form
    form --> pow["<b>pow</b><br/>4 squares, then a product<br/>with a row of 16"]
    pow --> form
    form --> retrieve["<b>retrieve</b><br/>reduced once more"]
    retrieve --> out["x % m"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class new,ops,mul,pow,retrieve step
    class out done
```

`FixedMontyParams::new_vartime` finds `R % m` and `R² % m` by division, and the inverse of the lowest limb one bit at a
time. The modulus is public in RSA and on elliptic curves, so this may depend on it.

**For secrets**, `digits` has a module `constant` whose loops run over whole slices and whose choices are masks:
`select` takes `x ^ (mask & (x ^ y))` word by word, the last subtraction of a reduction is always made and then undone
by adding the modulus under a mask, and a table is read row by row, each row chosen by a mask that is all ones for the
row asked for and 0 for the others. `pow` first writes `x^0` to `x^15` into a table on the stack. Then for each group of
4 bits of the exponent, from the top, it squares 4 times and multiplies by the row of that group. Its loop keeps that
the power stands for `x ^ (e / 16^i)`, where `i` groups are still to be read. Products and reductions use buffers of
`2 * LIMBS` words on the stack, and no `Vec`.

## API

| Part | Available |
|:--|:--|
| `Uint<LIMBS>`, `U64` to `U8192` | `zero`, `one`, `max`, `from_u64`, `from_words`, `to_words`, `as_words`, `is_zero`, `is_odd`, `carrying_add`, `wrapping_add`, `checked_add`, `borrowing_sub`, `wrapping_sub`, `checked_sub`, `widening_mul`, `wrapping_mul`, `checked_mul`, `widening_square`, `wrapping_square`, `div_rem_vartime`, `rem_vartime`, `add_mod`, `sub_mod`, `neg_mod`, `double_mod`, `mul_mod_vartime`, `square_mod_vartime`, `bits`, `bit_width`, `bit`, `shl`, `shr`, `from_le_slice`, `from_be_slice`, `to_le_bytes`, `to_be_bytes` |
| Its traits | `Clone`, `Copy`, `Eq`, `Ord` |
| `NonZero<LIMBS>`, `Odd<LIMBS>` | `new`, `get`, `as_ref`, and `Odd::to_nz` |
| `FixedMontyParams<LIMBS>` | `new_vartime`, `modulus` |
| `FixedMontyForm<LIMBS>` | `new`, `retrieve`, `zero`, `one`, `params`, `as_montgomery`, `add`, `sub`, `neg`, `mul`, `square`, `pow` |

### What is missing

- The constant-time `div_rem`, `rem`, `mul_mod`, `square_mod` and `FixedMontyParams::new`. Here they are only
  `_vartime`, by Knuth's division.
- Inverses (`invert`, `invert_odd_mod`, safegcd and binary GCD), `gcd`, square roots and `div_by_2`.
- Reading bytes in constant time: `from_le_slice` and `from_be_slice` drop the zero limbs at the top. Bytes without a
  `Vec`.
- `BoxedUint`, `BoxedMontyForm`, `ConstMontyForm`, the signed `Int`, `Limb` and `Wrapping`.
- The traits of `subtle`, such as `ConstantTimeEq` and `CtOption`, and the operators `+`, `*` and the like.
- The constants `ZERO`, `ONE` and `MAX`, which are functions here, and `concat`, `split` and `resize`.
- Text and hex, random numbers, and the features `serde`, `rlp`, `zeroize` and `der`.
- A `no_std` build.

### What is different

- **Only the functions named above are written for constant time**, and that the compiled program keeps to it is
  not proved.
- `checked_add`, `checked_sub`, `checked_mul`, `NonZero::new` and `Odd::new` give an `Option`, where the crate gives a
  `CtOption`. `bit`, `is_zero` and `is_odd` give a `bool`, where it gives a `Choice`.
- `carrying_add` and `borrowing_sub` take and give a `u64`, where the crate has a `Limb`.
- `NonZero` and `Odd` take the number of limbs, `NonZero<LIMBS>`, where the crate has `NonZero<Uint<LIMBS>>`.
  `div_rem_vartime` takes a divisor of the same size.
- `widening_mul` and `wrapping_mul` take a number of the same size. The crate allows another one.
- `to_le_bytes` and `to_be_bytes` give a `Vec<u8>`, where the crate gives an `EncodedUint`.
- `FixedMontyForm` and `FixedMontyParams` are at the top of the crate, where the crate has them in `modular`.
- What the crate leaves to its documentation, or panics on, is a `requires` here: numbers below `p` for `add_mod`,
  `sub_mod`, `neg_mod` and `double_mod`, a shift below the bits of the type, `8 * LIMBS` bytes for `from_le_slice`, and
  the same modulus for two forms.

## Use it with an AI model

[`skills/crypto-bigint-rattle`](skills/crypto-bigint-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/crypto-bigint-rattle
/plugin install crypto-bigint-rattle@crypto-bigint-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/crypto-bigint-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a Fermat test for a U256, and prove that it returns true exactly if `a ^ (n - 1) % n` is 1.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`crypto_bigint/src`](crypto_bigint/src) | The code, with its contracts |
| [`crypto_bigint/specs`](crypto_bigint/specs) | The definitions, and lemmas for callers |
| [`crypto_bigint/proofs`](crypto_bigint/proofs) | The proofs |
| [`digits`](digits) | Numbers as slices of limbs, with their proofs, from num-bigint-rattle |
| [`example`](example) | `power_mod` with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. It goes over
140,000 cases of `U256` and writes a line about each, and the proved program compares its lines with those of the Rust
crate 0.7.12. The numbers are often near an edge: 0, 1, all ones, one limb, only the top limb, or limbs just below
2<sup>64</sup>. There are 20,000 cases of each of:

- the sum, the difference, their carry and borrow, whether `checked_add` and `checked_sub` give a number, the
  comparisons and `is_zero`
- the whole product and square, the wrapping ones, and whether `checked_mul` gives a number
- `bits`, `bit` up to index 299, `shl` and `shr`
- `div_rem_vartime`, also by 0, where both sides give nothing
- the six functions modulo `p`, for numbers below `p`
- Montgomery's form for a random odd modulus: `retrieve` of `new`, and of `add`, `sub`, `neg`, `mul`, `square` and
  `pow` with an exponent of up to 256 bits
- bytes of the number, the lowest and the highest first, and the numbers that random bytes write

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Planted bugs</b></summary>

A contract that is too weak can still be proved. So bugs were planted in the proved code, one at a time, and the build
had to refuse each. The 18 in the first table count: each was refused, with every answer written by hand left in place,
by a goal of a contract left open or by a proof that fails over a value. After each, the originals were restored and
built again with exit status 0.

| Planted bug | Refused at |
|---|---|
| `carrying_add` drops the carry of its second add | the carry of `carrying_add` |
| `borrowing_sub` reads bit 62 of the borrow | the difference and borrow of `borrowing_sub` |
| `widening_mul` gives the low half twice | the proof of the product |
| `is_zero` gives the borrow itself | the proof of `is_zero` |
| `cmp` gives `Greater` when less | the proof of `cmp` |
| `shl` keeps the upper half | the proof of `shl` |
| `div_rem_vartime` swaps quotient and remainder | the quotient and remainder of `div_rem_vartime` |
| `add_mod` subtracts p when there is no carry | `settle-requires-clause-small` in `add_mod` |
| `sub_mod` adds p back when nothing was borrowed | `returns` of `sub_mod` |
| the mask of the last subtraction ignores the carry out | the proof of the mask, over `over - under` |
| the whole subtraction drops the borrow between words | the invariant of its loop, over the borrow |
| the masked addition adds the word where the mask is clear | the invariant of its loop, over `bit_or` |
| `select` forgets the old word | the invariant of its loop, over the word |
| the mask of the table picks the row next to the one asked for | the invariant of the lookup, over `j ^ index` |
| the table of `pow` starts at the base, not at 1 | the start of the loop that fills the table |
| `pow` reads windows of 3 bits | `group_at` takes 1 or 4 bits, and the invariant over the windows |
| Montgomery multiplication keeps the lower half | the invariant of its result |
| writing bytes leaves out the top limb | `returns` of the bytes |

Five more were refused only because an answer written by hand no longer fitted the changed code ("has no field"). With
those answers taken out, the build showed the goal open, but a goal whose answer is taken out stays open for right
code too, so these five don't count: `FixedMontyParams::new_vartime` keeps R in place of R²,
`FixedMontyForm::neg` forgets to negate, `from_be_slice` does not turn the bytes round, the masked addition takes
the mask in place of the word, and the bytes of each limb are written the highest first.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `crypto-bigint` 0.7.12, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. All numbers are of `U256`.

| Operation | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `wrapping_add` | 3.39 ns | 5.69 ns | 4.04 ns |
| `wrapping_mul` | 15.3 ns | 13.1 ns | 12.8 ns |
| `widening_mul` | 17.8 ns | 26.1 ns | 17.0 ns |
| `div_rem` by 128 bits | 376 ns | 324 ns | 336 ns |
| `mul_mod` | 467 ns | 503 ns | 574 ns |
| Montgomery `mul`, `x * x` | 76.3 ns | 84.8 ns | 88.0 ns |
| Montgomery `pow`, 256-bit exponent | 50.7 µs | 22.3 µs | 22.1 µs |
| `to_be_bytes` and `from_be_slice` | 142 ns | 1.88 ns | 2.08 ns |

Measured on an Intel Xeon at 2.2 GHz with 32 cores, while other programs kept it busy (a load of 20 to 45), so the
numbers vary by up to two times from run to run. Each is the least of 5 runs. Here `div_rem` and `mul_mod` are
`div_rem_vartime` and `mul_mod_vartime`, by Knuth's method; the crate's are its constant-time `div_rem` and `mul_mod`.

The products and the Montgomery forms use buffers on the stack. `pow` is slower than the crate's: it squares and
multiplies for every window of the exponent's 256 bits, with a table read whole each time, as the crate does too, but
its multiplication is a plain schoolbook loop. The bytes still go through a `Vec` each way.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it for RSA or elliptic curves?

For public values, such as checking a signature, the results are proved right. For a secret, such as a private key
or a nonce, use only the operations that the box at the top names, and `FixedMontyForm::pow` for a secret exponent.
Their source doesn't branch or index by a value, but nobody has proved or measured that the compiled program's time
doesn't depend on one. Keep secrets out of the `_vartime` functions, `bits`, the shifts and reading bytes, which do.
And this code has had no audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `crypto-bigint` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //crypto_bigint:crypto_bigint.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/crypto-bigint-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

crypto-bigint-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`crypto-bigint`](https://github.com/RustCrypto/crypto-bigint), which is under the MIT or
Apache-2.0 license, as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what
comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
