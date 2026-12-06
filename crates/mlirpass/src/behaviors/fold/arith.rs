//! arith 方言的折叠与常量物化（整数标量；规则照 MLIR `ArithOps.cpp` 各 op 的 `fold`）。
//!
//! 整数常量按位宽解释：[`Int`] 记有符号值（已按位宽截断）与位宽，无符号值由它换算。
//! 结果是 vector / tensor 的暂不折叠。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::arith::{self, CmpIPredicate};

use super::{Fold, FoldTable, Folded, Materialize};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<arith::Constant>();
    t.add::<arith::AddI>().add::<arith::SubI>().add::<arith::MulI>();
    t.add::<arith::DivSI>()
        .add::<arith::DivUI>()
        .add::<arith::CeilDivSI>()
        .add::<arith::CeilDivUI>()
        .add::<arith::FloorDivSI>();
    t.add::<arith::RemSI>().add::<arith::RemUI>();
    t.add::<arith::AndI>().add::<arith::OrI>().add::<arith::XOrI>();
    t.add::<arith::ShLI>().add::<arith::ShRSI>().add::<arith::ShRUI>();
    t.add::<arith::MaxSI>().add::<arith::MaxUI>().add::<arith::MinSI>().add::<arith::MinUI>();
    t.add::<arith::CmpI>().add::<arith::Select>();
    t.add::<arith::ExtSI>()
        .add::<arith::ExtUI>()
        .add::<arith::TruncI>()
        .add::<arith::IndexCast>()
        .add::<arith::IndexCastUI>();
    t.materialize_with::<arith::Constant>("arith");
}

impl<'a> Fold<'a> for arith::Constant {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for arith::Constant {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        Some(Self {
            value: value.clone(),
            result: ty.clone().into_static(),
            ..Default::default()
        })
    }
}

// ---- 整数常量 ----

/// 位宽为 `w` 的整数：`v` 为按位宽截断后的有符号值
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Int {
    v: i128,
    w: u32,
}

impl Int {
    fn new(v: i128, w: u32) -> Self {
        Self { v: wrap(v, w), w }
    }

    /// 无符号值
    fn u(self) -> u128 {
        (self.v as u128) & mask(self.w)
    }

    fn s(self) -> i128 {
        self.v
    }

    fn is_zero(self) -> bool {
        self.v == 0
    }

    fn is_one(self) -> bool {
        self.u() == 1
    }

    /// 全 1（即 -1；i1 的 1）
    fn is_all_ones(self) -> bool {
        self.u() == mask(self.w)
    }

    fn smin(w: u32) -> i128 {
        if w == 1 { -1 } else { -(1i128 << (w - 1)) }
    }

    fn smax(w: u32) -> i128 {
        if w == 1 { 0 } else { (1i128 << (w - 1)) - 1 }
    }
}

fn mask(w: u32) -> u128 {
    if w >= 128 { u128::MAX } else { (1u128 << w) - 1 }
}

/// 截断到 `w` 位并按有符号解释
fn wrap(v: i128, w: u32) -> i128 {
    let shift = 128 - w;
    (v << shift) >> shift
}

/// 整数标量的位宽（`index` 按 64 位）
fn width(ty: &Type<'_>) -> Option<u32> {
    match ty {
        Type::Integer { width, .. } if (1..=64).contains(width) => Some(*width),
        Type::Index => Some(64),
        _ => None,
    }
}

/// 常量 `a` 当作类型 `ty` 的整数
fn int_of(a: &Attribute<'_>, ty: &Type<'_>) -> Option<Int> {
    let w = width(ty)?;
    let v = match a {
        Attribute::Int { lit, .. } => parse(lit.trim())?,
        Attribute::Bool(b) => i128::from(*b),
        _ => return None,
    };
    Some(Int::new(v, w))
}

fn parse(s: &str) -> Option<i128> {
    match s {
        "true" => return Some(1),
        "false" => return Some(0),
        _ => {}
    }
    let (neg, s) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
    let v = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(h) => i128::from_str_radix(h, 16).ok()?,
        None => s.parse::<i128>().ok()?,
    };
    Some(if neg { -v } else { v })
}

/// 类型为 `ty`、值为 `v` 的整数常量（i1 写成 true / false，同 MLIR）
fn attr(v: i128, ty: &Type<'static>) -> Option<Folded> {
    let w = width(ty)?;
    let v = wrap(v, w);
    let a = if w == 1 && matches!(ty, Type::Integer { .. }) {
        Attribute::Bool(v != 0)
    } else {
        Attribute::Int {
            lit: alloc::format!("{v}").into(),
            ty: Some(ty.clone()),
        }
    };
    Some(Folded::Attr(a))
}

