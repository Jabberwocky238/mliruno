//! 常量的数值：定宽整数 [`ApInt`]、按位存的浮点 [`ApFloat`] 与 [`WideFloat`]（`f80` / `f128`），以及它们与属性的互转。
//!
//! 属性里的整数是数值（[`AttrData::Int`] / [`AttrData::WideInt`]，补码），浮点是位型；写法都从这里出。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use mlircontext::{Attr, AttrData, FloatKind, Context, Signedness, Ty, TypeData};

use crate::{Const, Scalar, Shaped};

/// 256 位无符号数
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Wide {
    lo: u128,
    hi: u128,
}

impl Wide {
    const ZERO: Wide = Wide { lo: 0, hi: 0 };
    const ONE: Wide = Wide { lo: 1, hi: 0 };
    const HALF: u32 = 128;

    #[inline]
    fn of(lo: u128) -> Self {
        Wide { lo, hi: 0 }
    }

    #[inline]
    fn of_signed(v: i128) -> Self {
        Wide { lo: v as u128, hi: if v < 0 { u128::MAX } else { 0 } }
    }

    /// 补码 `words`（低位的字在前），不足 256 位的按符号扩展
    fn of_words(words: &[u64]) -> Self {
        let fill = if words.last().is_some_and(|w| w >> 63 == 1) { u64::MAX } else { 0 };
        let half = |i: usize| u128::from(words.get(i).copied().unwrap_or(fill)) | u128::from(words.get(i + 1).copied().unwrap_or(fill)) << 64;
        Wide { lo: half(0), hi: half(2) }
    }

    /// 低位的字在前
    fn words(self) -> [u64; 4] {
        [self.lo as u64, (self.lo >> 64) as u64, self.hi as u64, (self.hi >> 64) as u64]
    }

    #[inline]
    fn mask(width: u32) -> Self {
        match width {
            0 => Wide::ZERO,
            w if w < Self::HALF => Wide::of((1u128 << w) - 1),
            w if w < 2 * Self::HALF => Wide { lo: u128::MAX, hi: (1u128 << (w - Self::HALF)) - 1 },
            _ => Wide { lo: u128::MAX, hi: u128::MAX },
        }
    }

    #[inline]
    fn is_zero(self) -> bool {
        self.lo == 0 && self.hi == 0
    }

    #[inline]
    fn and(self, o: Self) -> Self {
        Wide { lo: self.lo & o.lo, hi: self.hi & o.hi }
    }

    #[inline]
    fn or(self, o: Self) -> Self {
        Wide { lo: self.lo | o.lo, hi: self.hi | o.hi }
    }

    #[inline]
    fn xor(self, o: Self) -> Self {
        Wide { lo: self.lo ^ o.lo, hi: self.hi ^ o.hi }
    }

    #[inline]
    fn not(self) -> Self {
        Wide { lo: !self.lo, hi: !self.hi }
    }

    #[inline]
    fn add(self, o: Self) -> Self {
        let (lo, carry) = self.lo.overflowing_add(o.lo);
        Wide { lo, hi: self.hi.wrapping_add(o.hi).wrapping_add(u128::from(carry)) }
    }

    #[inline]
    fn sub(self, o: Self) -> Self {
        self.add(o.not().add(Wide::ONE))
    }

    fn mul_halves(a: u128, b: u128) -> Wide {
        const LIMB: u32 = 64;
        let (a0, a1) = (a as u64 as u128, a >> LIMB);
        let (b0, b1) = (b as u64 as u128, b >> LIMB);
        let (p00, p01, p10, p11) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
        let mid = (p00 >> LIMB) + (p01 as u64 as u128) + (p10 as u64 as u128);
        let lo = (p00 as u64 as u128) | (mid << LIMB);
        let hi = p11 + (p01 >> LIMB) + (p10 >> LIMB) + (mid >> LIMB);
        Wide { lo, hi }
    }

    fn mul(self, o: Self) -> Self {
        let low = Self::mul_halves(self.lo, o.lo);
        Wide { lo: low.lo, hi: low.hi.wrapping_add(self.lo.wrapping_mul(o.hi)).wrapping_add(self.hi.wrapping_mul(o.lo)) }
    }

    fn shl(self, by: u32) -> Self {
        match by {
            0 => self,
            b if b < Self::HALF => Wide { lo: self.lo << b, hi: (self.hi << b) | (self.lo >> (Self::HALF - b)) },
            b if b < 2 * Self::HALF => Wide { lo: 0, hi: self.lo << (b - Self::HALF) },
            _ => Wide::ZERO,
        }
    }

    fn shr(self, by: u32) -> Self {
        match by {
            0 => self,
            b if b < Self::HALF => Wide { lo: (self.lo >> b) | (self.hi << (Self::HALF - b)), hi: self.hi >> b },
            b if b < 2 * Self::HALF => Wide { lo: self.hi >> (b - Self::HALF), hi: 0 },
            _ => Wide::ZERO,
        }
    }

    #[inline]
    fn bit(self, i: u32) -> bool {
        !self.shr(i).and(Wide::ONE).is_zero()
    }

    fn leading_zeros(self) -> u32 {
        if self.hi != 0 { self.hi.leading_zeros() } else { Self::HALF + self.lo.leading_zeros() }
    }

    fn trailing_zeros(self) -> u32 {
        if self.lo != 0 { self.lo.trailing_zeros() } else { Self::HALF + self.hi.trailing_zeros() }
    }

    fn count_ones(self) -> u32 {
        self.lo.count_ones() + self.hi.count_ones()
    }

    fn divrem(self, o: Self) -> (Self, Self) {
        if self.hi == 0 && o.hi == 0 {
            return (Wide::of(self.lo / o.lo), Wide::of(self.lo % o.lo));
        }
        let (mut q, mut r) = (Wide::ZERO, Wide::ZERO);
        for i in (0..2 * Self::HALF).rev() {
            r = r.shl(1).or(Wide::of(u128::from(self.bit(i))));
            if r.cmp(&o) != Ordering::Less {
                r = r.sub(o);
                q = q.or(Wide::ONE.shl(i));
            }
        }
        (q, r)
    }
}

impl PartialOrd for Wide {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Wide {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.hi, self.lo).cmp(&(o.hi, o.lo))
    }
}

/// 位宽为 `width` 的整数（至多 256 位），符号由用它的一方解释
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ApInt {
    pub width: u32,
    bits: Wide,
}

impl ApInt {
    /// 不超过它的宽度放得进 `i128`
    pub(crate) const NARROW: u32 = 128;

    #[inline]
    fn mask(width: u32) -> Wide {
        Wide::mask(width)
    }

    #[inline]
    fn of(width: u32, bits: Wide) -> Self {
        Self { width, bits: bits.and(Self::mask(width)) }
    }

    /// 位模式 `v` 的低 `w` 位（`w >= 64` 时原样）
    #[inline]
    pub const fn low_bits(v: u64, w: u32) -> u64 {
        if w >= 64 { v } else { v & ((1u64 << w) - 1) }
    }

    #[inline]
    pub fn new(width: u32, value: i128) -> Self {
        Self::of(width, Wide::of_signed(value))
    }

    #[inline]
    pub fn from_bits(width: u32, bits: u128) -> Self {
        Self::of(width, Wide::of(bits))
    }

    #[inline]
    pub fn zero(width: u32) -> Self {
        Self { width, bits: Wide::ZERO }
    }

    #[inline]
    pub fn all_ones(width: u32) -> Self {
        Self { width, bits: Self::mask(width) }
    }

    #[inline]
    pub fn bits(self) -> u128 {
        self.bits.lo
    }

