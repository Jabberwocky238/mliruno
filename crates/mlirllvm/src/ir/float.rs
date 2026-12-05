//! Floating-point literals as LLVM 23 writes and reads them (`AsmWriter`'s
//! `writeAPFloatInternal`, `APFloat::toString`, `LLLexer`'s float tokens): `+inf`, `-qnan`,
//! `+nan(0x1)`, `+snan(0x1)`, six significant digits as `1.500000e+00` when they read back as
//! the same value, else `f0x` and the bits. The hex forms of older LLVMs (`0x..`, `0xK..`,
//! `0xL..`, `0xH..`, `0xR..`) are still read.

use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt::{self, Write};

use super::ty::FloatKind;

/// A kind's layout: exponent bits, stored significand bits, and whether the significand's
/// integer bit is stored (x86_fp80).
fn layout(k: FloatKind) -> (u32, u32, bool) {
    match k {
        FloatKind::Half => (5, 10, false),
        FloatKind::BFloat => (8, 7, false),
        FloatKind::Float => (8, 23, false),
        FloatKind::Double => (11, 52, false),
        FloatKind::X86Fp80 => (15, 64, true),
        FloatKind::Fp128 => (15, 112, false),
        // (its high double's: what is asked of it is asked of that)
        FloatKind::PpcFp128 => (11, 52, false),
    }
}

/// The significand bits of `k` below the integer bit.
fn fraction_bits(k: FloatKind) -> u32 {
    let (_, m, explicit) = layout(k);
    if explicit { m - 1 } else { m }
}

/// The exponent bias of `k`.
fn bias(k: FloatKind) -> i64 {
    (1i64 << (layout(k).0 - 1)) - 1
}

fn mask(n: u32) -> u128 {
    if n >= 128 {
        u128::MAX
    } else {
        (1u128 << n) - 1
    }
}

/// The parts of `bits`: sign, biased exponent, significand bits below the integer bit.
fn parts(k: FloatKind, bits: u128) -> (bool, u128, u128) {
    let (e, m, _) = layout(k);
    (
        (bits >> (e + m)) & 1 == 1,
        (bits >> m) & mask(e),
        bits & mask(fraction_bits(k)),
    )
}

/// `bits` of `k` from its parts (`frac` below the integer bit).
fn assemble(k: FloatKind, sign: bool, exp: u128, frac: u128) -> u128 {
    let (e, m, explicit) = layout(k);
    let int = if explicit && exp != 0 {
        1u128 << (m - 1)
    } else {
        0
    };
    (u128::from(sign) << (e + m)) | (exp << m) | int | frac
}

/// A nonnegative integer of any size: 32-bit limbs, the least significant first, no zero limb
/// on top.
#[derive(Clone)]
struct Big(Vec<u32>);