fn one(f: Folded) -> Option<Vec<Folded>> {
    Some(vec![f])
}

fn value(v: ValueId) -> Option<Vec<Folded>> {
    one(Folded::Value(v))
}

/// 第 `i` 个操作数的常量值（按 `ty` 解释）
fn arg(c: &[Option<Attribute<'static>>], i: usize, ty: &Type<'_>) -> Option<Int> {
    int_of(c.get(i)?.as_ref()?, ty)
}

/// 二元整数运算的常见形状：两边都是常量用 `both` 算；只有右边是常量时用 `right` 化简
fn binary(ty: &Type<'static>, c: &[Option<Attribute<'static>>], both: impl Fn(Int, Int) -> Option<i128>, right: impl Fn(Int) -> Option<Folded>) -> Option<Vec<Folded>> {
    match (arg(c, 0, ty), arg(c, 1, ty)) {
        (Some(a), Some(b)) => one(attr(both(a, b)?, ty)?),
        (_, Some(b)) => one(right(b)?),
        _ => None,
    }
}

// ---- 加减乘 ----

impl<'a> Fold<'a> for arith::AddI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        // addi(subi(a, b), b) → a；addi(b, subi(a, b)) → a
        for (x, y) in [(self.lhs, self.rhs), (self.rhs, self.lhs)] {
            if let Some(s) = def::<arith::SubI>(ssa, x)
                && s.rhs == y
            {
                return value(s.lhs);
            }
        }
        binary(&self.result, c, |a, b| Some(a.s().wrapping_add(b.s())), |b| b.is_zero().then_some(Folded::Value(self.lhs)))
    }
}

impl<'a> Fold<'a> for arith::SubI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if self.lhs == self.rhs {
            return one(attr(0, &self.result)?);
        }
        // subi(addi(a, b), b) → a；subi(addi(a, b), a) → b
        if let Some(s) = def::<arith::AddI>(ssa, self.lhs) {
            if s.rhs == self.rhs {
                return value(s.lhs);
            }
            if s.lhs == self.rhs {
                return value(s.rhs);
            }
        }
        binary(&self.result, c, |a, b| Some(a.s().wrapping_sub(b.s())), |b| b.is_zero().then_some(Folded::Value(self.lhs)))
    }
}

impl<'a> Fold<'a> for arith::MulI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        // x * 0 → 右操作数本身（同 MLIR，复用已有的常量）
        binary(
            &self.result,
            c,
            |a, b| Some(a.s().wrapping_mul(b.s())),
            |b| {
                if b.is_zero() {
                    Some(Folded::Value(self.rhs))
                } else {
                    b.is_one().then_some(Folded::Value(self.lhs))
                }
            },
        )
    }
}

// ---- 除法、取余 ----

/// x / 1 → x；除数为 0 或有符号溢出时不折叠
fn div(ty: &Type<'static>, lhs: ValueId, c: &[Option<Attribute<'static>>], f: impl Fn(Int, Int) -> Option<i128>) -> Option<Vec<Folded>> {
    binary(ty, c, |a, b| if b.is_zero() { None } else { f(a, b) }, |b| b.is_one().then_some(Folded::Value(lhs)))
}

/// 有符号除法会溢出（最小值 / -1）
fn soverflow(a: Int, b: Int) -> bool {
    a.s() == Int::smin(a.w) && b.s() == -1
}

impl<'a> Fold<'a> for arith::DivUI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        div(&self.result, self.lhs, c, |a, b| Some((a.u() / b.u()) as i128))
    }
}

impl<'a> Fold<'a> for arith::DivSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        div(&self.result, self.lhs, c, |a, b| (!soverflow(a, b)).then(|| a.s() / b.s()))
    }
}

impl<'a> Fold<'a> for arith::CeilDivUI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        div(&self.result, self.lhs, c, |a, b| Some((a.u().div_ceil(b.u())) as i128))
    }
}

impl<'a> Fold<'a> for arith::CeilDivSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        div(&self.result, self.lhs, c, |a, b| {
            if soverflow(a, b) {
                return None;
            }
            let (q, r) = (a.s() / b.s(), a.s() % b.s());
            Some(if r != 0 && ((r > 0) == (b.s() > 0)) { q + 1 } else { q })
        })
    }
}

impl<'a> Fold<'a> for arith::FloorDivSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        div(&self.result, self.lhs, c, |a, b| {
            if soverflow(a, b) {
                return None;
            }
            let (q, r) = (a.s() / b.s(), a.s() % b.s());
            Some(if r != 0 && ((r < 0) != (b.s() < 0)) { q - 1 } else { q })
        })
    }
}