    #[inline]
    pub fn unsigned(self) -> u128 {
        self.bits.lo
    }

    /// 按有符号解释，放得进 `i64` 时的值
    #[inline]
    pub fn as_i64(self) -> Option<i64> {
        i64::try_from(self.signed()).ok()
    }

    /// 按无符号解释，放得进 `u64` 时的值
    #[inline]
    pub fn as_u64(self) -> Option<u64> {
        u64::try_from(self.unsigned()).ok()
    }

    pub fn signed(self) -> i128 {
        if self.width == 0 || self.width >= Self::NARROW {
            return self.bits.lo as i128;
        }
        let shift = Self::NARROW - self.width;
        ((self.bits.lo << shift) as i128) >> shift
    }

    fn sext_wide(self) -> Wide {
        if self.is_negative() { self.bits.or(Self::mask(self.width).not()) } else { self.bits }
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        self.bits.is_zero()
    }

    #[inline]
    pub fn is_one(self) -> bool {
        self.bits == Wide::ONE
    }

    #[inline]
    pub fn is_all_ones(self) -> bool {
        self.bits == Self::mask(self.width)
    }

    #[inline]
    pub fn is_negative(self) -> bool {
        self.width > 0 && self.bits.bit(self.width - 1)
    }

    #[inline]
    pub fn signed_min(width: u32) -> Self {
        Self::of(width, Wide::ONE.shl(width - 1))
    }

    #[inline]
    pub fn signed_max(width: u32) -> Self {
        Self::of(width, Wide::ONE.shl(width - 1).sub(Wide::ONE))
    }

    #[inline]
    pub fn is_signed_min(self) -> bool {
        self == Self::signed_min(self.width)
    }

    #[inline]
    pub fn sext(self, width: u32) -> Self {
        Self::of(width, self.sext_wide())
    }

    #[inline]
    pub fn zext(self, width: u32) -> Self {
        Self::of(width, self.bits)
    }

    #[inline]
    pub fn trunc(self, width: u32) -> Self {
        Self::of(width, self.bits)
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::of(self.width, self.bits.add(o.bits))
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::of(self.width, self.bits.sub(o.bits))
    }

    #[inline]
    pub fn mul(self, o: Self) -> Self {
        Self::of(self.width, self.bits.mul(o.bits))
    }

    #[inline]
    pub fn neg(self) -> Self {
        Self::zero(self.width).sub(self)
    }

    #[inline]
    pub fn not(self) -> Self {
        Self::of(self.width, self.bits.not())
    }

    #[inline]
    pub fn and(self, o: Self) -> Self {
        Self::of(self.width, self.bits.and(o.bits))
    }

    #[inline]
    pub fn or(self, o: Self) -> Self {
        Self::of(self.width, self.bits.or(o.bits))
    }

    #[inline]
    pub fn xor(self, o: Self) -> Self {
        Self::of(self.width, self.bits.xor(o.bits))
    }

    #[inline]
    pub fn udiv(self, o: Self) -> Option<Self> {
        (!o.is_zero()).then(|| Self::of(self.width, self.bits.divrem(o.bits).0))
    }

    #[inline]
    pub fn urem(self, o: Self) -> Option<Self> {
        (!o.is_zero()).then(|| Self::of(self.width, self.bits.divrem(o.bits).1))
    }

    fn magnitude(self) -> Self {
        if self.is_negative() { self.neg() } else { self }
    }

    pub fn sdiv(self, o: Self) -> Option<Self> {
        if o.is_zero() {
            return None;
        }
        if self.width <= Self::NARROW {
            return Some(Self::new(self.width, self.signed().wrapping_div(o.signed())));
        }
        let q = self.magnitude().udiv(o.magnitude())?;
        Some(if self.is_negative() != o.is_negative() { q.neg() } else { q })
    }

    pub fn srem(self, o: Self) -> Option<Self> {
        if o.is_zero() {
            return None;
        }
        if self.width <= Self::NARROW {
            return Some(Self::new(self.width, self.signed().wrapping_rem(o.signed())));
        }
        let r = self.magnitude().urem(o.magnitude())?;
        Some(if self.is_negative() { r.neg() } else { r })
    }

    #[inline]
    pub fn sdiv_ov(self, o: Self) -> Option<(Self, bool)> {
        let q = self.sdiv(o)?;
        Some((q, self.is_signed_min() && o.is_all_ones()))
    }

    #[inline]
    pub fn shl(self, by: u32) -> Self {
        if by >= self.width { Self::zero(self.width) } else { Self::of(self.width, self.bits.shl(by)) }
    }

    #[inline]
    pub fn lshr(self, by: u32) -> Self {
        if by >= self.width { Self::zero(self.width) } else { Self::of(self.width, self.bits.shr(by)) }
    }

    #[inline]
    pub fn ashr(self, by: u32) -> Self {
        let by = by.min(self.width.saturating_sub(1));
        let shifted = self.sext_wide().shr(by);
        let fill = if self.is_negative() { Wide::mask(2 * Wide::HALF).shl(2 * Wide::HALF - by) } else { Wide::ZERO };
        Self::of(self.width, shifted.or(fill))
    }

    #[inline]
    pub fn scmp(self, o: Self) -> Ordering {
        let flip = |x: Self| x.sext_wide().xor(Wide::ONE.shl(2 * Wide::HALF - 1));
        flip(self).cmp(&flip(o))
    }

    #[inline]
    pub fn ucmp(self, o: Self) -> Ordering {
        self.bits.cmp(&o.bits)
    }

    #[inline]
    pub fn sadd_ov(self, o: Self) -> (Self, bool) {
        let r = self.add(o);
        (r, self.is_negative() == o.is_negative() && r.is_negative() != self.is_negative())
    }

    #[inline]
    pub fn uadd_ov(self, o: Self) -> (Self, bool) {
        let r = self.add(o);
        (r, r.bits < self.bits)
    }

    #[inline]
    pub fn ssub_ov(self, o: Self) -> (Self, bool) {
        let r = self.sub(o);
        (r, self.is_negative() != o.is_negative() && r.is_negative() != self.is_negative())
    }

    #[inline]
    pub fn usub_ov(self, o: Self) -> (Self, bool) {
        (self.sub(o), o.bits > self.bits)
    }

    fn product_exceeds(a: Wide, b: Wide, bits: u32) -> bool {
        if a.is_zero() || b.is_zero() {
            return false;
        }
        let p = a.mul(b);
        p.divrem(a).0 != b || p > Wide::mask(bits)
    }

    pub fn smul_ov(self, o: Self) -> (Self, bool) {
        let r = self.mul(o);
        if self.width <= Self::NARROW {
            let ov = match self.signed().checked_mul(o.signed()) {
                Some(full) => Self::new(self.width, full).signed() != full,
                None => true,
            };
            return (r, ov);
        }
        let (a, b) = (self.magnitude().bits, o.magnitude().bits);
        let negative = self.is_negative() != o.is_negative();
        let limit = if negative { self.width } else { self.width - 1 };
        let ov = Self::product_exceeds(a, b, limit) && !(negative && a.mul(b) == Wide::ONE.shl(self.width - 1));
        (r, ov)
    }

    pub fn umul_ov(self, o: Self) -> (Self, bool) {
        (self.mul(o), Self::product_exceeds(self.bits, o.bits, self.width))
    }

    #[inline]
    pub fn count_leading_zeros(self) -> u32 {
        if self.bits.is_zero() { self.width } else { self.width - (2 * Wide::HALF - self.bits.leading_zeros()) }
    }

    #[inline]
    pub fn count_trailing_zeros(self) -> u32 {
        if self.bits.is_zero() { self.width } else { self.bits.trailing_zeros() }
    }

