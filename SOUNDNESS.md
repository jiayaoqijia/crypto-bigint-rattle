# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each operation on a `Uint<LIMBS>` gives exactly the number of its contract**, for every input: the sum, the
difference and the product modulo 2<sup>64 * LIMBS</sup>, the carry and the borrow, the whole product, whether a
checked operation fits, the quotient and the remainder, the bits and the shifts. A `Uint` is the number that its limbs
write, by `value` in [`digits/specs/Lib.antt`](digits/specs/Lib.antt). The contracts are in
[`crypto_bigint/src/uint.rt`](crypto_bigint/src/uint.rt) and [`modular.rt`](crypto_bigint/src/modular.rt).

**Arithmetic modulo `p` gives the rest**: `add_mod`, `sub_mod`, `neg_mod`, `double_mod`, `mul_mod_vartime` and
`square_mod_vartime`.

**Montgomery's form is right.** `FixedMontyParams::new_vartime` makes parameters that hold `AreParams` in
[`crypto_bigint/specs/Lib.antt`](crypto_bigint/specs/Lib.antt). A form stands for every number `x` with
`form.0 ≡ x * R % m`, by `Represents`. `new` gives the form of its number, `add`, `sub`, `neg`, `mul`, `square` and `pow`
give the form of the result of what their forms stand for, and `retrieve` gives `x % m`. So
`FixedMontyForm::new(x, params).pow(e).retrieve()` is `x ^ e % m`, as [`example`](example) proves.

**Bytes are read and written as the definition says**: `lowest_first 256` and `highest_first 256` in `digits/specs`.

**Nothing panics, and everything ends.** Where the crate panics, the function has a `requires`, which each caller has to
prove.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| **Does a call take the same time for every value?** | **Not proved, and not measured.** Addition, subtraction, multiplication, squaring, the comparisons, `is_zero`, `add_mod`, `sub_mod`, `neg_mod`, `double_mod` and all of `FixedMontyForm` are written so that branches, loop counts and addresses depend only on `LIMBS`: their loops run over whole slices, the last subtraction of a reduction is always made and undone by a mask, and `pow` reads every bit of the exponent's type and its whole table of 16 rows each time, choosing a row by masks. That holds in the source only; whether the compiler keeps it, and whether the processor takes as long for every word, is neither proved nor measured. `to_le_bytes` and `to_be_bytes` write every limb. The `_vartime` functions, `bits`, the shifts and reading bytes do depend on the values |
| Does it behave as the Rust crate does? | 140,000 cases give the same results. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** `value`, `size`, `Represents` and `AreParams`, about 40 lines, and those of bytes in `digits`.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions** of what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
