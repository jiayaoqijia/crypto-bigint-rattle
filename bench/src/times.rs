// Copyright 2026 The crypto-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the main functions. This file also compiles against the Rust crate `crypto-bigint`, with which it compares:
// see README.md. Each side's `Shim` hides where the two have different types.

use crypto_bigint::U256;
use std::hint::black_box;
use std::time::Instant;

pub trait Shim: Sized {
    type Divisor;
    type Form;
    fn make(words: [u64; 4]) -> Self;
    fn divisor(&self) -> Self::Divisor;
    fn divided(&self, divisor: &Self::Divisor) -> (Self, Self);
    fn times_mod(&self, rhs: &Self, divisor: &Self::Divisor) -> Self;
    fn forms(values: &[Self], modulus: &Self) -> Vec<Self::Form>;
    // `x * x`, by `mul`: both sides ask that the two have the same modulus, and here they do.
    fn form_times(x: &Self::Form) -> Self::Form;
    fn form_power(x: &Self::Form, exponent: &Self) -> Self::Form;
    fn round_trip(x: &Self) -> Self;
}

// `best` is the time of all rounds together, each with `each` items.
fn report(name: &str, best: u64, rounds: usize, each: usize) {
    let hundredths = best * 100 / (rounds * each) as u64;
    println!("{:<34} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 15;
const COUNT: usize = 1000;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state ^ (*state >> 29)
}

pub fn all() {
    let mut state = 20261223;
    let mut a: Vec<U256> = Vec::new();
    let mut b: Vec<U256> = Vec::new();
    let mut d = Vec::new();
    for _ in 0..COUNT {
        a.push(U256::make([next(&mut state), next(&mut state), next(&mut state), next(&mut state)]));
        b.push(U256::make([next(&mut state), next(&mut state), next(&mut state), next(&mut state)]));
        d.push(U256::make([next(&mut state), next(&mut state) | 1, 0, 0]).divisor());
    }
    // An odd modulus of 256 bits.
    let modulus = U256::make([next(&mut state) | 1, next(&mut state), next(&mut state), next(&mut state) | (1 << 63)]);
    let x = U256::forms(&a, &modulus);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..2000 {
            let mut i = 0;
            while i < COUNT {
                black_box(black_box(&a[i]).wrapping_add(black_box(&b[i])));
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("wrapping_add", best, 2000, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..500 {
            let mut i = 0;
            while i < COUNT {
                black_box(black_box(&a[i]).wrapping_mul(black_box(&b[i])));
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("wrapping_mul", best, 500, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..500 {
            let mut i = 0;
            while i < COUNT {
                black_box(black_box(&a[i]).widening_mul(black_box(&b[i])).1);
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("widening_mul", best, 500, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..100 {
            let mut i = 0;
            while i < COUNT {
                black_box(black_box(&a[i]).divided(black_box(&d[i])).0);
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("div_rem by 128 bits", best, 100, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..100 {
            let mut i = 0;
            while i < COUNT {
                black_box(black_box(&a[i]).times_mod(black_box(&b[i]), black_box(&d[i])));
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("mul_mod", best, 100, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..500 {
            let mut i = 0;
            while i < COUNT {
                black_box(U256::form_times(black_box(&x[i])));
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Montgomery mul, x * x", best, 500, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..2 {
            let mut i = 0;
            while i < COUNT {
                black_box(U256::form_power(black_box(&x[i]), black_box(&b[i])));
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Montgomery pow, 256-bit exponent", best, 2, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..500 {
            let mut i = 0;
            while i < COUNT {
                black_box(U256::round_trip(black_box(&a[i])));
                i += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("to_be_bytes and from_be_slice", best, 500, COUNT);
}