impl Big {
    fn of(mut v: u128) -> Big {
        let mut l = Vec::new();
        while v != 0 {
            l.push(v as u32);
            v >>= 32;
        }
        Big(l)
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn bits(&self) -> u32 {
        self.0.last().map_or(0, |&t| {
            (self.0.len() as u32 - 1) * 32 + 32 - t.leading_zeros()
        })
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    /// `self * m + a`.
    fn mul_add(&mut self, m: u32, a: u32) {
        let mut carry = u64::from(a);
        for l in &mut self.0 {
            let x = u64::from(*l) * u64::from(m) + carry;
            *l = x as u32;
            carry = x >> 32;
        }
        if carry != 0 {
            self.0.push(carry as u32);
        }
        self.trim();
    }

    fn mul_pow5(&mut self, mut n: u32) {
        while n >= 13 {
            self.mul_add(1_220_703_125, 0);
            n -= 13;
        }
        self.mul_add(5u32.pow(n), 0);
    }

    fn shl(&mut self, n: u32) {
        if self.is_zero() {
            return;
        }
        let b = n % 32;
        if b != 0 {
            let mut carry = 0;
            for l in &mut self.0 {
                let x = (*l << b) | carry;
                carry = *l >> (32 - b);
                *l = x;
            }
            if carry != 0 {
                self.0.push(carry);
            }
        }
        self.0
            .splice(0..0, core::iter::repeat_n(0, (n / 32) as usize));
    }

    fn shr1(&mut self) {
        let mut carry = 0;
        for l in self.0.iter_mut().rev() {
            let x = (*l >> 1) | (carry << 31);
            carry = *l & 1;
            *l = x;
        }
        self.trim();
    }

    fn cmp(&self, o: &Big) -> Ordering {
        self.0
            .len()
            .cmp(&o.0.len())
            .then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }

    /// `self - o`, `o` not above `self`.
    fn sub(&mut self, o: &Big) {
        let mut borrow = 0i64;
        for (k, l) in self.0.iter_mut().enumerate() {
            let x = i64::from(*l) - i64::from(o.0.get(k).copied().unwrap_or(0)) - borrow;
            borrow = i64::from(x < 0);
            *l = (x + (borrow << 32)) as u32;
        }
        self.trim();
    }

    /// `self / d` rounded down (below 2^128), and whether something remains.
    fn div(mut self, d: &Big) -> (u128, bool) {
        let Some(k) = self.bits().checked_sub(d.bits()) else {
            return (0, !self.is_zero());
        };
        let mut ds = d.clone();
        ds.shl(k);
        let mut q = 0u128;
        for i in (0..=k).rev() {
            if self.cmp(&ds) != Ordering::Less {
                self.sub(&ds);
                q |= 1 << i;
            }
            ds.shr1();
        }
        (q, !self.is_zero())
    }
}

/// `num / den * 2^x2` as `k`'s bits, rounded to nearest even (LLVM's `APFloat` conversions).
fn round(k: FloatKind, sign: bool, num: Big, den: Big, x2: i64) -> u128 {
    if num.is_zero() {
        return assemble(k, sign, 0, 0);
    }
    let fbits = fraction_bits(k);
    let precision = i64::from(fbits) + 1;
    let emin = 1 - bias(k) - i64::from(fbits);
    // floor(log2 v) is l2 or l2 - 1; take the quotient with precision + 2 bits or more
    let l2 = i64::from(num.bits()) - i64::from(den.bits()) + x2;
    let l0 = l2 - precision - 3;
    let (mut n, mut d) = (num, den);
    let sh = x2 - l0;
    if sh >= 0 {
        n.shl(sh as u32);
    } else {
        d.shl((-sh) as u32);
    }
    let (q, rest) = n.div(&d);
    let top = 127 - i64::from(q.leading_zeros()) + l0;
    let mut lsb = core::cmp::max(emin, top - i64::from(fbits));
    let shift = (lsb - l0) as u32;
    let (mut m, half, sticky) = if shift >= 127 {
        (0, false, true)
    } else {
        (
            q >> shift,
            (q >> (shift - 1)) & 1 == 1,
            q & mask(shift - 1) != 0 || rest,
        )
    };
    if half && (sticky || m & 1 == 1) {
        m += 1;
    }
    if m >> precision != 0 {
        m >>= 1;
        lsb += 1;
    }
    if m == 0 {
        return assemble(k, sign, 0, 0);
    }
    if m >> fbits == 0 {
        return assemble(k, sign, 0, m);
    }
    let exp = lsb + i64::from(fbits) + bias(k);
    let top_exp = mask(layout(k).0);
    if exp >= top_exp as i64 {
        return assemble(k, sign, top_exp, 0);
    }
    assemble(k, sign, exp as u128, m & mask(fbits))
}

/// A double as `k`'s bits (LLVM's reading of an old `0x..` literal of a double's bits).
pub(crate) fn from_f64(k: FloatKind, d: f64) -> u128 {
    let b = d.to_bits();
    let sign = b >> 63 == 1;
    let fbits = fraction_bits(k);
    let top = mask(layout(k).0);
    let exp = (b >> 52) & 0x7ff;
    let frac = u128::from(b & ((1 << 52) - 1));
    if exp == 0x7ff {
        if frac == 0 {
            return assemble(k, sign, top, 0);
        }
        // a NaN: its payload's top bits, made quiet when narrowed
        let frac = if fbits >= 52 {
            frac << (fbits - 52)
        } else {
            (frac >> (52 - fbits)) | (1u128 << (fbits - 1))
        };
        return assemble(k, sign, top, frac);
    }
    let (sig, p) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp as i64 - 1075)
    };
    round(k, sign, Big::of(sig), Big::of(1), p)
}

