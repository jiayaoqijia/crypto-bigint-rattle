// Copyright 2026 The crypto-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. Where the two have different types, such as
// `CtOption` in the crate and `Option` here, each side's `Shim` makes them the same.

use crypto_bigint::U256;

pub const GROUPS: usize = 7;

pub const NAMES: [&str; 7] = [
    "add and subtract",
    "multiply",
    "bits and shifts",
    "division",
    "arithmetic modulo p",
    "Montgomery form",
    "bytes",
];

const CASES: usize = 20000;

/// What the library and the crate do in their own ways.
pub trait Shim: Sized {
    fn words(&self) -> [u64; 4];
    fn make(words: [u64; 4]) -> Self;
    fn carry_out(&self, rhs: &Self) -> (Self, u64);
    fn borrow_out(&self, rhs: &Self) -> (Self, u64);
    fn checks(&self, rhs: &Self) -> [bool; 3];
    fn zero_test(&self) -> bool;
    fn bit_at(&self, index: u32) -> bool;
    fn divided(&self, rhs: &Self) -> Option<(Self, Self)>;
    fn modular(&self, rhs: &Self, p: &Self) -> Option<[Self; 6]>;
    fn monty(&self, rhs: &Self, p: &Self, exponent: &Self) -> Option<[Self; 7]>;
    fn low_first(&self) -> Vec<u8>;
    fn high_first(&self) -> Vec<u8>;
    fn of_le(bytes: &[u8; 32]) -> Self;
    fn of_be(bytes: &[u8; 32]) -> Self;
}

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

// A number, often one that is near an edge: 0, 1, all ones, one limb, the top limb.
fn number(random: &mut Random) -> U256 {
    let kind = random.next() % 10;
    let mut words = [0u64; 4];
    if kind == 0 {
        return U256::make(words);
    }
    if kind == 1 {
        words[0] = 1;
        return U256::make(words);
    }
    if kind == 2 {
        return U256::make([u64::MAX; 4]);
    }
    if kind == 3 {
        words[0] = random.next();
        return U256::make(words);
    }
    if kind == 4 {
        words[3] = random.next();
        return U256::make(words);
    }
    if kind == 5 {
        let mut i = 0;
        while i < 4 {
            words[i] = u64::MAX - random.next() % 4;
            i += 1;
        }
        return U256::make(words);
    }
    let used = 1 + random.next() % 4;
    let mut i = 0;
    while i < 4 {
        if (i as u64) < used {
            words[i] = random.next();
        }
        i += 1;
    }
    U256::make(words)
}

fn text(x: &U256) -> String {
    let w = x.words();
    format!("{:x}.{:x}.{:x}.{:x}", w[3], w[2], w[1], w[0])
}

fn bytes_text(bytes: &[u8]) -> String {
    let mut out = String::new();
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

pub fn group(number_of: usize) -> Vec<String> {
    let mut random = Random { state: number_of as u64 };
    let mut out = Vec::new();
    let mut case = 0;
    while case < CASES {
        let a = number(&mut random);
        let b = number(&mut random);
        if number_of == 0 {
            let (sum, carry) = a.carry_out(&b);
            let (difference, borrow) = a.borrow_out(&b);
            let checks = a.checks(&b);
            out.push(format!(
                "{} {}: {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                text(&a),
                text(&b),
                text(&sum),
                carry,
                text(&difference),
                borrow,
                text(&a.wrapping_add(&b)),
                text(&a.wrapping_sub(&b)),
                checks[0],
                checks[1],
                a < b,
                a == b,
                b < a,
                a == a,
                a.zero_test(),
                difference.zero_test()
            ));
        } else if number_of == 1 {
            let (low, high) = a.widening_mul(&b);
            let (square_low, square_high) = a.widening_square();
            let checks = a.checks(&b);
            out.push(format!(
                "{} {}: {} {} {} {} {} {} {}",
                text(&a),
                text(&b),
                text(&low),
                text(&high),
                text(&a.wrapping_mul(&b)),
                text(&square_low),
                text(&square_high),
                text(&a.wrapping_square()),
                checks[2]
            ));
        } else if number_of == 2 {
            let shift = (random.next() % 256) as u32;
            let index = (random.next() % 300) as u32;
            out.push(format!(
                "{} {} {}: {} {} {} {}",
                text(&a),
                shift,
                index,
                a.bit_width(),
                a.bit_at(index),
                text(&a.shl(shift)),
                text(&a.shr(shift))
            ));
        } else if number_of == 3 {
            match a.divided(&b) {
                Some((quotient, rest)) => {
                    out.push(format!("{} {}: {} {}", text(&a), text(&b), text(&quotient), text(&rest)))
                }
                None => out.push(format!("{} {}: by zero", text(&a), text(&b))),
            }
        } else if number_of == 4 {
            let p = number(&mut random);
            match (a.divided(&p), b.divided(&p)) {
                (Some((_, x)), Some((_, y))) => match x.modular(&y, &p) {
                    Some(r) => out.push(format!(
                        "{} {} {}: {} {} {} {} {} {}",
                        text(&x),
                        text(&y),
                        text(&p),
                        text(&r[0]),
                        text(&r[1]),
                        text(&r[2]),
                        text(&r[3]),
                        text(&r[4]),
                        text(&r[5])
                    )),
                    None => out.push(format!("{}: none", text(&p))),
                },
                _ => out.push(format!("{}: zero", text(&p))),
            }
        } else if number_of == 5 {
            let mut words = number(&mut random).words();
            words[0] |= 1;
            let p = U256::make(words);
            let exponent = number(&mut random);
            match a.monty(&b, &p, &exponent) {
                Some(r) => out.push(format!(
                    "{} {} {} {}: {} {} {} {} {} {} {}",
                    text(&a),
                    text(&b),
                    text(&p),
                    text(&exponent),
                    text(&r[0]),
                    text(&r[1]),
                    text(&r[2]),
                    text(&r[3]),
                    text(&r[4]),
                    text(&r[5]),
                    text(&r[6])
                )),
                None => out.push(format!("{}: even", text(&p))),
            }
        } else {
            let mut bytes = [0u8; 32];
            let mut i = 0;
            while i < 32 {
                bytes[i] = (random.next() % 256) as u8;
                i += 1;
            }
            out.push(format!(
                "{}: {} {} {} {}",
                text(&a),
                bytes_text(&a.low_first()),
                bytes_text(&a.high_first()),
                text(&U256::of_le(&bytes)),
                text(&U256::of_be(&bytes))
            ));
        }
        case += 1;
    }
    out
}