    #[inline]
    pub fn popcount(self) -> u32 {
        self.bits.count_ones()
    }

    #[inline]
    pub fn is_power_of_two(self) -> bool {
        self.popcount() == 1
    }

    #[inline]
    pub fn log2(self) -> u32 {
        2 * Wide::HALF - 1 - self.bits.leading_zeros()
    }

    pub(crate) fn to_decimal(self, signed: bool) -> String {
        const TEN: Wide = Wide { lo: 10, hi: 0 };
        let negative = signed && self.is_negative();
        let mut v = if negative { self.neg().bits } else { self.bits };
        if negative && v == Wide::ONE.shl(self.width - 1) && self.width == 2 * Wide::HALF {
            v = self.bits;
        }
        let mut digits = Vec::new();
        loop {
            let (q, r) = v.divrem(TEN);
            digits.push(b'0' + r.lo as u8);
            v = q;
            if v.is_zero() {
                break;
            }
        }
        if negative {
            digits.push(b'-');
        }
        digits.reverse();
        String::from_utf8(digits).expect("ascii digits")
    }

    pub(crate) fn parse_decimal(width: u32, lit: &str) -> Option<Self> {
        const TEN: Wide = Wide { lo: 10, hi: 0 };
        let (negative, digits) = match lit.strip_prefix('-') {
            Some(d) => (true, d),
            None => (false, lit.strip_prefix('+').unwrap_or(lit)),
        };
        if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let v = digits.bytes().fold(Wide::ZERO, |acc, c| acc.mul(TEN).add(Wide::of(u128::from(c - b'0'))));
        let x = Self::of(width, v);
        Some(if negative { x.neg() } else { x })
    }

    pub(crate) fn parse_hex(width: u32, digits: &str) -> Option<Self> {
        const NIBBLE: u32 = 4;
        let v = digits.chars().try_fold(Wide::ZERO, |acc, c| Some(acc.shl(NIBBLE).or(Wide::of(u128::from(c.to_digit(16)?)))))?;
        Some(Self::of(width, v))
    }
}

/// 与属性互转
impl ApInt {
    /// 整数属性 `a` 按类型 `ty`（整数 / `index`，位宽取自它）读出的值；`a` 不是整数、`ty` 不是整数类型时为 `None`
    pub fn of_attr(ctx: &Context, a: Attr, ty: Ty) -> Option<Self> {
        let (w, _) = Shaped::int_width_of(ty, ctx)?;
        Self::of_data(ctx.attr_data(a), w)
    }

    /// 按属性自带的类型读出的值（`5 : i32` 按 `i32`，`true` / `false` 按 `i1`）；没有自带的类型为 `None`
    pub fn own(ctx: &Context, a: Attr) -> Option<Self> {
        Self::of_attr(ctx, a, ctx.attr_data(a).own_type()?)
    }

    /// 稠密数组（`array<i32: 1, 2>`）各元素按元素类型读出的值；不是稠密数组、元素不是整数为 `None`
    pub fn list(ctx: &Context, a: Attr) -> Option<Vec<Self>> {
        let AttrData::DenseArray { elem, values } = ctx.attr_data(a) else { return None };
        let (w, _) = Shaped::int_width_of(*elem, ctx)?;
        Some(values.iter().map(|&v| Self::new(w, i128::from(v))).collect())
    }

    /// 类型为 `ty` 的整数常量属性（`i1` 为 `true` / `false`）
    #[inline]
    pub fn attr(self, ctx: &Context, ty: Ty) -> Attr {
        Scalar::Int(self).into_attr(ctx, ty)
    }

    /// 整数内容截成 `w` 位；不是整数为 `None`
    pub(crate) fn of_data(a: &AttrData, w: u32) -> Option<Self> {
        match a {
            AttrData::Bool(b) => Some(Self::new(w, i128::from(*b))),
            AttrData::Int { value, .. } => Some(Self::new(w, i128::from(*value))),
            AttrData::WideInt { words, .. } => Some(Self::of(w, Wide::of_words(words))),
            _ => None,
        }
    }

    /// 类型为 `ty` 的整数内容：无符号类型存无符号值，其余存有符号值
    pub(crate) fn to_data(self, ctx: &Context, ty: Ty) -> AttrData {
        let (w, sign) = Shaped::int_width_of(ty, ctx).unwrap_or((Self::NARROW, Signedness::Signless));
        let unsigned = sign == Signedness::Unsigned;
        if w <= Self::NARROW && !unsigned {
            return AttrData::int(self.signed(), Some(ty));
        }
        let bits = if w <= Self::NARROW { Wide::of(self.bits.lo) } else if unsigned { self.bits } else { self.sext_wide() };
        // 256 位之上再放一个符号字，然后去掉多余的符号字
        let sign = |negative: bool| if negative { u64::MAX } else { 0 };
        let mut words = bits.words().to_vec();
        words.push(sign(!unsigned && self.is_negative()));
        while words.len() > 2 && words[words.len() - 1] == sign(words[words.len() - 2] >> 63 == 1) {
            words.pop();
        }
        if let [lo, hi] = words[..] {
            return AttrData::int((u128::from(hi) << 64 | u128::from(lo)) as i128, Some(ty));
        }
        AttrData::WideInt { words: words.into(), ty: Some(ty) }
    }

    /// 放得进 `i128` 的整数内容的值（`true` / `false` 不算）
    pub(crate) fn wide_value(a: &AttrData) -> Option<i128> {
        match a {
            AttrData::Int { value, .. } => Some(i128::from(*value)),
            AttrData::WideInt { words, .. } => match words[..] {
                [lo, hi] => Some((u128::from(hi) << 64 | u128::from(lo)) as i128),
                _ => None,
            },
            _ => None,
        }
    }

    /// 整数内容的十进制写法，不带类型；不是 [`AttrData::Int`] / [`AttrData::WideInt`] 为 `None`
    pub(crate) fn text(ctx: &Context, a: &AttrData) -> Option<String> {
        if let Some(v) = Self::wide_value(a) {
            let unsigned = a.own_type().and_then(|t| Shaped::int_width_of(t, ctx)).is_some_and(|(_, s)| s == Signedness::Unsigned);
            // 无符号类型的 128 位值按位存进来时也写成无符号数
            return Some(if unsigned && i64::try_from(v).is_err() { format!("{}", v as u128) } else { format!("{v}") });
        }
        let AttrData::WideInt { words, .. } = a else { return None };
        let negative = words.last().is_some_and(|w| w >> 63 == 1);
        Some(Self { width: 2 * Wide::HALF, bits: Wide::of_words(words) }.to_decimal(negative))
    }
}

/// 任意长的无符号数，低位在前
#[derive(Debug, Clone, PartialEq, Eq)]
struct BigUint(Vec<u32>);

impl BigUint {
    fn from_u128(mut v: u128) -> Self {
        let mut out = Vec::new();
        while v != 0 {
            out.push(v as u32);
            v >>= 32;
        }
        Self(out)
    }

    #[inline]
    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    #[inline]
    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn bits(&self) -> u32 {
        match self.0.last() {
            None => 0,
            Some(top) => (self.0.len() as u32 - 1) * 32 + (32 - top.leading_zeros()),
        }
    }