/// A finite value as `APFloat::toString(.., 6, 0, false)` writes it: six significant digits,
/// `1.500000e+00`.
fn decimal(k: FloatKind, bits: u128) -> String {
    let (sign, exp, frac) = parts(k, bits);
    let mut out = String::new();
    if sign {
        out.push('-');
    }
    if exp == 0 && frac == 0 {
        out.push_str("0.000000e+00");
        return out;
    }
    let fbits = fraction_bits(k);
    let (sig, p) = if exp == 0 {
        (frac, 1 - bias(k) - i64::from(fbits))
    } else {
        (frac | (1 << fbits), exp as i64 - bias(k) - i64::from(fbits))
    };
    let tz = sig.trailing_zeros();
    let (sig, p) = (sig >> tz, p + i64::from(tz));
    // sig * 2^p as n * 10^e10
    let mut n = Big::of(sig);
    let mut e10 = 0i64;
    if p > 0 {
        n.shl(p as u32);
    } else if p < 0 {
        n.mul_pow5((-p) as u32);
        e10 = p;
    }
    // AdjustToPrecision of the integer: divide out the tens beyond what six digits need
    let required = (6u32 * 196).div_ceil(59);
    let bits = n.bits();
    let mut q = if bits > required && (bits - required) * 59 / 196 > 0 {
        let t = (bits - required) * 59 / 196;
        e10 += i64::from(t);
        let mut d = Big::of(1);
        d.mul_pow5(t);
        d.shl(t);
        n.div(&d).0
    } else {
        n.div(&Big::of(1)).0
    };
    // the digits, least significant first, trailing zeros dropped
    let mut digits: Vec<u8> = Vec::new();
    while q != 0 {
        let d = (q % 10) as u8;
        q /= 10;
        if digits.is_empty() && d == 0 {
            e10 += 1;
        } else {
            digits.push(b'0' + d);
        }
    }
    // AdjustToPrecision of the digits: round half up to six
    if digits.len() > 6 {
        let mut first = digits.len() - 6;
        if digits[first - 1] < b'5' {
            while first < digits.len() && digits[first] == b'0' {
                first += 1;
            }
        } else {
            while first < digits.len() && digits[first] == b'9' {
                first += 1;
            }
            if first == digits.len() {
                digits = alloc::vec![b'1'];
                e10 += first as i64;
                first = 0;
            } else {
                digits[first] += 1;
            }
        }
        e10 += first as i64;
        digits.drain(..first);
    }
    let n = digits.len();
    e10 += n as i64 - 1;
    out.push(char::from(digits[n - 1]));
    out.push('.');
    for &d in digits[..n - 1].iter().rev() {
        out.push(char::from(d));
    }
    for _ in 0..7 - n {
        out.push('0');
    }
    let _ = write!(
        out,
        "e{}{:02}",
        if e10 < 0 { '-' } else { '+' },
        e10.unsigned_abs()
    );
    out
}

/// The high double of a `ppc_fp128`, and the low one.
fn halves(bits: u128) -> (u128, u128) {
    (bits & mask(64), bits >> 64)
}

/// A float as LLVM writes it.
pub(super) fn write(f: &mut impl Write, k: FloatKind, bits: u128) -> fmt::Result {
    if k == FloatKind::PpcFp128 {
        // the high double's way when the low one is +0.0 and it reads back the same, else the bits
        let (hi, lo) = halves(bits);
        let mut s = String::new();
        write(&mut s, FloatKind::Double, hi)?;
        if lo == 0 && parse(k, &s) == Some(bits) {
            return f.write_str(&s);
        }
        return write!(f, "f0x{bits:032X}");
    }
    let fbits = fraction_bits(k);
    let (sign, exp, frac) = parts(k, bits);
    let s = if sign { '-' } else { '+' };
    if exp == mask(layout(k).0) {
        if frac == 0 {
            return write!(f, "{s}inf");
        }
        let quiet = 1u128 << (fbits - 1);
        if frac == quiet {
            return write!(f, "{s}qnan");
        }
        let snan = if frac & quiet == 0 { "s" } else { "" };
        return write!(f, "{s}{snan}nan(0x{:X})", frac & !quiet);
    }
    let text = decimal(k, bits);
    if parse(k, &text) == Some(bits) {
        return f.write_str(&text);
    }
    let digits = (k.bits() as usize).div_ceil(4);
    write!(f, "f0x{:0digits$X}", bits & mask(k.bits()))
}

