// Copyright 2026 The crypto-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `crypto-bigint` 0.7.12 gives for each case of `tests/vector_test/src/cases.rs`, one
//! line for each case.

use crypto_bigint::modular::{FixedMontyForm, FixedMontyParams};
use crypto_bigint::{CheckedAdd, CheckedSub, Limb, NonZero, Odd, U256};
use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

impl cases::Shim for U256 {
    fn words(&self) -> [u64; 4] {
        self.to_words()
    }

    fn make(words: [u64; 4]) -> Self {
        U256::from_words(words)
    }

    fn carry_out(&self, rhs: &Self) -> (Self, u64) {
        let (sum, carry) = self.carrying_add(rhs, Limb::ZERO);
        (sum, carry.0)
    }

    fn borrow_out(&self, rhs: &Self) -> (Self, u64) {
        let (difference, borrow) = self.borrowing_sub(rhs, Limb::ZERO);
        (difference, borrow.0)
    }

    fn zero_test(&self) -> bool {
        self.is_zero().into()
    }

    fn checks(&self, rhs: &Self) -> [bool; 3] {
        [
            self.checked_add(rhs).is_some().into(),
            self.checked_sub(rhs).is_some().into(),
            self.checked_mul(rhs).is_some().into(),
        ]
    }

    fn bit_at(&self, index: u32) -> bool {
        bool::from(self.bit(index))
    }

    fn divided(&self, rhs: &Self) -> Option<(Self, Self)> {
        let divisor = Option::<NonZero<U256>>::from(NonZero::new(*rhs))?;
        Some(self.div_rem_vartime(&divisor))
    }

    fn modular(&self, rhs: &Self, p: &Self) -> Option<[Self; 6]> {
        let p = Option::<NonZero<U256>>::from(NonZero::new(*p))?;
        Some([
            self.add_mod(rhs, &p),
            self.sub_mod(rhs, &p),
            self.neg_mod(&p),
            self.mul_mod_vartime(rhs, &p),
            self.square_mod_vartime(&p),
            self.double_mod(&p),
        ])
    }

    fn monty(&self, rhs: &Self, p: &Self, exponent: &Self) -> Option<[Self; 7]> {
        let modulus = Option::<Odd<U256>>::from(Odd::new(*p))?;
        let params = FixedMontyParams::new_vartime(modulus);
        let x = FixedMontyForm::new(self, &params);
        let y = FixedMontyForm::new(rhs, &params);
        Some([
            x.retrieve(),
            x.add(&y).retrieve(),
            x.sub(&y).retrieve(),
            x.neg().retrieve(),
            x.mul(&y).retrieve(),
            x.square().retrieve(),
            x.pow(exponent).retrieve(),
        ])
    }

    fn low_first(&self) -> Vec<u8> {
        self.to_le_bytes().as_ref().to_vec()
    }

    fn high_first(&self) -> Vec<u8> {
        self.to_be_bytes().as_ref().to_vec()
    }

    fn of_le(bytes: &[u8; 32]) -> Self {
        U256::from_le_slice(bytes)
    }

    fn of_be(bytes: &[u8; 32]) -> Self {
        U256::from_be_slice(bytes)
    }
}

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{line}").unwrap();
        }
    }
    out.flush().unwrap();
}