    fn mul(&self, o: &Self) -> Self {
        let mut out = vec![0u32; self.0.len() + o.0.len()];
        for (i, a) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, b) in o.0.iter().enumerate() {
                let v = out[i + j] as u64 + *a as u64 * *b as u64 + carry;
                out[i + j] = v as u32;
                carry = v >> 32;
            }
            let mut k = i + o.0.len();
            while carry != 0 {
                let v = out[k] as u64 + carry;
                out[k] = v as u32;
                carry = v >> 32;
                k += 1;
            }
        }
        let mut r = Self(out);
        r.trim();
        r
    }

    fn shl(&mut self, by: u32) {
        let (words, bits) = ((by / 32) as usize, by % 32);
        if bits > 0 {
            let mut carry = 0u32;
            for d in &mut self.0 {
                let v = (*d << bits) | carry;
                carry = *d >> (32 - bits);
                *d = v;
            }
            if carry != 0 {
                self.0.push(carry);
            }
        }
        if words > 0 && !self.is_zero() {
            let mut v = vec![0u32; words];
            v.extend_from_slice(&self.0);
            self.0 = v;
        }
    }

    fn divrem_small(&mut self, d: u32) -> u32 {
        let mut rem = 0u64;
        for x in self.0.iter_mut().rev() {
            let v = (rem << 32) | *x as u64;
            *x = (v / d as u64) as u32;
            rem = v % d as u64;
        }
        self.trim();
        rem as u32
    }

    fn pow(base: u32, mut e: u32) -> Self {
        let mut out = Self::from_u128(1);
        let mut b = Self::from_u128(base as u128);
        while e > 0 {
            if e & 1 == 1 {
                out = out.mul(&b);
            }
            e >>= 1;
            if e > 0 {
                b = b.mul(&b);
            }
        }
        out
    }

    fn div(&self, d: &Self) -> Self {
        if d.0.len() == 1 {
            let mut q = self.clone();
            q.divrem_small(d.0[0]);
            return q;
        }
        let mut q = Self(Vec::new());
        let mut r = Self(Vec::new());
        for i in (0..self.bits()).rev() {
            r.shl(1);
            if (self.0[(i / 32) as usize] >> (i % 32)) & 1 == 1 {
                if r.0.is_empty() {
                    r.0.push(1);
                } else {
                    r.0[0] |= 1;
                }
            }
            if r.cmp_big(d) != Ordering::Less {
                r.sub_assign(d);
                q.set_bit(i);
            }
        }
        q.trim();
        q
    }

    fn set_bit(&mut self, i: u32) {
        let w = (i / 32) as usize;
        if self.0.len() <= w {
            self.0.resize(w + 1, 0);
        }
        self.0[w] |= 1 << (i % 32);
    }

    #[inline]
    fn cmp_big(&self, o: &Self) -> Ordering {
        self.0.len().cmp(&o.0.len()).then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }

    fn sub_assign(&mut self, o: &Self) {
        let mut borrow = 0i64;
        for i in 0..self.0.len() {
            let v = self.0[i] as i64 - o.0.get(i).copied().unwrap_or(0) as i64 - borrow;
            borrow = i64::from(v < 0);
            self.0[i] = (v + (borrow << 32)) as u32;
        }
        self.trim();
    }

    fn trailing_zeros(&self) -> u32 {
        let mut n = 0;
        for d in &self.0 {
            if *d == 0 {
                n += 32;
            } else {
                return n + d.trailing_zeros();
            }
        }
        n
    }

    fn shr(&mut self, by: u32) {
        let (words, bits) = ((by / 32) as usize, by % 32);
        self.0.drain(..words.min(self.0.len()));
        if bits > 0 {
            let mut carry = 0u32;
            for d in self.0.iter_mut().rev() {
                let v = (*d >> bits) | carry;
                carry = *d << (32 - bits);
                *d = v;
            }
        }
        self.trim();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    exp: u32,
    mant: u32,
    nan_only: bool,
    /// 指数的偏移
    bias: i32,
    /// 有符号位（只有 `f8E8M0FNU` 没有）
    signed: bool,
    /// 特殊编码怎么读
    mode: Mode,
}

/// 浮点格式里不是普通数的编码（同 LLVM APFloat 的语义）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// 最大指数处是无穷与 NaN（`nan_only`：只有全一是 NaN，没有无穷）
    Ieee,
    /// `*FNUZ`：只有符号位为一的编码是 NaN；没有无穷、没有负零
    Fnuz,
    /// `f4E2M1FN`、`f6E*FN`：每个编码都是有限数
    Finite,
    /// `f8E8M0FNU`：都是二的幂，全一是 NaN，没有零
    E8M0,
}

impl Layout {
    fn of(kind: FloatKind) -> Option<Self> {
        Some(match kind {
            FloatKind::F16 => Self::ieee(5, 10),
            FloatKind::BF16 => Self::ieee(8, 7),
            FloatKind::TF32 => Self::ieee(8, 10),
            FloatKind::F32 => Self::ieee(8, 23),
            FloatKind::F64 => Self::ieee(11, 52),
            FloatKind::F8E5M2 => Self::ieee(5, 2),
            FloatKind::F8E4M3 => Self::ieee(4, 3),
            FloatKind::F8E3M4 => Self::ieee(3, 4),
            FloatKind::F8E4M3FN => Self { nan_only: true, ..Self::ieee(4, 3) },
            FloatKind::F8E5M2FNUZ => Self { bias: 16, mode: Mode::Fnuz, ..Self::ieee(5, 2) },
            FloatKind::F8E4M3FNUZ => Self { bias: 8, mode: Mode::Fnuz, ..Self::ieee(4, 3) },
            FloatKind::F8E4M3B11FNUZ => Self { bias: 11, mode: Mode::Fnuz, ..Self::ieee(4, 3) },
            FloatKind::F6E3M2FN => Self { mode: Mode::Finite, ..Self::ieee(3, 2) },
            FloatKind::F6E2M3FN => Self { mode: Mode::Finite, ..Self::ieee(2, 3) },
            FloatKind::F4E2M1FN => Self { mode: Mode::Finite, ..Self::ieee(2, 1) },
            FloatKind::F8E8M0FNU => Self { signed: false, mode: Mode::E8M0, ..Self::ieee(8, 0) },
            _ => return None,
        })
    }

    #[inline]
    const fn ieee(exp: u32, mant: u32) -> Self {
        Self { exp, mant, nan_only: false, bias: (1 << (exp - 1)) - 1, signed: true, mode: Mode::Ieee }
    }

    /// NaN 的编码（只有有限数的格式为 `None`）
    fn nan_bits(self) -> Option<u64> {
        match self.mode {
            Mode::Ieee if self.nan_only => Some(self.all_ones()),
            Mode::Ieee => Some((((1u64 << self.exp) - 1) << self.mant) | (1 << (self.mant - 1))),
            Mode::Fnuz => Some(1 << (self.exp + self.mant)),
            Mode::Finite => None,
            Mode::E8M0 => Some(self.all_ones()),
        }
    }

    /// 非 IEEE 格式里最接近 `x` 的编码，一样近时取偶
    fn round_by_search(self, x: f64) -> u64 {
        if x.is_nan() || (x.is_infinite() && self.mode != Mode::Finite) {
            return self.nan_bits().unwrap_or(0);
        }
        let mut best: Option<(u64, f64)> = None;
        for bits in 0..(1u64 << self.width()) {
            let v = self.to_f64(bits);
            if v.is_nan() || (v == 0.0 && v.is_sign_negative() != x.is_sign_negative() && self.mode != Mode::Fnuz) {
                continue;
            }
            let d = (v - x).abs();
            let better = match best {
                None => true,
                Some((b, bd)) => d < bd || (d == bd && bits & 1 == 0 && b & 1 == 1),
            };
            if better {
                best = Some((bits, d));
            }
        }
        best.map_or(0, |(b, _)| b)
    }

    #[inline]
    fn all_ones(self) -> u64 {
        (1u64 << (self.exp + self.mant)) - 1
    }