/// A float literal's bits: decimal, `f0x..`, the special values, or an older hex form.
pub(super) fn parse(k: FloatKind, s: &str) -> Option<u128> {
    let hex = |h: &str| u128::from_str_radix(h, 16).ok();
    if k == FloatKind::PpcFp128 {
        if let Some(h) = s.strip_prefix("0xM").filter(|h| h.len() == 32) {
            return Some(hex(&h[16..])? << 64 | hex(&h[..16])?);
        }
        if let Some(h) = s.strip_prefix("f0x") {
            return hex(h);
        }
        // a value a double holds exactly: the high double, the low +0.0 (the exact value of the
        // literal, as a quad, the double's)
        let hi = parse(FloatKind::Double, s)?;
        let (_, exp, _) = parts(FloatKind::Double, hi);
        let special = exp == mask(11);
        let exact = special || parse(FloatKind::Fp128, s)? == from_f64(FloatKind::Fp128, f64::from_bits(hi as u64));
        return exact.then_some(hi);
    }
    if let Some(h) = s.strip_prefix("f0x") {
        return hex(h).filter(|&b| b <= mask(k.bits()));
    }
    if let Some(h) = s.strip_prefix("0x") {
        return match h.as_bytes().first() {
            Some(b'K') if h.len() == 21 => Some(hex(&h[1..5])? << 64 | hex(&h[5..])?),
            Some(b'L') if h.len() == 33 => Some(hex(&h[17..])? << 64 | hex(&h[1..17])?),
            Some(b'H' | b'R') => hex(&h[1..]),
            Some(b'K' | b'L') => None,
            // a double's bits, for a double, a float or a half
            _ => Some(from_f64(k, f64::from_bits(u64::try_from(hex(h)?).ok()?))),
        };
    }
    let fbits = fraction_bits(k);
    let top = mask(layout(k).0);
    let (sign, body) = match s.as_bytes().first() {
        Some(b'+') => (false, &s[1..]),
        Some(b'-') => (true, &s[1..]),
        _ => (false, s),
    };
    let quiet = 1u128 << (fbits - 1);
    let payload = |p: &str| -> Option<u128> {
        let h = p.strip_prefix('(')?.strip_suffix(')')?.strip_prefix("0x")?;
        Some(hex(h)? & mask(fbits - 1))
    };
    match body {
        "inf" => return Some(assemble(k, sign, top, 0)),
        "qnan" => return Some(assemble(k, sign, top, quiet)),
        _ => {}
    }
    if let Some(p) = body.strip_prefix("snan") {
        let p = payload(p)?;
        return Some(assemble(k, sign, top, if p == 0 { 1 } else { p }));
    }
    if let Some(p) = body.strip_prefix("nan") {
        return Some(assemble(k, sign, top, quiet | payload(p)?));
    }
    // digits[.digits][e[+-]digits]
    let (mantissa, e) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], body[i + 1..].parse::<i64>().ok()?),
        None => (body, 0),
    };
    let (int, fract) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if int.is_empty() && fract.is_empty() {
        return None;
    }
    let mut d = Big::of(0);
    for c in int.bytes().chain(fract.bytes()) {
        if !c.is_ascii_digit() {
            return None;
        }
        d.mul_add(10, u32::from(c - b'0'));
    }
    if d.is_zero() {
        return Some(assemble(k, sign, 0, 0));
    }
    let x = e - fract.len() as i64;
    // far beyond any kind's range: LLVM's "floating-point constant overflowed type"
    if x > 40_000 {
        return None;
    }
    if x < -40_000 {
        return None;
    }
    let mut den = Big::of(1);
    if x >= 0 {
        d.mul_pow5(x as u32);
    } else {
        den.mul_pow5((-x) as u32);
    }
    // LLVM's "overflowed type" and "underflowed type" (to zero)
    let b = round(k, sign, d, den, x);
    let (_, exp, frac) = parts(k, b);
    (exp != top && (exp != 0 || frac != 0)).then_some(b)
}

/// `1 / x` when it is exact and normal, `x` a power of two (LLVM's `getExactInverse` as
/// `foldFDivConstantDivisor` needs it).
pub(crate) fn exact_inverse(k: FloatKind, bits: u128) -> Option<u128> {
    if k == FloatKind::PpcFp128 {
        return None;
    }
    let (sign, exp, frac) = parts(k, bits);
    let max = mask(layout(k).0);
    if frac != 0 || exp == 0 || exp == max {
        return None;
    }
    let inv = 2 * i128::from(bias(k)) - exp as i128;
    (1..max as i128).contains(&inv).then(|| assemble(k, sign, inv as u128, 0))
}

/// Whether `bits` is a NaN, an infinity, a zero.
pub(crate) fn classify(k: FloatKind, bits: u128) -> (bool, bool, bool) {
    // a double-double is of its high double's class
    let (k, bits) = if k == FloatKind::PpcFp128 { (FloatKind::Double, halves(bits).0) } else { (k, bits) };
    let (_, exp, frac) = parts(k, bits);
    let max = mask(layout(k).0);
    (exp == max && frac != 0, exp == max && frac == 0, exp == 0 && frac == 0)
}

/// The largest power of two below the infinities of `k`, as an exponent.
pub(crate) fn max_exponent(k: FloatKind) -> i64 {
    bias(k)
}
