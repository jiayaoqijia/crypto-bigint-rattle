// Copyright 2026 The crypto-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote.

mod cases;

use crypto_bigint::{FixedMontyForm, FixedMontyParams, NonZero, Odd, U256};

impl cases::Shim for U256 {
    fn words(&self) -> [u64; 4] {
        self.to_words()
    }

    fn make(words: [u64; 4]) -> Self {
        U256::from_words(words)
    }

    fn carry_out(&self, rhs: &Self) -> (Self, u64) {
        self.carrying_add(rhs, 0)
    }

    fn borrow_out(&self, rhs: &Self) -> (Self, u64) {
        self.borrowing_sub(rhs, 0)
    }

    fn zero_test(&self) -> bool {
        self.is_zero()
    }

    fn checks(&self, rhs: &Self) -> [bool; 3] {
        [self.checked_add(rhs).is_some(), self.checked_sub(rhs).is_some(), self.checked_mul(rhs).is_some()]
    }

    fn bit_at(&self, index: u32) -> bool {
        self.bit(index)
    }

    fn divided(&self, rhs: &Self) -> Option<(Self, Self)> {
        let divisor = NonZero::new(*rhs)?;
        Some(self.div_rem_vartime(&divisor))
    }

    fn modular(&self, rhs: &Self, p: &Self) -> Option<[Self; 6]> {
        let p = NonZero::new(*p)?;
        // The crate asks for numbers below `p`: subtracting `p` borrows.
        let (_, low) = self.borrowing_sub(&p.get(), 0);
        let (_, high) = rhs.borrowing_sub(&p.get(), 0);
        if low == 0 || high == 0 {
            return None;
        }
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
        let modulus = Odd::new(*p)?;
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
        self.to_le_bytes()
    }

    fn high_first(&self) -> Vec<u8> {
        self.to_be_bytes()
    }

    fn of_le(bytes: &[u8; 32]) -> Self {
        U256::from_le_slice(bytes)
    }

    fn of_be(bytes: &[u8; 32]) -> Self {
        U256::from_be_slice(bytes)
    }
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    for number in 0..cases::GROUPS {
        let lines = cases::group(number);
        let mut wrong = 0;
        for line in &lines {
            let end = line_end(&data, from);
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += 1;
            } else {
                failed += 1;
                wrong += 1;
                if wrong <= 3 {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<28} {:>8} cases, {} wrong", cases::NAMES[number], lines.len(), wrong);
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
