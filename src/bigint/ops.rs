// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// Adapted from lucid-softworks/lumen, crates/lumen/src/bigint.rs at 8d5c43b5353e (MIT, Copyright (c) 2026 Lucid
// Softworks limited; the licence is LICENSE-LUMEN). Changes are listed in CHANGES.md.

//! The signed operations of BigInt: the arithmetic, the bit operations on two's complement, the shifts, `**` and
//! `BigInt.asIntN` and `asUintN`.

use super::*;

impl BigInt {
    pub fn neg(&self) -> BigInt {
        BigInt::make(!self.neg, self.mag.clone())
    }

    pub fn abs(&self) -> BigInt {
        BigInt::make(false, self.mag.clone())
    }

    pub fn add(&self, o: &BigInt) -> BigResult {
        let sum = if self.neg == o.neg {
            BigInt::make(self.neg, mag::add(&self.mag, &o.mag))
        } else {
            match mag::cmp(&self.mag, &o.mag) {
                Ordering::Equal => BigInt::zero(),
                Ordering::Greater => BigInt::make(self.neg, mag::sub(&self.mag, &o.mag)),
                Ordering::Less => BigInt::make(o.neg, mag::sub(&o.mag, &self.mag)),
            }
        };
        sum.checked()
    }

    pub fn sub(&self, o: &BigInt) -> BigResult {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &BigInt) -> BigResult {
        // The product has one bit less than the two lengths together, or that many: refuse before computing it.
        if !self.is_zero() && !o.is_zero() && self.bit_len() + o.bit_len() > MAX_BITS + 1 {
            return Err(BigError::TooBig);
        }
        BigInt::make(self.neg != o.neg, mag::mul(&self.mag, &o.mag)).checked()
    }

    /// Division that truncates toward zero.
    pub fn div(&self, o: &BigInt) -> BigResult {
        if o.is_zero() {
            return Err(BigError::DivisionByZero);
        }
        let (q, _) = mag::divmod(&self.mag, &o.mag);
        Ok(BigInt::make(self.neg != o.neg, q))
    }

    /// The remainder, with the sign of the dividend.
    pub fn rem(&self, o: &BigInt) -> BigResult {
        if o.is_zero() {
            return Err(BigError::DivisionByZero);
        }
        let (_, r) = mag::divmod(&self.mag, &o.mag);
        Ok(BigInt::make(self.neg, r))
    }

    /// `self ** o`.
    pub fn pow(&self, o: &BigInt) -> BigResult {
        if o.neg {
            return Err(BigError::NegativeExponent);
        }
        if o.is_zero() {
            return Ok(BigInt::from_u64(1));
        }
        if self.is_zero() {
            return Ok(BigInt::zero());
        }
        if self.mag.len() == 1 && self.mag[0] == 1 {
            // 1n and -1n: the sign is that of the exponent's parity.
            return Ok(BigInt::make(self.neg && o.is_odd(), vec![1]));
        }
        // |self| >= 2: the result has at least (bits - 1) * exponent bits, so an exponent past MAX_BITS is too big.
        let e = match o.to_i64() {
            Some(e) if (e as u64) <= MAX_BITS as u64 => e as u64,
            _ => return Err(BigError::TooBig),
        };
        if (self.bit_len() as u64 - 1) * e > MAX_BITS as u64 {
            return Err(BigError::TooBig);
        }
        let mut result = BigInt::from_u64(1);
        let mut base = self.clone();
        let mut e = e;
        while e > 0 {
            if e & 1 == 1 {
                result = result.mul(&base)?;
            }
            e >>= 1;
            if e > 0 {
                base = base.mul(&base)?;
            }
        }
        Ok(result)
    }

    /// `self << count`; a negative count shifts right.
    pub fn shl(&self, count: &BigInt) -> BigResult {
        if count.neg {
            return Ok(self.shr_by(count.mag.as_slice()));
        }
        if self.is_zero() || count.is_zero() {
            return Ok(self.clone());
        }
        match count.to_i64() {
            Some(c) if (c as u64) <= MAX_BITS as u64 && self.bit_len() + (c as usize) <= MAX_BITS => {
                Ok(BigInt::make(self.neg, mag::shl(&self.mag, c as usize)))
            }
            _ => Err(BigError::TooBig),
        }
    }

    /// `self >> count`; a negative count shifts left.
    pub fn shr(&self, count: &BigInt) -> BigResult {
        self.shl(&count.neg())
    }