/// x % 1 → 0；除数为 0 时不折叠
fn rem(ty: &Type<'static>, c: &[Option<Attribute<'static>>], f: impl Fn(Int, Int) -> i128) -> Option<Vec<Folded>> {
    binary(ty, c, |a, b| (!b.is_zero()).then(|| f(a, b)), |b| if b.is_one() { attr(0, ty) } else { None })
}

impl<'a> Fold<'a> for arith::RemUI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        rem(&self.result, c, |a, b| (a.u() % b.u()) as i128)
    }
}

impl<'a> Fold<'a> for arith::RemSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        rem(&self.result, c, |a, b| a.s() % b.s())
    }
}

// ---- 位运算 ----

impl<'a> Fold<'a> for arith::AndI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        // x & 0 → 右操作数本身；x & -1 → x（x & x 由幂等规则处理）
        binary(
            &self.result,
            c,
            |a, b| Some(a.s() & b.s()),
            |b| {
                if b.is_zero() {
                    Some(Folded::Value(self.rhs))
                } else {
                    b.is_all_ones().then_some(Folded::Value(self.lhs))
                }
            },
        )
    }
}

impl<'a> Fold<'a> for arith::OrI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        // x | 0 → x；x | -1 → 右操作数本身
        binary(
            &self.result,
            c,
            |a, b| Some(a.s() | b.s()),
            |b| {
                if b.is_zero() {
                    Some(Folded::Value(self.lhs))
                } else if b.is_all_ones() {
                    Some(Folded::Value(self.rhs))
                } else {
                    None
                }
            },
        )
    }
}

impl<'a> Fold<'a> for arith::XOrI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if self.lhs == self.rhs {
            return one(attr(0, &self.result)?);
        }
        // xori(xori(x, a), a) → x；xori(xori(a, x), a) → x
        if let Some(x) = def::<arith::XOrI>(ssa, self.lhs) {
            if x.rhs == self.rhs {
                return value(x.lhs);
            }
            if x.lhs == self.rhs {
                return value(x.rhs);
            }
        }
        binary(&self.result, c, |a, b| Some(a.s() ^ b.s()), |b| b.is_zero().then_some(Folded::Value(self.lhs)))
    }
}

/// x 移 0 位 → x；移位量不小于位宽时不折叠（结果是 poison）
fn shift(ty: &Type<'static>, lhs: ValueId, c: &[Option<Attribute<'static>>], f: impl Fn(Int, u32) -> i128) -> Option<Vec<Folded>> {
    let w = width(ty)?;
    if arg(c, 1, ty).is_some_and(|b| b.u() >= u128::from(w)) {
        return None;
    }
    binary(ty, c, |a, b| Some(f(a, b.u() as u32)), |b| b.is_zero().then_some(Folded::Value(lhs)))
}

impl<'a> Fold<'a> for arith::ShLI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        shift(&self.result, self.lhs, c, |a, n| a.s() << n)
    }
}

impl<'a> Fold<'a> for arith::ShRUI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        shift(&self.result, self.lhs, c, |a, n| (a.u() >> n) as i128)
    }
}

impl<'a> Fold<'a> for arith::ShRSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        shift(&self.result, self.lhs, c, |a, n| a.s() >> n)
    }
}

// ---- 最大最小 ----

/// `pick(a, b)` 取两个常量之一；`absorb` 是吸收元（结果是右操作数本身），`ident` 是单位元（结果是 x）。x 与自己比由幂等规则处理
fn minmax(
    ty: &Type<'static>,
    lhs: ValueId,
    rhs: ValueId,
    c: &[Option<Attribute<'static>>],
    pick: impl Fn(Int, Int) -> Int,
    absorb: impl Fn(Int) -> bool,
    ident: impl Fn(Int) -> bool,
) -> Option<Vec<Folded>> {
    binary(
        ty,
        c,
        |a, b| Some(pick(a, b).s()),
        |b| {
            if absorb(b) { Some(Folded::Value(rhs)) } else { ident(b).then_some(Folded::Value(lhs)) }
        },
    )
}

impl<'a> Fold<'a> for arith::MaxSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        minmax(
            &self.result,
            self.lhs,
            self.rhs,
            c,
            |a, b| if a.s() >= b.s() { a } else { b },
            |b| b.s() == Int::smax(b.w),
            |b| b.s() == Int::smin(b.w),
        )
    }
}