    #[inline]
    fn bias(self) -> i32 {
        self.bias
    }

    #[inline]
    fn width(self) -> u32 {
        u32::from(self.signed) + self.exp + self.mant
    }

    #[inline]
    fn precision(self) -> u32 {
        self.mant + 1
    }

    fn round(self, x: f64) -> u64 {
        if self.mode != Mode::Ieee {
            return self.round_by_search(x);
        }
        let b = x.to_bits();
        let top = (b >> 63) << (self.exp + self.mant);
        let emax = (1u64 << self.exp) - 1;
        if self.nan_only && (x.is_nan() || x.is_infinite()) {
            return top | self.all_ones();
        }
        if x.is_nan() {
            let payload = (b & ((1 << 52) - 1)) >> (52 - self.mant);
            return top | (emax << self.mant) | payload | (1 << (self.mant - 1));
        }
        if x.is_infinite() {
            return top | (emax << self.mant);
        }
        if x == 0.0 {
            return top;
        }
        let raw_e = ((b >> 52) & 0x7ff) as i32;
        let (mut m, mut e2) = if raw_e == 0 { (b & ((1 << 52) - 1), -1074) } else { ((b & ((1 << 52) - 1)) | (1 << 52), raw_e - 1075) };
        while m < (1 << 52) {
            m <<= 1;
            e2 -= 1;
        }
        let mut ue = e2 + 52;
        let min_e = 1 - self.bias();
        let subnormal = ue < min_e;
        let shift = 52 - self.mant as i32 + if subnormal { min_e - ue } else { 0 };
        if shift > 60 {
            return top;
        }
        let (m, shift) = (m as u128, shift as u32);
        let mut r = m >> shift;
        let rest = m & ((1u128 << shift) - 1);
        let half = 1u128 << (shift - 1);
        if rest > half || (rest == half && r & 1 == 1) {
            r += 1;
        }
        if subnormal {
            return top | r as u64;
        }
        if r == 1 << (self.mant + 1) {
            r >>= 1;
            ue += 1;
        }
        let biased = (ue + self.bias()) as u64;
        let mant = r as u64 & ((1 << self.mant) - 1);
        if self.nan_only {
            if biased > emax || (biased == emax && mant == (1 << self.mant) - 1) {
                return top | self.all_ones();
            }
            return top | (biased << self.mant) | mant;
        }
        if biased >= emax {
            return top | (emax << self.mant);
        }
        top | (biased << self.mant) | mant
    }

    fn to_f64(self, bits: u64) -> f64 {
        let sign = if self.signed { (bits >> (self.exp + self.mant)) & 1 } else { 0 };
        let e = ((bits >> self.mant) & ((1 << self.exp) - 1)) as i32;
        let m = bits & ((1 << self.mant) - 1);
        let emax = (1i32 << self.exp) - 1;
        // 最大指数处不是普通数：只有全一是 NaN 的格式例外
        let special = self.mode == Mode::Ieee && e == emax;
        let mag = if self.mode == Mode::E8M0 {
            if e == emax { f64::NAN } else { Layout::exp2(e - self.bias()) }
        } else if self.mode == Mode::Fnuz && bits == 1 << (self.exp + self.mant) {
            return f64::NAN;
        } else if special && self.nan_only && m == (1 << self.mant) - 1 {
            f64::NAN
        } else if special && !self.nan_only {
            if m == 0 { f64::INFINITY } else { f64::from_bits(0x7ff8_0000_0000_0000 | (m << (52 - self.mant))) }
        } else if e == 0 {
            m as f64 * Layout::exp2(1 - self.bias() - self.mant as i32)
        } else {
            (m | (1 << self.mant)) as f64 * Layout::exp2(e - self.bias() - self.mant as i32)
        };
        if sign == 1 { -mag } else { mag }
    }
}

impl Layout {
    fn exp2(e: i32) -> f64 {
        if e >= -1022 {
            f64::from_bits(((e + 1023) as u64) << 52)
        } else {
            f64::from_bits(1u64 << (52 + e + 1022))
        }
    }
}

/// 不超过 64 位的浮点数，按位存
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApFloat {
    pub kind: FloatKind,
    pub bits: u64,
}

impl ApFloat {
    #[inline]
    fn layout(self) -> Layout {
        Layout::of(self.kind).expect("unsupported float format")
    }

    #[inline]
    pub fn supported(kind: FloatKind) -> bool {
        Layout::of(kind).is_some()
    }

    #[inline]
    pub fn from_f64(kind: FloatKind, x: f64) -> Option<Self> {
        let l = Layout::of(kind)?;
        Some(Self { kind, bits: if kind == FloatKind::F64 { x.to_bits() } else { l.round(x) } })
    }

    #[inline]
    pub fn from_bits(kind: FloatKind, bits: u64) -> Option<Self> {
        Layout::of(kind).map(|l| Self { kind, bits: bits & ((1u128 << l.width()) - 1) as u64 })
    }