    /// An arithmetic shift right by the magnitude `count`: it floors toward negative infinity.
    fn shr_by(&self, count: &[u64]) -> BigInt {
        let c = if count.len() > 1 || (count.len() == 1 && count[0] > usize::MAX as u64 / 2) {
            usize::MAX / 2
        } else if count.is_empty() {
            0
        } else {
            count[0] as usize
        };
        let (out, lost) = mag::shr(&self.mag, c);
        let q = BigInt::make(self.neg, out);
        // A negative number rounds down, away from zero, when a bit went out.
        if self.neg && lost {
            BigInt::make(true, mag::add(&q.mag, &[1]))
        } else {
            q
        }
    }

    pub fn bitand(&self, o: &BigInt) -> BigResult {
        self.bitop(o, |a, b| a & b)
    }

    pub fn bitor(&self, o: &BigInt) -> BigResult {
        self.bitop(o, |a, b| a | b)
    }

    pub fn bitxor(&self, o: &BigInt) -> BigResult {
        self.bitop(o, |a, b| a ^ b)
    }

    /// `~self`, which is `-self - 1`.
    pub fn not(&self) -> BigResult {
        self.neg().sub(&BigInt::from_u64(1))
    }

    /// A bitwise operation on the two's complement forms, which have one limb more than the longer magnitude so that
    /// the sign bit is there.
    fn bitop(&self, o: &BigInt, f: fn(u64, u64) -> u64) -> BigResult {
        let n = self.mag.len().max(o.mag.len()) + 1;
        let a = self.twos(n);
        let b = o.twos(n);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            out.push(f(a[i], b[i]));
        }
        BigInt::from_twos(out).checked()
    }

    /// The two's complement form in `n` limbs.
    fn twos(&self, n: usize) -> Vec<u64> {
        let mut v = vec![0u64; n];
        for i in 0..self.mag.len() {
            v[i] = self.mag[i];
        }
        if self.neg {
            negate_twos(&mut v);
        }
        v
    }

    fn from_twos(mut v: Vec<u64>) -> BigInt {
        let neg = v.last().map(|d| d >> 63 == 1).unwrap_or(false);
        if neg {
            negate_twos(&mut v);
        }
        BigInt::make(neg, v)
    }

    /// `BigInt.asUintN(bits, self)`: the value modulo 2^bits.
    pub fn as_uint_n(&self, bits: u64) -> BigResult {
        if bits == 0 || self.is_zero() {
            return Ok(BigInt::zero());
        }
        if !self.neg && (self.bit_len() as u64) <= bits {
            return Ok(self.clone());
        }
        if bits > MAX_BITS as u64 {
            // A negative number would give 2^bits - |self|, which is as long as `bits`.
            return if self.neg { Err(BigError::TooBig) } else { Ok(self.clone()) };
        }
        let bits = bits as usize;
        // The low `bits` bits of the two's complement form.
        let n = (bits + 63) / 64;
        let mut v = self.twos(n.max(self.mag.len() + 1));
        v.truncate(n);
        if bits % 64 != 0 {
            let last = v.len() - 1;
            v[last] &= (1u64 << (bits % 64)) - 1;
        }
        Ok(BigInt::make(false, v))
    }

    /// `BigInt.asIntN(bits, self)`: the value modulo 2^bits, in the range -2^(bits-1) to 2^(bits-1) - 1.
    pub fn as_int_n(&self, bits: u64) -> BigResult {
        if bits == 0 || self.is_zero() {
            return Ok(BigInt::zero());
        }
        // It fits already if its magnitude has fewer than `bits` bits, or if it is -2^(bits-1) exactly.
        let len = self.bit_len() as u64;
        if len < bits {
            return Ok(self.clone());
        }
        if bits > MAX_BITS as u64 + 1 {
            return Ok(self.clone());
        }
        let u = self.as_uint_n(bits)?;
        let top = BigInt::from_u64(1).shl(&BigInt::from_u64(bits - 1))?;
        if u.cmp(&top) == Ordering::Less {
            Ok(u)
        } else {
            u.sub(&top.shl(&BigInt::from_u64(1))?)
        }
    }
}

/// Negates a two's complement number in place: invert every limb, then add one.
fn negate_twos(v: &mut [u64]) {
    for d in v.iter_mut() {
        *d = !*d;
    }
    let mut i = 0;
    while i < v.len() {
        let (s, carry) = v[i].overflowing_add(1);
        v[i] = s;
        if !carry {
            break;
        }
        i += 1;
    }
}