impl<'a> Fold<'a> for arith::MinSI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        minmax(
            &self.result,
            self.lhs,
            self.rhs,
            c,
            |a, b| if a.s() <= b.s() { a } else { b },
            |b| b.s() == Int::smin(b.w),
            |b| b.s() == Int::smax(b.w),
        )
    }
}

impl<'a> Fold<'a> for arith::MaxUI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        minmax(&self.result, self.lhs, self.rhs, c, |a, b| if a.u() >= b.u() { a } else { b }, Int::is_all_ones, Int::is_zero)
    }
}

impl<'a> Fold<'a> for arith::MinUI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        minmax(&self.result, self.lhs, self.rhs, c, |a, b| if a.u() <= b.u() { a } else { b }, Int::is_zero, Int::is_all_ones)
    }
}

// ---- 比较、选择 ----

fn compare(p: CmpIPredicate, a: Int, b: Int) -> bool {
    use CmpIPredicate::*;
    match p {
        eq => a.v == b.v,
        ne => a.v != b.v,
        slt => a.s() < b.s(),
        sle => a.s() <= b.s(),
        sgt => a.s() > b.s(),
        sge => a.s() >= b.s(),
        ult => a.u() < b.u(),
        ule => a.u() <= b.u(),
        ugt => a.u() > b.u(),
        uge => a.u() >= b.u(),
    }
}

impl<'a> Fold<'a> for arith::CmpI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        use CmpIPredicate::*;
        width(&self.result)?;
        // 与自己比：eq / sle / sge / ule / uge 为真，其余为假
        if self.lhs == self.rhs {
            return one(attr(i128::from(matches!(self.predicate, eq | sle | sge | ule | uge)), &self.result)?);
        }
        // 操作数类型从值上读（`ty` 是由操作数派生的字段，从 Operation 取出时为空）
        let ty = ssa.value_type(self.lhs);
        let (a, b) = (arg(c, 0, ty)?, arg(c, 1, ty)?);
        one(attr(i128::from(compare(self.predicate, a, b)), &self.result)?)
    }
}

impl<'a> Fold<'a> for arith::Select {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if self.true_value == self.false_value {
            return value(self.true_value);
        }
        let i1 = Type::Integer {
            width: 1,
            signedness: mlircontext::Signedness::Signless,
        };
        if let Some(cond) = arg(c, 0, &i1) {
            return value(if cond.is_zero() { self.false_value } else { self.true_value });
        }
        // select(c, true, false) → c（结果为 i1）
        if self.result == i1 && arg(c, 1, &i1).is_some_and(|t| !t.is_zero()) && arg(c, 2, &i1).is_some_and(Int::is_zero) {
            return value(self.condition);
        }
        None
    }
}

// ---- 扩展、截断、index 转换 ----

impl<'a> Fold<'a> for arith::ExtSI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        one(attr(arg(c, 0, ssa.value_type(self.input))?.s(), &self.out)?)
    }
}

impl<'a> Fold<'a> for arith::ExtUI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        one(attr(arg(c, 0, ssa.value_type(self.input))?.u() as i128, &self.out)?)
    }
}

impl<'a> Fold<'a> for arith::TruncI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        // trunci(extsi / extui(x)) → x（x 的类型就是结果类型）
        let src = def::<arith::ExtSI>(ssa, self.input).map(|e| e.input).or_else(|| def::<arith::ExtUI>(ssa, self.input).map(|e| e.input));
        if let Some(x) = src
            && *ssa.value_type(x) == self.out
        {
            return value(x);
        }
        one(attr(arg(c, 0, ssa.value_type(self.input))?.s(), &self.out)?)
    }
}

impl<'a> Fold<'a> for arith::IndexCast {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        one(attr(arg(c, 0, ssa.value_type(self.input))?.s(), &self.out)?)
    }
}

impl<'a> Fold<'a> for arith::IndexCastUI {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        one(attr(arg(c, 0, ssa.value_type(self.input))?.u() as i128, &self.out)?)
    }
}

/// `v` 由 op `T` 定义时取出它
fn def<'a, T: Fold<'a>>(ssa: &SsaCfg<'a>, v: ValueId) -> Option<T> {
    ssa.get::<T>(ssa.defining_op(v)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints() {
        assert_eq!(Int::new(255, 8).s(), -1);
        assert_eq!(Int::new(-1, 8).u(), 255);
        assert_eq!(Int::new(1, 1).s(), -1);
        assert!(Int::new(1, 1).is_all_ones() && Int::new(1, 1).is_one());
        assert_eq!((Int::smin(8), Int::smax(8)), (-128, 127));
        assert_eq!(parse("0x10"), Some(16));
        assert_eq!(parse("-7"), Some(-7));
    }
}
