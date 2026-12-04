#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// An unsigned integer of `width` bits in decimal digits, from the little-endian 32-bit limbs
/// `limbs` (no `u128` holds 84 bits' worth of sign)
pub(super) fn limbs_text(limbs: &[u32]) -> String {
    let mut limbs = limbs.to_vec();
    let mut digits = Vec::new();
    while limbs.iter().any(|&l| l != 0) {
        let mut rem = 0u64;
        for l in limbs.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*l);
            *l = (cur / 10) as u32;
            rem = cur % 10;
        }
        digits.push(b'0' + rem as u8);
    }
    if digits.is_empty() {
        digits.push(b'0');
    }
    digits.reverse();
    String::from_utf8(digits).unwrap_or_default()
}

/// Decimal `text` as little-endian limbs of `width` bits
pub(super) fn text_limbs(text: &str, width: u32) -> Option<Vec<u32>> {
    let mut limbs = alloc::vec![0u32; width.div_ceil(32) as usize];
    for c in text.bytes() {
        let d = u64::from(c.checked_sub(b'0').filter(|d| *d < 10)?);
        let mut carry = d;
        for l in limbs.iter_mut() {
            let cur = u64::from(*l) * 10 + carry;
            *l = cur as u32;
            carry = cur >> 32;
        }
    }
    Some(limbs)
}

/// `limbs` of `width` bits negated (two's complement)
pub(super) fn negate(limbs: &mut [u32], width: u32) {
    let mut carry = 1u64;
    for l in limbs.iter_mut() {
        let cur = u64::from(!*l) + carry;
        *l = cur as u32;
        carry = cur >> 32;
    }
    mask(limbs, width);
}

pub(super) fn mask(limbs: &mut [u32], width: u32) {
    let rem = width % 32;
    if rem != 0
        && let Some(top) = limbs.last_mut()
    {
        *top &= (1u32 << rem) - 1;
    }
}

pub(super) fn top_bit(limbs: &[u32], width: u32) -> bool {
    let b = width - 1;
    limbs.get((b / 32) as usize).is_some_and(|l| l >> (b % 32) & 1 == 1)
}

/// The width of `!smt.bv<w>`
pub(super) fn bv_width(t: &Type<'_>) -> Option<u64> {
    let Type::Extended(e) = t else { return None };
    if e.name != "smt.bv" {
        return None;
    }
    e.inner()?.trim().parse().ok()
}

#[cfg(any())] // phase 4 2c: gated
/// `!smt.bv<w>`
pub(super) fn bv_of<'a>(w: u64) -> Option<Type<'a>> {
    crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(&alloc::format!("!smt.bv<{w}>"), |q| q.ty()).ok().map(|t| t.owned())
}
