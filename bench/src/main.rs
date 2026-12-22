// Copyright 2026 The crypto-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use crypto_bigint::{FixedMontyForm, FixedMontyParams, NonZero, Odd, U256};

impl times::Shim for U256 {
    type Divisor = NonZero<4>;
    type Form = FixedMontyForm<4>;

    fn make(words: [u64; 4]) -> Self {
        U256::from_words(words)
    }

    fn divisor(&self) -> NonZero<4> {
        NonZero::new(*self).unwrap()
    }

    fn divided(&self, divisor: &NonZero<4>) -> (Self, Self) {
        self.div_rem_vartime(divisor)
    }

    fn times_mod(&self, rhs: &Self, divisor: &NonZero<4>) -> Self {
        self.mul_mod_vartime(rhs, divisor)
    }

    fn forms(values: &[Self], modulus: &Self) -> Vec<FixedMontyForm<4>> {
        let params = FixedMontyParams::new_vartime(Odd::new(*modulus).unwrap());
        let mut forms = Vec::new();
        for value in values {
            forms.push(FixedMontyForm::new(value, &params));
        }
        forms
    }

    fn form_times(x: &FixedMontyForm<4>) -> FixedMontyForm<4> {
        x.mul(x)
    }

    fn form_power(x: &FixedMontyForm<4>, exponent: &Self) -> FixedMontyForm<4> {
        x.pow(exponent)
    }

    fn round_trip(x: &Self) -> Self {
        U256::from_be_slice(&x.to_be_bytes())
    }
}

fn main() {
    times::all();
}
