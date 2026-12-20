// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// Adapted from lucid-softworks/lumen, crates/lumen/src/bigint.rs at 8d5c43b5353e (MIT, Copyright (c) 2026 Lucid
// Softworks limited; the licence is LICENSE-LUMEN): the representation and the schoolbook sum, difference
// and product. The division is Knuth's Algorithm D (Lumen's went bit by bit), and the shifts and the single-limb
// operations are new. Changes are listed in CHANGES.md.

//! Magnitudes: little-endian limbs of 64 bits with no zero limb at the top (zero is the empty slice).

use std::cmp::Ordering;

/// Drops the zero limbs at the top.
pub(crate) fn trim(v: &mut Vec<u64>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}

/// The number of bits up to the highest one that is set; 0 for zero.
pub(crate) fn bit_len(a: &[u64]) -> usize {
    match a.last() {
        None => 0,
        Some(top) => a.len() * 64 - top.leading_zeros() as usize,
    }
}

pub(crate) fn cmp(a: &[u64], b: &[u64]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

pub(crate) fn add(a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n + 1);
    let mut carry = 0u64;
    for i in 0..n {
        let x = if i < a.len() { a[i] } else { 0 };
        let y = if i < b.len() { b[i] } else { 0 };
        let (s1, c1) = x.overflowing_add(y);
        let (s2, c2) = s1.overflowing_add(carry);
        out.push(s2);
        carry = (c1 as u64) + (c2 as u64);
    }
    if carry != 0 {
        out.push(carry);
    }
    out
}

/// `a - b`, for `a >= b`.
pub(crate) fn sub(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0u64;
    for i in 0..a.len() {
        let y = if i < b.len() { b[i] } else { 0 };
        let (d1, b1) = a[i].overflowing_sub(y);
        let (d2, b2) = d1.overflowing_sub(borrow);
        out.push(d2);
        borrow = (b1 as u64) + (b2 as u64);
    }
    trim(&mut out);
    out
}

/// The product, by the schoolbook method: quadratic, which `MAX_BITS` keeps affordable.
pub(crate) fn mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u64; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0u128;
        for j in 0..b.len() {
            let cur = out[i + j] as u128 + (a[i] as u128) * (b[j] as u128) + carry;
            out[i + j] = cur as u64;
            carry = cur >> 64;
        }
        out[i + b.len()] = carry as u64;
    }
    trim(&mut out);
    out
}

/// `a = a * m + add`, in place.
pub(crate) fn mul_small_add(a: &mut Vec<u64>, m: u64, add: u64) {
    let mut carry = add as u128;
    for limb in a.iter_mut() {
        let cur = (*limb as u128) * (m as u128) + carry;
        *limb = cur as u64;
        carry = cur >> 64;
    }
    if carry != 0 {
        a.push(carry as u64);
    }
}

/// The quotient and the remainder of `a` divided by the one limb `d` (not zero).
pub(crate) fn divmod_small(a: &[u64], d: u64) -> (Vec<u64>, u64) {
    let mut q = vec![0u64; a.len()];
    let mut rem = 0u128;
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        let cur = (rem << 64) | a[i] as u128;
        q[i] = (cur / d as u128) as u64;
        rem = cur % d as u128;
    }
    trim(&mut q);
    (q, rem as u64)
}

/// `a << count`.
pub(crate) fn shl(a: &[u64], count: usize) -> Vec<u64> {
    if a.is_empty() {
        return Vec::new();
    }
    let limbs = count / 64;
    let bits = (count % 64) as u32;
    let mut out = vec![0u64; limbs];
    let mut carry = 0u64;
    for &d in a {
        if bits == 0 {
            out.push(d);
        } else {
            out.push((d << bits) | carry);
            carry = d >> (64 - bits);
        }
    }
    if carry != 0 {
        out.push(carry);
    }
    out
}

/// `a >> count`, and whether a bit that was set went out.
pub(crate) fn shr(a: &[u64], count: usize) -> (Vec<u64>, bool) {
    let limbs = count / 64;
    let bits = (count % 64) as u32;
    if limbs >= a.len() {
        return (Vec::new(), !a.is_empty());
    }
    let mut lost = a[..limbs].iter().any(|&d| d != 0);
    let mut out: Vec<u64> = a[limbs..].to_vec();
    if bits != 0 {
        if out[0] & ((1u64 << bits) - 1) != 0 {
            lost = true;
        }
        let mut prev = 0u64;
        let mut i = out.len();
        while i > 0 {
            i -= 1;
            let cur = out[i];
            out[i] = (cur >> bits) | (prev << (64 - bits));
            prev = cur;
        }
    }
    trim(&mut out);
    (out, lost)
}

/// The quotient and the remainder of `a` divided by `b` (not zero): Knuth's Algorithm D (TAOCP 2, 4.3.1), as in
/// Hacker's Delight `divmnu`, with limbs of 64 bits and a 128-bit intermediate.
pub(crate) fn divmod(a: &[u64], b: &[u64]) -> (Vec<u64>, Vec<u64>) {
    if cmp(a, b) == Ordering::Less {
        return (Vec::new(), a.to_vec());
    }
    if b.len() == 1 {
        let (q, r) = divmod_small(a, b[0]);
        return (q, if r == 0 { Vec::new() } else { vec![r] });
    }
    let n = b.len();
    let m = a.len() - n;
    // Normalise so that the divisor's top bit is set: the estimate of a quotient limb is then off by at most two.
    let s = b[n - 1].leading_zeros() as usize;
    let v = shl(b, s);
    let mut u = shl(a, s);
    while u.len() < a.len() + 1 {
        u.push(0);
    }
    let base = 1u128 << 64;
    let vn1 = v[n - 1] as u128;
    let vn2 = v[n - 2] as u128;
    let mut q = vec![0u64; m + 1];
    let mut j = m + 1;
    while j > 0 {
        j -= 1;
        let num = ((u[j + n] as u128) << 64) | u[j + n - 1] as u128;
        let mut qhat = num / vn1;
        let mut rhat = num % vn1;
        loop {
            if qhat >= base || qhat * vn2 > ((rhat << 64) | u[j + n - 2] as u128) {
                qhat -= 1;
                rhat += vn1;
                if rhat < base {
                    continue;
                }
            }
            break;
        }
        // u[j..=j+n] -= qhat * v
        let mut borrow = 0u64;
        let mut carry = 0u64;
        for i in 0..n {
            let p = qhat * (v[i] as u128) + carry as u128;
            carry = (p >> 64) as u64;
            let (d1, b1) = u[i + j].overflowing_sub(p as u64);
            let (d2, b2) = d1.overflowing_sub(borrow);
            u[i + j] = d2;
            borrow = (b1 as u64) + (b2 as u64);
        }
        let (d1, b1) = u[j + n].overflowing_sub(carry);
        let (d2, b2) = d1.overflowing_sub(borrow);
        u[j + n] = d2;
        if b1 || b2 {
            // The estimate was one too big: add the divisor back.
            qhat -= 1;
            let mut c = 0u128;
            for i in 0..n {
                let t = u[i + j] as u128 + v[i] as u128 + c;
                u[i + j] = t as u64;
                c = t >> 64;
            }
            u[j + n] = (u[j + n] as u128 + c) as u64;
        }
        q[j] = qhat as u64;
    }
    trim(&mut q);
    // The remainder is the low n limbs of u, shifted back.
    u.truncate(n);
    trim(&mut u);
    let (r, _) = shr(&u, s);
    (q, r)
}