    pub fn parse(kind: FloatKind, lit: &str) -> Option<Self> {
        if let Some(hex) = lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
            return Self::from_bits(kind, u64::from_str_radix(hex, 16).ok()?);
        }
        if kind == FloatKind::F32 {
            return Some(Self { kind, bits: lit.parse::<f32>().ok()?.to_bits() as u64 });
        }
        Self::from_f64(kind, lit.parse::<f64>().ok()?)
    }

    #[inline]
    pub fn to_f64(self) -> f64 {
        if self.kind == FloatKind::F64 { f64::from_bits(self.bits) } else { self.layout().to_f64(self.bits) }
    }

    #[inline]
    pub fn is_nan(self) -> bool {
        self.to_f64().is_nan()
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        self.to_f64() == 0.0
    }

    #[inline]
    pub fn is_negative(self) -> bool {
        self.layout().signed && (self.bits >> (self.layout().width() - 1)) & 1 == 1
    }

    #[inline]
    pub fn is_inf(self) -> bool {
        self.to_f64().is_infinite()
    }

    #[inline]
    pub fn largest(kind: FloatKind, negative: bool) -> Self {
        let l = Layout::of(kind).expect("unsupported float format");
        if l.mode != Mode::Ieee {
            // 非 IEEE 格式（fp8 的 FNUZ / FN、fp6、fp4）至多 8 位：逐个编码找绝对值最大的有限值
            let n = 1u64 << (l.exp + l.mant + u32::from(l.signed));
            let best = (0..n).filter(|&b| l.to_f64(b).is_finite() && (l.to_f64(b) < 0.0) == negative).max_by(|&a, &b| l.to_f64(a).abs().total_cmp(&l.to_f64(b).abs()));
            return Self { kind, bits: best.unwrap_or(0) };
        }
        let magnitude = if l.nan_only { l.all_ones() - 1 } else { (((1u64 << l.exp) - 2) << l.mant) | ((1u64 << l.mant) - 1) };
        Self { kind, bits: magnitude | (u64::from(negative) << (l.exp + l.mant)) }
    }

    #[inline]
    pub fn nan(kind: FloatKind) -> Self {
        Self { kind, bits: Layout::of(kind).expect("unsupported float format").nan_bits().unwrap_or(0) }
    }

    #[inline]
    pub fn quieted(self) -> Self {
        let l = self.layout();
        if l.nan_only || l.mode != Mode::Ieee {
            return self;
        }
        Self { kind: self.kind, bits: self.bits | (1 << (l.mant - 1)) }
    }

    fn binary(self, o: Self, f32_op: fn(f32, f32) -> f32, f64_op: fn(f64, f64) -> f64) -> Self {
        if self.is_nan() {
            return self.quieted();
        }
        if o.is_nan() {
            return o.quieted();
        }
        let r = if self.kind == FloatKind::F64 {
            Self { kind: self.kind, bits: f64_op(self.to_f64(), o.to_f64()).to_bits() }
        } else {
            let v = f32_op(self.to_f64() as f32, o.to_f64() as f32);
            Self::from_f64(self.kind, v as f64).expect("supported")
        };
        if r.is_nan() { Self::nan(self.kind) } else { r }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        self.binary(o, |a, b| a + b, |a, b| a + b)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        self.binary(o, |a, b| a - b, |a, b| a - b)
    }

    #[inline]
    pub fn mul(self, o: Self) -> Self {
        self.binary(o, |a, b| a * b, |a, b| a * b)
    }

    #[inline]
    pub fn div(self, o: Self) -> Self {
        self.binary(o, |a, b| a / b, |a, b| a / b)
    }

    #[inline]
    pub fn neg(self) -> Self {
        let l = self.layout();
        if !l.signed || (l.mode == Mode::Fnuz && (self.is_zero() || self.is_nan())) {
            return self;
        }
        Self { kind: self.kind, bits: self.bits ^ (1 << (self.layout().width() - 1)) }
    }

    #[inline]
    pub fn convert(self, kind: FloatKind) -> Option<Self> {
        Self::from_f64(kind, self.to_f64())
    }

    #[inline]
    pub fn compare(self, o: Self) -> Option<Ordering> {
        self.to_f64().partial_cmp(&o.to_f64())
    }

    fn decompose(self) -> (u128, i32) {
        let l = self.layout();
        let e = ((self.bits >> l.mant) & ((1 << l.exp) - 1)) as i32;
        let m = (self.bits & ((1 << l.mant) - 1)) as u128;
        if l.mode == Mode::E8M0 {
            return (1, e - l.bias());
        }
        if e == 0 { (m, 1 - l.bias() - l.mant as i32) } else { (m | (1 << l.mant), e - l.bias() - l.mant as i32) }
    }

    fn to_string_with(self, precision: u32, max_padding: u32, truncate_zero: bool) -> String {
        let mut out = String::new();
        if self.is_inf() {
            out.push_str(if self.is_negative() { "-Inf" } else { "+Inf" });
            return out;
        }
        if self.is_nan() {
            out.push_str("NaN");
            return out;
        }
        if self.is_zero() {
            if self.is_negative() {
                out.push('-');
            }
            if max_padding == 0 {
                if truncate_zero {
                    out.push_str("0.0E+0");
                } else {
                    out.push_str("0.0");
                    for _ in 1..precision.max(1) {
                        out.push('0');
                    }
                    out.push_str("e+00");
                }
            } else {
                out.push('0');
            }
            return out;
        }
        let (sig, exp) = self.decompose();
        Self::to_string_impl(&mut out, self.is_negative(), exp, sig, self.layout().precision(), precision, max_padding, truncate_zero);
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn to_string_impl(out: &mut String, neg: bool, mut exp: i32, sig: u128, sem_precision: u32, mut precision: u32, max_padding: u32, truncate_zero: bool) {
        if neg {
            out.push('-');
        }
        if precision == 0 {
            precision = 2 + sem_precision * 59 / 196;
        }
        let mut s = BigUint::from_u128(sig);
        let tz = s.trailing_zeros();
        exp += tz as i32;
        s.shr(tz);
        if exp > 0 {
            s.shl(exp as u32);
            exp = 0;
        } else if exp < 0 {
            s = s.mul(&BigUint::pow(5, (-exp) as u32));
        }
        let bits = s.bits();
        let required = (precision * 196 + 58) / 59;
        if bits > required {
            let removable = (bits - required) * 59 / 196;
            if removable > 0 {
                exp += removable as i32;
                s = s.div(&BigUint::pow(10, removable));
            }
        }
        let mut buf: Vec<u8> = Vec::new();
        let mut trail = true;
        while !s.is_zero() {
            let d = s.divrem_small(10) as u8;
            if trail && d == 0 {
                exp += 1;
            } else {
                buf.push(b'0' + d);
                trail = false;
            }
        }
        let n = buf.len();
        if n > precision as usize {
            let mut first = n - precision as usize;
            if buf[first - 1] < b'5' {
                while first < n && buf[first] == b'0' {
                    first += 1;
                }
                exp += first as i32;
                buf.drain(..first);
            } else {
                let mut i = first;
                while i < n {
                    if buf[i] == b'9' {
                        first += 1;
                        i += 1;
                    } else {
                        buf[i] += 1;
                        break;
                    }
                }
                if first == n {
                    exp += first as i32;
                    buf = vec![b'1'];
                } else {
                    exp += first as i32;
                    buf.drain(..first);
                }
            }
        }
        let n = buf.len();
        let scientific = if max_padding == 0 {
            true
        } else if exp >= 0 {
            exp as u32 > max_padding || n as u32 + exp as u32 > precision
        } else {
            let msd = exp + n as i32 - 1;
            msd < 0 && (-msd) as u32 > max_padding
        };
        let digit = |i: usize| buf[n - 1 - i] as char;
        if scientific {
            exp += n as i32 - 1;
            out.push(digit(0));
            out.push('.');
            if n == 1 && truncate_zero {
                out.push('0');
            } else {
                (1..n).for_each(|i| out.push(digit(i)));
            }
            if !truncate_zero && precision as usize > n - 1 {
                (0..precision as usize - n + 1).for_each(|_| out.push('0'));
            }
            out.push(if truncate_zero { 'E' } else { 'e' });
            out.push(if exp >= 0 { '+' } else { '-' });
            let e = exp.unsigned_abs();
            let digits = format!("{e}");
            if !truncate_zero && digits.len() < 2 {
                out.push('0');
            }
            out.push_str(&digits);
            return;
        }
        if exp >= 0 {
            (0..n).for_each(|i| out.push(digit(i)));
            (0..exp).for_each(|_| out.push('0'));
            return;
        }
        let whole = exp + n as i32;
        let mut i = 0;
        if whole > 0 {
            while i < whole as usize {
                out.push(digit(i));
                i += 1;
            }
            out.push('.');
        } else {
            out.push_str("0.");
            (1..1 + (-whole) as usize).for_each(|_| out.push('0'));
        }
        while i < n {
            out.push(digit(i));
            i += 1;
        }
    }

    /// 写法：6 位有效数字能还原时用它，否则写全精度，再不行写十六进制位型
    pub(crate) fn print(self) -> String {
        if !self.is_inf() && !self.is_nan() {
            let s = self.to_string_with(6, 0, false);
            if Self::parse(self.kind, &s).is_some_and(|b| b.bits == self.bits) {
                return s;
            }
            let s = self.to_string_with(0, 3, true);
            if s.contains('.') {
                return s;
            }
        }
        format!("0x{:X}", self.bits)
    }
}

/// 与属性互转
impl ApFloat {
    /// 数值属性 `a` 按浮点类型 `ty` 读出的值（整数按数值换成浮点，别的浮点格式舍入过来）；读不出为 `None`
    pub fn of_attr(ctx: &Context, a: Attr, ty: Ty) -> Option<Self> {
        let TypeData::Float(kind) = *ctx.ty_data(ty) else { return None };
        match ctx.attr_data(a) {
            &AttrData::Float { kind: k, bits, .. } if !WideFloat::wide(k) => {
                let f = Self { kind: k, bits: bits[0] };
                if k == kind { Some(f) } else { Self::from_f64(kind, f.to_f64()) }
            }
            &AttrData::Float { kind: k, bits, .. } => Self::from_f64(kind, WideFloat::from_bits(k, WideFloat::join(bits))?.value),
            d => Self::from_f64(kind, ApInt::wide_value(d)? as f64),
        }
    }

