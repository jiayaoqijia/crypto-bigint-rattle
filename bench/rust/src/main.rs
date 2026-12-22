// Copyright 2026 The crypto-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use crypto_bigint::modular::{FixedMontyForm, FixedMontyParams};
use crypto_bigint::{NonZero, Odd, U256};

#[path = "../../src/times.rs"]
mod times;

impl times::Shim for U256 {
    type Divisor = NonZero<U256>;
    type Form = FixedMontyForm<4>;

    fn make(words: [u64; 4]) -> Self {
        U256::from_words(words)
    }

    fn divisor(&self) -> NonZero<U256> {
        NonZero::new(*self).unwrap()
    }

    fn divided(&self, divisor: &NonZero<U256>) -> (Self, Self) {
        self.div_rem(divisor)
    }

    fn times_mod(&self, rhs: &Self, divisor: &NonZero<U256>) -> Self {
        self.mul_mod(rhs, divisor)
    }

    fn forms(values: &[Self], modulus: &Self) -> Vec<FixedMontyForm<4>> {
        let params = FixedMontyParams::new(Odd::new(*modulus).unwrap());
        values.iter().map(|value| FixedMontyForm::new(value, &params)).collect()
    }

    fn form_times(x: &FixedMontyForm<4>) -> FixedMontyForm<4> {
        x.mul(x)
    }

    fn form_power(x: &FixedMontyForm<4>, exponent: &Self) -> FixedMontyForm<4> {
        x.pow(exponent)
    }

    fn round_trip(x: &Self) -> Self {
        U256::from_be_slice(x.to_be_bytes().as_ref())
    }
}

fn main() {
    times::all();
}