    /// 稠密数组各元素按元素类型读出的浮点值；不是稠密数组、元素不是浮点为 `None`
    pub fn list(ctx: &Context, a: Attr) -> Option<Vec<Self>> {
        let AttrData::DenseArray { elem, values } = ctx.attr_data(a) else { return None };
        let TypeData::Float(kind) = *ctx.ty_data(*elem) else { return None };
        Some(values.iter().map(|&v| Self { kind, bits: v as u64 }).collect())
    }

    /// 类型为 `ty` 的浮点常量属性
    #[inline]
    pub fn attr(self, ctx: &Context, ty: Ty) -> Attr {
        Scalar::Float(self).into_attr(ctx, ty)
    }

    /// 格式为 `kind`、位型为 `bits` 的浮点内容的写法，不带类型
    pub(crate) fn text(kind: FloatKind, bits: [u64; 2]) -> String {
        if !WideFloat::wide(kind) {
            return Self { kind, bits: bits[0] }.print();
        }
        let bits = WideFloat::join(bits);
        match WideFloat::from_bits(kind, bits) {
            Some(x) if x.bits() == bits => x.print(),
            // 不能由 `f64` 还原的写位型
            _ => {
                let digits = (kind.bits() / 4) as usize;
                format!("0x{bits:0digits$X}")
            }
        }
    }
}

impl Const {
    /// 整数列表：`[1, 2]`（放得进 `i64` 的整数属性的数组）或稠密数组 `array<i64: 1, 2>`（`i1` 的 `true` 为 1）；
    /// 任一元素读不出时整体为 `None`
    pub fn ints_of(ctx: &Context, a: Attr) -> Option<Vec<i64>> {
        match ctx.attr_data(a) {
            AttrData::Array(xs) => xs.iter().map(|&x| ctx.attr_data(x).as_i64()).collect(),
            AttrData::DenseArray { elem, values } => Shaped::int_width_of(*elem, ctx).map(|_| values.to_vec()),
            _ => None,
        }
    }
}

/// `f80` / `f128` 的数，值存成 `f64`
#[derive(Debug, Clone, Copy)]
pub struct WideFloat {
    pub kind: FloatKind,
    pub value: f64,
}

impl PartialEq for WideFloat {
    fn eq(&self, o: &Self) -> bool {
        self.kind == o.kind && self.value.to_bits() == o.value.to_bits()
    }
}

impl Eq for WideFloat {}

impl WideFloat {
    const EXP: u32 = 15;
    const BIAS: i32 = (1 << (Self::EXP - 1)) - 1;
    const F80_FRACTION: u32 = 63;
    const F128_FRACTION: u32 = 112;
    const F64_FRACTION: u32 = 52;
    const F64_BIAS: i32 = 1023;
    const F80_PRECISION: u32 = 64;
    const F128_PRECISION: u32 = 113;

    /// `kind` 是 `f80` / `f128`
    #[inline]
    pub fn wide(kind: FloatKind) -> bool {
        matches!(kind, FloatKind::F80 | FloatKind::F128)
    }

    /// 位型：低 64 位在前
    pub(crate) fn join(bits: [u64; 2]) -> u128 {
        u128::from(bits[1]) << 64 | u128::from(bits[0])
    }

    pub(crate) fn of(kind: FloatKind, x: f64) -> Option<Self> {
        (Self::wide(kind) && !x.is_nan()).then_some(Self { kind, value: x })
    }

    pub(crate) fn bits(self) -> u128 {
        let b = self.value.to_bits();
        let sign = u128::from(b >> 63);
        let raw_e = ((b >> Self::F64_FRACTION) & 0x7ff) as i32;
        let frac = u128::from(b & ((1u64 << Self::F64_FRACTION) - 1));
        let (fraction, f80) = match self.kind {
            FloatKind::F80 => (Self::F80_FRACTION, true),
            _ => (Self::F128_FRACTION, false),
        };
        let top = sign << (Self::EXP + fraction + u32::from(f80));
        let emax = (1u128 << Self::EXP) - 1;
        let (e, m) = if raw_e == 0x7ff {
            (emax, if f80 { 1u128 << Self::F80_FRACTION } else { 0 })
        } else if raw_e == 0 && frac == 0 {
            (0, 0)
        } else {
            let (mut m, mut e) = if raw_e == 0 { (frac, 1 - Self::F64_BIAS) } else { (frac | (1 << Self::F64_FRACTION), raw_e - Self::F64_BIAS) };
            while m >> Self::F64_FRACTION == 0 {
                m <<= 1;
                e -= 1;
            }
            let m = m << (fraction - Self::F64_FRACTION);
            let m = if f80 { m } else { m & ((1u128 << fraction) - 1) };
            ((e + Self::BIAS) as u128, m)
        };
        top | (e << (fraction + u32::from(f80))) | m
    }

    pub(crate) fn from_bits(kind: FloatKind, bits: u128) -> Option<Self> {
        let f80 = kind == FloatKind::F80;
        let fraction = if f80 { Self::F80_FRACTION } else { Self::F128_FRACTION };
        let stored = fraction + u32::from(f80);
        let sign = (bits >> (Self::EXP + stored)) & 1;
        let e = ((bits >> stored) & ((1 << Self::EXP) - 1)) as i32;
        let m = bits & ((1u128 << stored) - 1);
        let emax = (1i32 << Self::EXP) - 1;
        let mag = if e == emax {
            let payload = if f80 { m & ((1u128 << Self::F80_FRACTION) - 1) } else { m };
            if payload != 0 {
                return None;
            }
            f64::INFINITY
        } else if e == 0 && m == 0 {
            0.0
        } else {
            let (sig, e) = if f80 { (m, if e == 0 { 1 } else { e }) } else if e == 0 { (m, 1) } else { (m | (1u128 << fraction), e) };
            let exp = e - Self::BIAS - fraction as i32;
            let tz = sig.trailing_zeros();
            let (sig, exp) = (sig >> tz, exp + tz as i32);
            if sig >> (Self::F64_FRACTION + 1) != 0 {
                return None;
            }
            let x = sig as f64 * WideFloat::exp2(exp)?;
            if (x / WideFloat::exp2(exp)?) as u128 != sig {
                return None;
            }
            x
        };
        Self::of(kind, if sign == 1 { -mag } else { mag })
    }

    fn exact_decimal(x: f64) -> (String, i32) {
        let b = x.abs().to_bits();
        let raw_e = ((b >> Self::F64_FRACTION) & 0x7ff) as i32;
        let frac = u128::from(b & ((1u64 << Self::F64_FRACTION) - 1));
        let (sig, e) = if raw_e == 0 { (frac, 1 - Self::F64_BIAS - Self::F64_FRACTION as i32) } else { (frac | (1 << Self::F64_FRACTION), raw_e - Self::F64_BIAS - Self::F64_FRACTION as i32) };
        if sig == 0 {
            return (String::from("0"), 0);
        }
        let mut n = BigUint::from_u128(sig);
        let mut exp10 = 0;
        if e >= 0 {
            n.shl(e as u32);
        } else {
            n = n.mul(&BigUint::pow(5, (-e) as u32));
            exp10 = e;
        }
        let mut digits = Vec::new();
        while !n.is_zero() {
            digits.push(b'0' + n.divrem_small(10) as u8);
        }
        let tz = digits.iter().take_while(|d| **d == b'0').count();
        digits.drain(..tz);
        digits.reverse();
        (String::from_utf8(digits).expect("ascii digits"), exp10 + tz as i32)
    }

    fn literal_decimal(lit: &str) -> Option<(bool, String, i32)> {
        let (neg, lit) = match lit.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, lit.strip_prefix('+').unwrap_or(lit)),
        };
        let (mant, exp) = lit.split_once(['e', 'E']).unwrap_or((lit, "0"));
        let exp: i32 = exp.parse().ok()?;
        let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
        let all: String = int.chars().chain(frac.chars()).collect();
        if all.is_empty() || !all.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let digits = all.trim_start_matches('0');
        if digits.is_empty() {
            return Some((neg, String::from("0"), 0));
        }
        let trimmed = digits.trim_end_matches('0');
        let exp10 = exp - frac.len() as i32 + (digits.len() - trimmed.len()) as i32;
        Some((neg, String::from(trimmed), exp10))
    }

    pub(crate) fn parse(kind: FloatKind, lit: &str) -> Option<Self> {
        if !Self::wide(kind) {
            return None;
        }
        if let Some(hex) = lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
            return Self::from_bits(kind, u128::from_str_radix(hex, 16).ok()?);
        }
        // 同 MLIR：先读成 `f64` 再换过来
        let x: f64 = lit.parse().ok()?;
        let (neg, _, _) = Self::literal_decimal(lit)?;
        if x.is_infinite() || (x.is_sign_negative() != neg && x != 0.0) {
            return None;
        }
        Self::of(kind, x)
    }

    pub(crate) fn print(self) -> String {
        let f = ApFloat { kind: FloatKind::F64, bits: self.value.to_bits() };
        if self.value.is_finite() {
            let s = f.to_string_with(6, 0, false);
            // 同 MLIR：按宽格式读回来要还是同一个值，即这个十进制数恰好等于该 `f64`
            if Self::parse(self.kind, &s).is_some_and(|w| w == self) && Self::exact_decimal(self.value.abs()) == Self::literal_decimal(&s).map(|(_, d, e)| (d, e)).unwrap_or_default() {
                return s;
            }
            let precision = if self.kind == FloatKind::F80 { Self::F80_PRECISION } else { Self::F128_PRECISION };
            let s = f.to_string_full(precision);
            if s.contains('.') {
                return s;
            }
        }
        format!("0x{:X}", self.bits())
    }
}

impl WideFloat {
    fn exp2(e: i32) -> Option<f64> {
        const MIN: i32 = -1074;
        const MAX: i32 = 1023;
        (MIN..=MAX).contains(&e).then(|| Layout::exp2(e))
    }
}

impl ApFloat {
    fn to_string_full(self, sem_precision: u32) -> String {
        let mut out = String::new();
        if self.is_zero() {
            return self.to_string_with(0, 3, true);
        }
        let (sig, exp) = self.decompose();
        Self::to_string_impl(&mut out, self.is_negative(), exp, sig, sem_precision, 0, 3, true);
        out
    }
}

/// 换类型
impl Scalar {
    /// 换成类型 `ty`（`None` 为去掉类型）。整数、浮点按新类型换算（`1.5` 换成 `f32`、整数换成 `i1` 得 `true` / `false`），
    /// 按新类型读不出时只换类型；不带类型的属性原样
    pub(crate) fn retyped(ctx: &Context, a: Attr, ty: Option<Ty>) -> Attr {
        let mut data = ctx.attr_data(a).clone();
        if let Some(t) = ty
            && let Some(v) = Scalar::of_data(ctx, &data, t)
        {
            return v.into_attr(ctx, t);
        }
        match &mut data {
            AttrData::Int { ty: own, .. }
            | AttrData::WideInt { ty: own, .. }
            | AttrData::Float { ty: own, .. }
            | AttrData::Str { ty: own, .. }
            | AttrData::Builtin { ty: own, .. }
            | AttrData::Extended { ty: own, .. } => *own = ty,
            _ => return a,
        }
        ctx.attr(data)
    }
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;

    use mlircontext::{AttrData, FloatKind, Context, Signedness, Ty, TypeData};

    use super::{ApFloat, ApInt};

    #[test]
    fn largest_small_formats() {
        for (k, v) in [(FloatKind::F8E4M3FNUZ, 240.0), (FloatKind::F8E5M2FNUZ, 57344.0), (FloatKind::F8E4M3FN, 448.0), (FloatKind::F8E5M2, 57344.0), (FloatKind::F16, 65504.0)] {
            assert_eq!(ApFloat::largest(k, false).to_f64(), v, "{k:?}");
            assert_eq!(ApFloat::largest(k, true).to_f64(), -v, "{k:?}");
        }
    }

    /// 整数存进属性再读出：值与写法都不变，无符号类型存无符号值；同一个值只有一种存法
    #[test]
    fn ints_through_attrs() {
        let ctx = Context::new();
        let int = |signedness, width| ctx.ty(TypeData::Integer { signedness, width });
        let (i, ui) = (Signedness::Signless, Signedness::Unsigned);
        let cases = [
            (int(i, 8), ApInt::new(8, 255), "-1"),
            (int(ui, 8), ApInt::new(8, 255), "255"),
            (Ty::INDEX, ApInt::new(64, -3), "-3"),
            (int(ui, 64), ApInt::all_ones(64), "18446744073709551615"),
            (int(i, 128), ApInt::signed_min(128), "-170141183460469231731687303715884105728"),
            (int(ui, 128), ApInt::all_ones(128), "340282366920938463463374607431768211455"),
            (int(i, 256), ApInt::new(256, 5), "5"),
            (int(i, 256), ApInt::all_ones(256), "-1"),
            (int(i, 256), ApInt::signed_min(256), "-57896044618658097711785492504343953926634992332820282019728792003956564819968"),
            (int(ui, 256), ApInt::all_ones(256), "115792089237316195423570985008687907853269984665640564039457584007913129639935"),
        ];
        for (ty, v, text) in cases {
            let a = v.attr(&ctx, ty);
            assert_eq!(ApInt::of_attr(&ctx, a, ty), Some(v), "{text}");
            assert_eq!(ApInt::own(&ctx, a), Some(v), "{text}");
            assert_eq!(ApInt::text(&ctx, ctx.attr_data(a)).as_deref(), Some(text));
        }
        assert_eq!(*ctx.attr_data(ApInt::new(256, 5).attr(&ctx, int(i, 256))), AttrData::Int { value: 5, ty: Some(int(i, 256)) });
        let max = AttrData::WideInt { words: Box::from([u64::MAX, u64::MAX, 0]), ty: Some(int(ui, 128)) };
        assert_eq!(*ctx.attr_data(ApInt::all_ones(128).attr(&ctx, int(ui, 128))), max);
        // 浮点类型读不出整数，整数类型读不出字符串
        assert_eq!(ApInt::of_attr(&ctx, ApInt::new(8, 1).attr(&ctx, Ty::I8), Ty::F32), None);
        assert_eq!(ApInt::text(&ctx, &AttrData::Unit), None);
    }

    /// 浮点的写法：能还原就用 6 位有效数字，否则全精度，无穷与 NaN 写位型
    #[test]
    fn float_texts() {
        let text = |kind, x| ApFloat::text(kind, [ApFloat::from_f64(kind, x).unwrap().bits, 0]);
        assert_eq!(text(FloatKind::F32, 1.0), "1.000000e+00");
        assert_eq!(text(FloatKind::F64, 0.1), "1.000000e-01");
        assert_eq!(text(FloatKind::F64, 1.0 / 3.0), "0.33333333333333331");
        assert_eq!(text(FloatKind::F32, f64::INFINITY), "0x7F800000");
        assert_eq!(text(FloatKind::F64, -0.0), "-0.000000e+00");
    }
}
