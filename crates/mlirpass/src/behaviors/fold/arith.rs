//! arith 方言的折叠与常量物化：规则逐条照 MLIR `ArithOps.cpp` 各 op 的 `fold`（LLVM 23）。
//!
//! 常量值用 mlircontext 的 [`Const`]：标量、splat、dense 元素都逐元素折叠（MLIR 的 `constFoldBinaryOp`、
//! `constFoldUnaryOp`、`constFoldCastOp`）。`m_Zero` / `m_One` 一类的匹配对标量和 splat 都成立。
//!
//! 与 MLIR 的出入（都是少折，不会折错）：
//! - f80 / f128 不折叠；
//! - `truncf` 的源是 NaN 时不折叠；
//! - 匹配"另一个 op 的操作数是常量"（如 `andi(x, xori(x, -1))`）只认 `arith.constant`；
//! - 定向舍入（upward / downward / toward_zero）只对 f16 / bf16 / f32 / f64 折叠，`nearest_away` 只折精确结果；
//! - `flush_denormals` 只认 f16 / bf16 / tf32 / f32 / f64 的非规格数。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use mlircontext::{Attr, AttrData, FloatKind, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{ApFloat, ApInt, Const, Scalar, Shaped};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::arith::{self, CmpFPredicate, CmpIPredicate, RoundingMode, IntegerOverflowFlags};


use super::{Fold,  Folded, Materialize, poison};

impl<'a> Fold<'a> for arith::Constant {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for arith::Constant {
    /// `isBuildableWith`：只收整数、浮点、元素常量（`complex` 的 `[实部, 虚部]`、poison 等交给别的常量 op）
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        if !matches!(ctx.attr_data(value), AttrData::Bool(_) | AttrData::Int { .. } | AttrData::Float { .. } | AttrData::Builtin { .. }) {
            return None;
        }
        Some(Self {
            value: value.clone(),
            result: ty,
            ..Default::default()
        })
    }
}

// ---- 常量的取用与构造 ----

/// 第 `i` 个操作数的常量值
pub(super) fn konst<'c>(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<Const> {
    Const::of(ctx, (*c.get(i)?)?)
}

/// 常量的值都相同时取出它（标量、splat）
fn splat(k: &Const) -> Option<Scalar> {
    let v = *k.values.first()?;
    k.values.iter().all(|x| *x == v).then_some(v)
}

/// 第 `i` 个操作数是整数常量（标量或 splat）时的值：MLIR 的 `m_ConstantInt`
pub(super) fn int_at(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<ApInt> {
    scalar_at(ctx, c, i)?.int()
}

/// 整数 / 浮点标量常量按它的类型读出的值（浮点类型按浮点读，含 `0x` 位型；其余按整数读）
fn literal_scalar(ctx: &Context, a: Attr, ty: Ty) -> Option<Scalar> {
    match ctx.ty_data(ty) {
        // f80 / f128：float_at 只给窄浮点，经 Const 读成宽浮点标量
        TypeData::Float(k) if mlirformat::WideFloat::wide(*k) => Const::of(ctx, a)?.values.first().copied(),
        TypeData::Float(_) => a.float_at(ty).map(Scalar::Float),
        _ => ApInt::of_attr(ctx, a, ty).map(Scalar::Int),
    }
}

/// 第 `i` 个操作数是常量（标量或 splat）时的值；标量直接解析，不做出 [`Const`]（不分配）
fn scalar_at(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<Scalar> {
    match ctx.attr_data((*c.get(i)?)?) {
        x @ (AttrData::Int { ty: Some(ty), .. } | AttrData::Float { ty: Some(ty), .. }) => literal_scalar(ctx, x, ty),
        a => splat(&Const::of(ctx, a)?),
    }
}

/// 第 `i` 个操作数是标量字面量（整数、浮点）时的值与类型；直接解析，不做出 [`Const`]（不分配）
fn literal_at<'c>(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<(Scalar, Ty)> {
    match ctx.attr_data((*c.get(i)?)?) {
        x @ (AttrData::Int { ty: Some(ty), .. } | AttrData::Float { ty: Some(ty), .. }) => Some((literal_scalar(ctx, x, ty)?, *ty)),
        _ => None,
    }
}

/// 第 `i` 个操作数是浮点常量（标量或 splat）时的值
fn float_at(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<ApFloat> {
    scalar_at(ctx, c, i)?.float()
}

/// 值 `v` 由 `arith.constant` 定义、是整数（标量或 splat）时的值
fn int_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ApInt> {
    let ctx = ssa.ctx();
    let k = Const::of(ctx, def::<arith::Constant>(ssa, v)?.value)?;
    splat(&k)?.int()
}

fn one(f: Folded) -> Option<Vec<Folded>> {
    Some(vec![f])
}

pub(super) fn value(v: ValueId) -> Option<Vec<Folded>> {
    one(Folded::Value(v))
}

pub(super) fn attr(ctx: &Context, k: Const) -> Option<Vec<Folded>> {
    one(Folded::Attr(k.into_attr(ctx)))
}

/// 类型为 `ty`、每个元素都是 `v` 的常量；动态形状做不出（MLIR 的 `getZeroAttr` / `getBoolAttribute`）
pub(super) fn filled(ctx: &Context, v: Scalar, ty: Ty) -> Option<Vec<Folded>> {
    let shaped = Shaped::of(ty, ctx).is_some();
    if shaped && ctx.element_count(ty).is_none() {
        return None;
    }
    attr(ctx, Const {
        ty: ty.clone(),
        values: vec![v],
        elements: shaped})
}

fn zero(ctx: &Context, ty: Ty) -> Option<Vec<Folded>> {
    filled(ctx, Scalar::zero(ctx, ctx.elem(ty))?, ty)
}

/// 第 `i` 个操作数整个是 poison
fn is_poison(ctx: &Context, c: &[Option<Attr>], i: usize) -> bool {
    c.get(i).copied().flatten().is_some_and(|a| ctx.is_poison(a))
}

/// 前 `n` 个操作数里第一个 poison（MLIR `constFold*Op` 直接返回 poison 操作数）
pub(super) fn poisoned(ctx: &Context, c: &[Option<Attr>], n: usize) -> Option<Vec<Folded>> {
    (0..n).find(|&i| is_poison(ctx, c, i)).and_then(|_| one(Folded::Attr(poison(ctx))))
}

/// 两个操作数都是常量时逐元素算，结果类型 `out`；任一元素算不出就不折叠；有 poison 操作数则结果是 poison
pub(super) fn binary(ctx: &Context, c: &[Option<Attr>], out: Ty, f: impl Fn(Scalar, Scalar) -> Option<Scalar>) -> Option<Vec<Folded>> {
    if let Some(p) = poisoned(ctx, c, 2) {
        return Some(p);
    }
    // 两个都是标量字面量（多数）：直接算，不做出 `Const`
    if let (Some((x, tx)), Some((y, ty))) = (literal_at(ctx, c, 0), literal_at(ctx, c, 1)) {
        return if tx == ty { one(Folded::Attr(f(x, y)?.into_attr(ctx, out.clone()))) } else { None };
    }
    let (a, b) = (konst(ctx, c, 0)?, konst(ctx, c, 1)?);
    if a.elements != b.elements || a.ty != b.ty {
        return None;
    }
    let values = if a.is_splat() && b.is_splat() {
        vec![f(a.values[0], b.values[0])?]
    } else {
        (0..ctx.element_count(a.ty)?).map(|i| f(a.at(i), b.at(i))).collect::<Option<Vec<_>>>()?
    };
    attr(ctx, Const {
        ty: out.clone(),
        values,
        elements: a.elements})
}

/// 唯一的操作数是常量时逐元素算，结果类型 `out`；操作数是 poison 则结果是 poison
pub(super) fn unary(ctx: &Context, c: &[Option<Attr>], out: Ty, f: impl Fn(Scalar) -> Option<Scalar>) -> Option<Vec<Folded>> {
    if let Some(p) = poisoned(ctx, c, 1) {
        return Some(p);
    }
    if let Some((x, _)) = literal_at(ctx, c, 0) {
        return one(Folded::Attr(f(x)?.into_attr(ctx, out.clone())));
    }
    attr(ctx, konst(ctx, c, 0)?.map(out.clone(), f)?)
}

fn ints(f: impl Fn(ApInt, ApInt) -> Option<ApInt>) -> impl Fn(Scalar, Scalar) -> Option<Scalar> {
    move |a, b| Some(Scalar::Int(f(a.int()?, b.int()?)?))
}

fn floats(f: impl Fn(ApFloat, ApFloat) -> Option<ApFloat>) -> impl Fn(Scalar, Scalar) -> Option<Scalar> {
    move |a, b| Some(Scalar::Float(f(a.float()?, b.float()?)?))
}

pub(super) fn float_kind(ctx: &Context, ty: Ty) -> Option<FloatKind> {
    ctx.ty_data(ctx.elem(ty)).float().filter(|k| ApFloat::supported(*k))
}

/// `v` 由 op `T` 定义时取出它
pub(super) fn def<'a, T: Fold<'a>>(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<T> {
    ssa.op(ssa.value(v).defining_op()?).get::<T>()
}

/// 可选的位标志属性（`overflow<nsw, nuw>`、`fastmath<nnan,nsz>`）含有 `want` 的全部标志；`fast` 含全部快速数学标志
pub(in crate::behaviors) fn has_flags(ctx: &Context, a: &Option<Attr>, want: &[&str]) -> bool {
    let Some(a) = a else { return want.is_empty() };
    let text = match ctx.attr_data(*a) {
        AttrData::Extended { ext, .. } => ext.body.as_deref().unwrap_or(""),
        AttrData::Builtin { body, .. } => body,
        AttrData::Str { text: lit, .. } => lit,
        _ => ""};
    let words: Vec<&str> = text.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_').filter(|w| !w.is_empty()).collect();
    want.iter().all(|w| words.contains(w) || words.contains(&"fast"))
}

// ---- 加减乘 ----

impl<'a> Fold<'a> for arith::AddI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_zero) {
            return value(self.lhs);
        }
        // addi(subi(a, b), b) → a；addi(b, subi(a, b)) → a
        if let Some(s) = def::<arith::SubI>(ssa, self.lhs)
            && self.rhs == s.rhs
        {
            return value(s.lhs);
        }
        if let Some(s) = def::<arith::SubI>(ssa, self.rhs)
            && self.lhs == s.rhs
        {
            return value(s.lhs);
        }
        binary(ctx, c, self.result, ints(|a, b| Some(a.add(b))))
    }
}

impl<'a> Fold<'a> for arith::SubI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if self.lhs == self.rhs
            && let Some(z) = zero(ctx, self.result)
        {
            return Some(z);
        }
        if int_at(ctx, c, 1).is_some_and(ApInt::is_zero) {
            return value(self.lhs);
        }
        // subi(addi(a, b), b) → a；subi(addi(a, b), a) → b
        if let Some(s) = def::<arith::AddI>(ssa, self.lhs) {
            if self.rhs == s.rhs {
                return value(s.lhs);
            }
            if self.rhs == s.lhs {
                return value(s.rhs);
            }
        }
        // subi(a, subi(a, b)) → b
        if let Some(s) = def::<arith::SubI>(ssa, self.rhs)
            && self.lhs == s.lhs
        {
            return value(s.rhs);
        }
        binary(ctx, c, self.result, ints(|a, b| Some(a.sub(b))))
    }
}

impl<'a> Fold<'a> for arith::MulI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        match int_at(ctx, c, 1) {
            Some(b) if b.is_zero() => return value(self.rhs),
            Some(b) if b.is_one() => return value(self.lhs),
            _ => {}
        }
        binary(ctx, c, self.result, ints(|a, b| Some(a.mul(b))))
    }
}

// ---- 除法、取余 ----

/// `div(muli(x, y), y) → x`（乘法带 `flag` 溢出标志时）
fn div_of_mul(ssa: &StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, flag: IntegerOverflowFlags) -> Option<Vec<Folded>> {
    let m = def::<arith::MulI>(ssa, lhs)?;
    if !m.overflow_flags.contains(flag) {
        return None;
    }
    if m.lhs == rhs {
        value(m.rhs)
    } else if m.rhs == rhs {
        value(m.lhs)
    } else {
        None
    }
}

/// 有符号除法，溢出（最小值 / -1）时 `None`
fn sdiv(a: ApInt, b: ApInt) -> Option<ApInt> {
    let (q, overflow) = a.sdiv_ov(b)?;
    (!overflow).then_some(q)
}

/// `0 - x`，溢出时 `None`
fn sneg(x: ApInt) -> Option<ApInt> {
    let (r, overflow) = ApInt::zero(x.width).ssub_ov(x);
    (!overflow).then_some(r)
}

impl<'a> Fold<'a> for arith::DivUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return value(self.lhs);
        }
        if let Some(v) = div_of_mul(ssa, self.lhs, self.rhs, IntegerOverflowFlags::nuw) {
            return Some(v);
        }
        binary(ctx, c, self.result, ints(ApInt::udiv))
    }
}

impl<'a> Fold<'a> for arith::DivSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return value(self.lhs);
        }
        if let Some(v) = div_of_mul(ssa, self.lhs, self.rhs, IntegerOverflowFlags::nsw) {
            return Some(v);
        }
        binary(ctx, c, self.result, ints(sdiv))
    }
}

impl<'a> Fold<'a> for arith::CeilDivUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return value(self.lhs);
        }
        binary(ctx, 
            c,
            self.result,
            ints(|a, b| {
                let q = a.udiv(b)?;
                if a.urem(b)?.is_zero() {
                    return Some(q);
                }
                let (r, overflow) = q.uadd_ov(ApInt::new(a.width, 1));
                (!overflow).then_some(r)
            }),
        )
    }
}

impl<'a> Fold<'a> for arith::CeilDivSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return value(self.lhs);
        }
        binary(ctx, 
            c,
            self.result,
            ints(|a, b| {
                if b.is_zero() {
                    return None;
                }
                if a.is_zero() {
                    return Some(a);
                }
                let w = a.width;
                let positive = |x: ApInt| x.scmp(ApInt::zero(w)) == Ordering::Greater;
                // 非负的 a、b：(a - 1) / b + 1
                let ceil = |a: ApInt, b: ApInt| -> Option<ApInt> {
                    let (m, o1) = a.ssub_ov(ApInt::new(w, 1));
                    let (r, o2) = sdiv(m, b)?.sadd_ov(ApInt::new(w, 1));
                    (!o1 && !o2).then_some(r)
                };
                // 中间任何一步溢出都不折叠（同 MLIR：如 ceildivsi(最小值, 2) 不折叠）
                match (positive(a), positive(b)) {
                    (true, true) => ceil(a, b),
                    (false, false) => ceil(sneg(a)?, sneg(b)?),
                    (false, true) => sneg(sdiv(sneg(a)?, b)?),
                    (true, false) => sneg(sdiv(a, sneg(b)?)?)}
            }),
        )
    }
}

impl<'a> Fold<'a> for arith::FloorDivSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return value(self.lhs);
        }
        binary(ctx, 
            c,
            self.result,
            ints(|a, b| {
                let q = sdiv(a, b)?;
                Some(if q.mul(b) != a && a.is_negative() != b.is_negative() { q.sub(ApInt::new(a.width, 1)) } else { q })
            }),
        )
    }
}

impl<'a> Fold<'a> for arith::RemUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return zero(ctx, self.result);
        }
        binary(ctx, c, self.result, ints(ApInt::urem))
    }
}

impl<'a> Fold<'a> for arith::RemSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_one) {
            return zero(ctx, self.result);
        }
        binary(ctx, c, self.result, ints(ApInt::srem))
    }
}

// ---- 位运算 ----

/// `v` 是 `xori(x, -1)`（即 `~x`）时取出它：(x, 那个 -1 常量值)
fn not_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(ValueId, ValueId)> {
    let x = def::<arith::XOrI>(ssa, v)?;
    int_of(ssa, x.rhs)?.is_all_ones().then_some((x.lhs, x.rhs))
}

impl<'a> Fold<'a> for arith::AndI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        match int_at(ctx, c, 1) {
            Some(b) if b.is_zero() => return value(self.rhs),
            Some(b) if b.is_all_ones() => return value(self.lhs),
            _ => {}
        }
        // x & ~x → 0
        if not_of(ssa, self.rhs).is_some_and(|(x, _)| x == self.lhs) || not_of(ssa, self.lhs).is_some_and(|(x, _)| x == self.rhs) {
            return zero(ctx, self.result);
        }
        // andi(andi(x, y), y) → andi(x, y)（两边任一是 andi，另一边是它的操作数）
        for (prev, other) in [(self.lhs, self.rhs), (self.rhs, self.lhs)] {
            if let Some(p) = def::<arith::AndI>(ssa, prev)
                && (other == p.lhs || other == p.rhs)
            {
                return value(prev);
            }
        }
        binary(ctx, c, self.result, ints(|a, b| Some(a.and(b))))
    }
}

impl<'a> Fold<'a> for arith::OrI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        match int_at(ctx, c, 1) {
            Some(b) if b.is_zero() => return value(self.lhs),
            Some(b) if b.is_all_ones() => return one(Folded::Attr(c[1]?.clone())),
            _ => {}
        }
        // x | ~x → -1（取 xori 的那个 -1）
        if let Some((x, ones)) = not_of(ssa, self.rhs)
            && x == self.lhs
        {
            return value(ones);
        }
        if let Some((x, ones)) = not_of(ssa, self.lhs)
            && x == self.rhs
        {
            return value(ones);
        }
        binary(ctx, c, self.result, ints(|a, b| Some(a.or(b))))
    }
}

impl<'a> Fold<'a> for arith::XOrI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if int_at(ctx, c, 1).is_some_and(ApInt::is_zero) {
            return value(self.lhs);
        }
        if self.lhs == self.rhs {
            return zero(ctx, self.result);
        }
        // xori(xori(x, a), a) → x，各种摆法
        if let Some(p) = def::<arith::XOrI>(ssa, self.lhs) {
            if p.rhs == self.rhs {
                return value(p.lhs);
            }
            if p.lhs == self.rhs {
                return value(p.rhs);
            }
        }
        if let Some(p) = def::<arith::XOrI>(ssa, self.rhs) {
            if p.rhs == self.lhs {
                return value(p.lhs);
            }
            if p.lhs == self.lhs {
                return value(p.rhs);
            }
        }
        binary(ctx, c, self.result, ints(|a, b| Some(a.xor(b))))
    }
}

/// 移位：移 0 位 → x；移位量不小于位宽时结果是 poison，不折叠
fn shift(ctx: &Context, lhs: ValueId, out: Ty, c: &[Option<Attr>], f: fn(ApInt, u32) -> ApInt) -> Option<Vec<Folded>> {
    if int_at(ctx, c, 1).is_some_and(ApInt::is_zero) {
        return value(lhs);
    }
    binary(ctx, c, out, ints(|a, b| (b.unsigned() < u128::from(b.width)).then(|| f(a, b.unsigned() as u32))))
}

impl<'a> Fold<'a> for arith::ShLI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        shift(ctx, self.lhs, self.result, c, ApInt::shl)
    }
}

impl<'a> Fold<'a> for arith::ShRUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        shift(ctx, self.lhs, self.result, c, ApInt::lshr)
    }
}

impl<'a> Fold<'a> for arith::ShRSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        shift(ctx, self.lhs, self.result, c, ApInt::ashr)
    }
}

// ---- 最大最小 ----

/// 整数最大最小：x 与自己 → x；右边是吸收元 `absorb` → 右边；是单位元 `ident` → x；否则两边常量用 `pick` 选
struct MinMax {
    absorb: fn(ApInt) -> bool,
    ident: fn(ApInt) -> bool,
    /// a 是否胜出
    a_wins: fn(ApInt, ApInt) -> bool}

impl MinMax {
    fn fold(&self, ctx: &Context, lhs: ValueId, rhs: ValueId, out: Ty, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if lhs == rhs {
            return value(rhs);
        }
        match int_at(ctx, c, 1) {
            Some(b) if (self.absorb)(b) => return value(rhs),
            Some(b) if (self.ident)(b) => return value(lhs),
            _ => {}
        }
        binary(ctx, c, out, ints(|a, b| Some(if (self.a_wins)(a, b) { a } else { b })))
    }
}

fn is_smax(x: ApInt) -> bool {
    x == ApInt::signed_max(x.width)
}

impl<'a> Fold<'a> for arith::MaxSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        MinMax {
            absorb: is_smax,
            ident: ApInt::is_signed_min,
            a_wins: |a, b| a.scmp(b) != Ordering::Less}
        .fold(ctx, self.lhs, self.rhs, self.result, c)
    }
}

impl<'a> Fold<'a> for arith::MinSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        MinMax {
            absorb: ApInt::is_signed_min,
            ident: is_smax,
            a_wins: |a, b| a.scmp(b) != Ordering::Greater}
        .fold(ctx, self.lhs, self.rhs, self.result, c)
    }
}

impl<'a> Fold<'a> for arith::MaxUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        MinMax {
            absorb: ApInt::is_all_ones,
            ident: ApInt::is_zero,
            a_wins: |a, b| a.ucmp(b) != Ordering::Less}
        .fold(ctx, self.lhs, self.rhs, self.result, c)
    }
}

impl<'a> Fold<'a> for arith::MinUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        MinMax {
            absorb: ApInt::is_zero,
            ident: ApInt::is_all_ones,
            a_wins: |a, b| a.ucmp(b) != Ordering::Greater}
        .fold(ctx, self.lhs, self.rhs, self.result, c)
    }
}

// ---- 整数比较、选择 ----

fn cmpi(p: CmpIPredicate, a: ApInt, b: ApInt) -> bool {
    use CmpIPredicate::*;
    let (s, u) = (a.scmp(b), a.ucmp(b));
    match p {
        eq => a == b,
        ne => a != b,
        slt => s == Ordering::Less,
        sle => s != Ordering::Greater,
        sgt => s == Ordering::Greater,
        sge => s != Ordering::Less,
        ult => u == Ordering::Less,
        ule => u != Ordering::Greater,
        ugt => u == Ordering::Greater,
        uge => u != Ordering::Less}
}

pub(super) fn bool_scalar(b: bool) -> Scalar {
    Scalar::Int(ApInt::new(1, i128::from(b)))
}

fn is_i1(ctx: &Context, ty: Ty) -> bool {
    matches!(ctx.ty_data(ctx.elem(ty)), TypeData::Integer { width: 1, .. })
}

impl<'a> Fold<'a> for arith::CmpI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        use CmpIPredicate::*;
        // 与自己比：eq / sle / sge / ule / uge 为真，其余为假
        if self.lhs == self.rhs {
            return filled(ctx, bool_scalar(matches!(self.predicate, eq | sle | sge | ule | uge)), self.result);
        }
        match int_at(ctx, c, 1) {
            Some(b) if b.is_zero() && self.predicate == ne => {
                // extsi / extui(x: i1) != 0 → x；x: i1 != 0 → x
                let ext = def::<arith::ExtSI>(ssa, self.lhs).map(|e| e.input).or_else(|| def::<arith::ExtUI>(ssa, self.lhs).map(|e| e.input));
                if let Some(x) = ext
                    && is_i1(ctx, ssa.value(x).ty())
                {
                    return value(x);
                }
                if is_i1(ctx, ssa.value(self.lhs).ty()) {
                    return value(self.lhs);
                }
            }
            // x: i1 == 1 → x
            Some(b) if b.is_one() && self.predicate == eq && is_i1(ctx, ssa.value(self.lhs).ty()) => return value(self.lhs),
            _ => {}
        }
        // 左边是常量时右边必然也是（常量已由 fold_in_place 挪到右边）
        konst(ctx, c, 0)?;
        let p = self.predicate;
        binary(ctx, c, self.result, ints(move |a, b| Some(ApInt::new(1, i128::from(cmpi(p, a, b))))))
    }

    /// 常量挪到右边，谓词随之对调（不是取反）
    fn fold_in_place(&self, _: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Self> {
        use CmpIPredicate::*;
        if c.first()?.is_none() || c.get(1)?.is_some() {
            return None;
        }
        let predicate = match self.predicate {
            slt => sgt,
            sgt => slt,
            sle => sge,
            sge => sle,
            ult => ugt,
            ugt => ult,
            ule => uge,
            uge => ule,
            p @ (eq | ne) => p};
        Some(Self {
            predicate,
            lhs: self.rhs,
            rhs: self.lhs,
            ..self.clone()
        })
    }
}

impl<'a> Fold<'a> for arith::Select {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let (t, f) = (self.true_value, self.false_value);
        if t == f {
            return value(t);
        }
        match int_at(ctx, c, 0) {
            Some(b) if b.is_one() => return value(t),
            Some(b) if b.is_zero() => return value(f),
            _ => {}
        }
        // 一边整个是 poison：取另一边（在常量条件之后，同 MLIR）
        if is_poison(ctx, c, 1) {
            return value(f);
        }
        if is_poison(ctx, c, 2) {
            return value(t);
        }
        // select(c, true, false) → c（结果是 i1 标量）
        if self.result == mlircontext::Ty::I1
            && int_at(ctx, c, 1).is_some_and(ApInt::is_one)
            && int_at(ctx, c, 2).is_some_and(ApInt::is_zero)
        {
            return value(self.condition);
        }
        // select(cmpi eq/ne(a, b), a, b)：eq 取 b，ne 取 a
        if let Some(cmp) = def::<arith::CmpI>(ssa, self.condition)
            && matches!(cmp.predicate, CmpIPredicate::eq | CmpIPredicate::ne)
            && ((cmp.lhs == t && cmp.rhs == f) || (cmp.rhs == t && cmp.lhs == f))
        {
            return value(if cmp.predicate == CmpIPredicate::ne { t } else { f });
        }
        // 三个都是元素常量：逐元素选
        let (cond, tv, fv) = (konst(ctx, c, 0)?, konst(ctx, c, 1)?, konst(ctx, c, 2)?);
        if !(cond.elements && tv.elements && fv.elements) {
            return None;
        }
        let values = (0..ctx.element_count(tv.ty)?)
            .map(|i| Some(if cond.at(i).int()?.is_zero() { fv.at(i) } else { tv.at(i) }))
            .collect::<Option<Vec<_>>>()?;
        attr(ctx, Const { ty: tv.ty, values, elements: true })
    }
}

// ---- 整数扩展、截断、index 转换 ----

impl<'a> Fold<'a> for arith::ExtSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = Shaped::int_width_of(ctx.elem(self.out), ctx).map(|w| w.0)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Int(s.int()?.sext(w))))
    }

    /// extsi(extsi(x)) → extsi(x)
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let inner = def::<arith::ExtSI>(ssa, self.input)?;
        Some(Self { input: inner.input, ..self.clone() })
    }
}

impl<'a> Fold<'a> for arith::ExtUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = Shaped::int_width_of(ctx.elem(self.out), ctx).map(|w| w.0)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Int(s.int()?.zext(w))))
    }

    /// extui(extui(x)) → extui(x)
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let inner = def::<arith::ExtUI>(ssa, self.input)?;
        Some(Self { input: inner.input, ..self.clone() })
    }
}

/// `v` 由 extsi / extui 定义时取出被扩展的值
fn ext_source(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ValueId> {
    def::<arith::ExtUI>(ssa, v).map(|e| e.input).or_else(|| def::<arith::ExtSI>(ssa, v).map(|e| e.input))
}

impl<'a> Fold<'a> for arith::TruncI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // trunci(ext(x)) → x（x 的元素类型就是结果的）
        if let Some(x) = ext_source(ssa, self.input)
            && ctx.elem(ssa.value(x).ty()) == ctx.elem(self.out)
        {
            return value(x);
        }
        let w = Shaped::int_width_of(ctx.elem(self.out), ctx).map(|w| w.0)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Int(s.int()?.trunc(w))))
    }

    /// trunci(ext(x)) → trunci(x)（x 比结果宽）；trunci(trunci(x)) → trunci(x)
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        if let Some(x) = ext_source(ssa, self.input) {
            return (Shaped::int_width_of(ctx.elem(ssa.value(x).ty()), ctx).map(|w| w.0)? > Shaped::int_width_of(ctx.elem(self.out), ctx).map(|w| w.0)?).then(|| Self { input: x, ..self.clone() });
        }
        let inner = def::<arith::TruncI>(ssa, self.input)?;
        Some(Self { input: inner.input, ..self.clone() })
    }
}

/// index_cast 的位宽：整数是自己的位宽，`index` 为 64
fn cast_width(ctx: &Context, ty: Ty) -> u32 {
    match ctx.ty_data(ctx.elem(ty)) {
        TypeData::Integer { width, .. } => *width,
        _ => 64}
}

/// index_cast(index_cast(x)) → x：x 与结果同类型，且中间类型不比 x 窄
fn cast_round_trip(ssa: &StaticSingleAssignment<'_>, mid: ValueId, inner_input: ValueId, out: Ty) -> Option<Vec<Folded>> {
    let ctx = ssa.ctx();
    let x_ty = ssa.value(inner_input).ty();
    (x_ty == out && cast_width(ctx, ssa.value(mid).ty()) >= cast_width(ctx, x_ty)).then_some(())?;
    value(inner_input)
}

impl<'a> Fold<'a> for arith::IndexCast {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = cast_width(ctx, self.out);
        if let Some(r) = unary(ctx, c, self.out, |s| {
            let a = s.int()?;
            Some(Scalar::Int(if w > a.width { a.sext(w) } else { a.trunc(w) }))
        }) {
            return Some(r);
        }
        let inner = def::<arith::IndexCast>(ssa, self.input)?;
        cast_round_trip(ssa, self.input, inner.input, self.out)
    }
}

impl<'a> Fold<'a> for arith::IndexCastUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = cast_width(ctx, self.out);
        if let Some(r) = unary(ctx, c, self.out, |s| {
            let a = s.int()?;
            Some(Scalar::Int(if w > a.width { a.zext(w) } else { a.trunc(w) }))
        }) {
            return Some(r);
        }
        let inner = def::<arith::IndexCastUI>(ssa, self.input)?;
        cast_round_trip(ssa, self.input, inner.input, self.out)
    }
}

// ---- 浮点算术 ----

/// 浮点二元算术的种类（定向舍入要知道真值落在哪一侧）
#[derive(Clone, Copy, PartialEq, Eq)]
enum FloatOp {
    Add,
    Sub,
    Mul,
    Div}

impl FloatOp {
    /// 就近取偶的结果（宿主的浮点运算）
    fn nearest(self, a: ApFloat, b: ApFloat) -> ApFloat {
        match self {
            FloatOp::Add => a.add(b),
            FloatOp::Sub => a.sub(b),
            FloatOp::Mul => a.mul(b),
            FloatOp::Div => a.div(b)}
    }

    /// f64 里的结果 `r`、误差 `e`（真值 = r + e）以及 `e` 的符号；`r` 不是有限值返回 `None`。
    /// 加减用 TwoSum、乘用 fma 得到精确误差；除法的 `e` 只有符号可用（`a - r·b` 的符号乘上 `b` 的符号）
    fn exact_side(self, a: f64, b: f64) -> Option<(f64, f64, Ordering)> {
        let b = if self == FloatOp::Sub { -b } else { b };
        let (r, e) = match self {
            FloatOp::Add | FloatOp::Sub => {
                let r = a + b;
                let bb = r - a;
                (r, (a - (r - bb)) + (b - bb))
            }
            FloatOp::Mul => {
                let r = a * b;
                (r, a.mul_add(b, -r))
            }
            FloatOp::Div => {
                let r = a / b;
                let rem = (-r).mul_add(b, a);
                (r, if b < 0.0 { -rem } else { rem })
            }
        };
        if !r.is_finite() || e.is_nan() {
            return None;
        }
        Some((r, e, e.partial_cmp(&0.0)?))
    }
}

/// 能定向舍入的格式：IEEE 的 f16 / bf16 / f32 / f64（位模式相邻就是值相邻）
fn directed_ok(kind: FloatKind) -> bool {
    matches!(kind, FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64)
}

/// 向 +∞ 走一个 ulp（`x` 不是 NaN、不是 +∞）
fn next_up(x: ApFloat) -> ApFloat {
    let bits = if x.is_zero() {
        1
    } else if x.is_negative() {
        x.bits - 1
    } else {
        x.bits + 1
    };
    ApFloat { kind: x.kind, bits }
}

/// 向 -∞ 走一个 ulp（`x` 不是 NaN、不是 -∞）
fn next_down(x: ApFloat) -> ApFloat {
    next_up(x.neg()).neg()
}

/// 按舍入方式 `rm` 算 `a op b`；算不准（f80 等格式、f64 溢出时的定向舍入）返回 `None`。
/// 先在 f64 里算出结果和真值所在的一侧，再就近取偶舍到目标格式，最后按方向修正一个 ulp
fn round_with(op: FloatOp, a: ApFloat, b: ApFloat, rm: Option<RoundingMode>) -> Option<ApFloat> {
    let q = op.nearest(a, b);
    let rm = rm.unwrap_or(RoundingMode::to_nearest_even);
    if rm == RoundingMode::to_nearest_even || q.is_nan() || a.is_nan() || b.is_nan() || a.is_inf() || b.is_inf() {
        return Some(q);
    }
    if !directed_ok(q.kind) {
        return None;
    }
    let (x, y) = (a.to_f64(), b.to_f64());
    let (r, err, e) = op.exact_side(x, y)?;
    // 精确的零：加减里异号相加得零时，只有 downward 给 -0（IEEE 754 6.3）
    if r == 0.0 && e == Ordering::Equal {
        if matches!(op, FloatOp::Add | FloatOp::Sub) && !(a.is_zero() && b.is_zero() && a.is_negative() == (b.is_negative() != (op == FloatOp::Sub))) {
            return ApFloat::from_f64(q.kind, if rm == RoundingMode::downward { -0.0 } else { 0.0 });
        }
        return Some(q);
    }
    // 真值与 q 的关系：q 比真值大为 Greater
    let qf = q.to_f64();
    let side = match qf.partial_cmp(&r)? {
        Ordering::Equal => e.reverse(),
        o => o};
    let up = || if q.is_inf() && !q.is_negative() { q } else { next_up(q) };
    let down = || if q.is_inf() && q.is_negative() { q } else { next_down(q) };
    Some(match (rm, side) {
        (_, Ordering::Equal) => q,
        (RoundingMode::upward, Ordering::Less) => up(),
        (RoundingMode::downward, Ordering::Greater) => down(),
        (RoundingMode::toward_zero, Ordering::Greater) if qf > 0.0 => down(),
        (RoundingMode::toward_zero, Ordering::Less) if qf < 0.0 => up(),
        (RoundingMode::upward | RoundingMode::downward | RoundingMode::toward_zero | RoundingMode::to_nearest_even, _) => q,
        // nearest_away 只在恰好平局（真值在 q 与相邻值的正中）时与就近取偶不同，平局取绝对值大的。
        // 窄格式：f64 的 r 正好是中点且没有误差；f64：误差正好半个 ulp（除法的商不会正好落在 f64 的中点上）
        (RoundingMode::to_nearest_away, _) => {
            let n = if side == Ordering::Less { up() } else { down() };
            let half = (n.to_f64() - qf) / 2.0;
            let tie = (r - qf == half && err == 0.0) || (op != FloatOp::Div && r == qf && err == half);
            if tie && n.to_f64().abs() > qf.abs() { n } else { q }
        }
    })
}

fn is_neg_zero(x: ApFloat) -> bool {
    x.is_zero() && x.is_negative()
}

fn is_pos_zero(x: ApFloat) -> bool {
    x.is_zero() && !x.is_negative()
}

fn is_one(x: ApFloat) -> bool {
    x.to_f64() == 1.0
}

/// 浮点二元算术：右边满足 `ident` → x；否则两边常量按舍入方式 `rm` 算
fn float_arith(ctx: &Context, lhs: ValueId, out: Ty, rm: Option<RoundingMode>, c: &[Option<Attr>], ident: fn(ApFloat) -> bool, op: FloatOp) -> Option<Vec<Folded>> {
    if float_at(ctx, c, 1).is_some_and(ident) {
        return value(lhs);
    }
    binary(ctx, c, out, floats(|a, b| round_with(op, a, b, rm)))
}

impl<'a> Fold<'a> for arith::AddF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // x + -0.0 → x
        float_arith(ctx, self.lhs, self.result, self.roundingmode, c, is_neg_zero, FloatOp::Add)
    }
}

impl<'a> Fold<'a> for arith::SubF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // x - +0.0 → x
        float_arith(ctx, self.lhs, self.result, self.roundingmode, c, is_pos_zero, FloatOp::Sub)
    }
}

impl<'a> Fold<'a> for arith::MulF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // x * 1.0 → x；nnan + nsz 下 x * ±0.0 → 右边
        if float_at(ctx, c, 1).is_some_and(is_one) {
            return value(self.lhs);
        }
        if has_flags(&self.fastmath, &["nnan", "nsz"]) && float_at(ctx, c, 1).is_some_and(ApFloat::is_zero) {
            return value(self.rhs);
        }
        float_arith(ctx, self.lhs, self.result, self.roundingmode, c, |_| false, FloatOp::Mul)
    }
}

impl<'a> Fold<'a> for arith::DivF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // x / 1.0 → x
        float_arith(ctx, self.lhs, self.result, self.roundingmode, c, is_one, FloatOp::Div)
    }
}

impl<'a> Fold<'a> for arith::RemF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // fmod：结果精确，与舍入方式无关
        binary(ctx, c, self.result, floats(|a, b| Some(a.binary(b, |x, y| x % y, |x, y| x % y))))
    }
}

impl<'a> Fold<'a> for arith::NegF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // negf(negf(x)) → x
        if let Some(inner) = def::<arith::NegF>(ssa, self.operand) {
            return value(inner.operand);
        }
        unary(ctx, c, self.result, |s| Some(Scalar::Float(s.float()?.neg())))
    }
}

// ---- 浮点最大最小（LLVM 的 maxnum / minnum / maximum / minimum） ----

fn is_signaling(x: ApFloat) -> bool {
    x.is_nan() && x.quieted() != x
}

/// 大小比较；±0 不同号时 `+0` 大
fn zeros(a: ApFloat, b: ApFloat) -> Option<bool> {
    (a.is_zero() && b.is_zero() && a.is_negative() != b.is_negative()).then_some(b.is_negative())
}

fn less(a: ApFloat, b: ApFloat) -> bool {
    a.compare(b) == Some(Ordering::Less)
}

/// maxnum：NaN 当缺席；signaling NaN 变 quiet
fn maxnum(a: ApFloat, b: ApFloat) -> ApFloat {
    if is_signaling(a) {
        return a.quieted();
    }
    if is_signaling(b) {
        return b.quieted();
    }
    if a.is_nan() {
        return b;
    }
    if b.is_nan() {
        return a;
    }
    match zeros(a, b) {
        Some(a_big) => {
            if a_big {
                a
            } else {
                b
            }
        }
        None => {
            if less(a, b) {
                b
            } else {
                a
            }
        }
    }
}

fn minnum(a: ApFloat, b: ApFloat) -> ApFloat {
    if is_signaling(a) {
        return a.quieted();
    }
    if is_signaling(b) {
        return b.quieted();
    }
    if a.is_nan() {
        return b;
    }
    if b.is_nan() {
        return a;
    }
    match zeros(a, b) {
        Some(a_big) => {
            if a_big {
                b
            } else {
                a
            }
        }
        None => {
            if less(b, a) {
                b
            } else {
                a
            }
        }
    }
}

/// maximum：NaN 传播
fn maximum(a: ApFloat, b: ApFloat) -> ApFloat {
    if a.is_nan() {
        return a.quieted();
    }
    if b.is_nan() {
        return b.quieted();
    }
    maxnum(a, b)
}

fn minimum(a: ApFloat, b: ApFloat) -> ApFloat {
    if a.is_nan() {
        return a.quieted();
    }
    if b.is_nan() {
        return b.quieted();
    }
    minnum(a, b)
}

/// 浮点最大最小：x 与自己 → x；右边满足 `ident` → x；否则两边常量用 `f` 算
fn float_minmax(ctx: &Context, lhs: ValueId, rhs: ValueId, out: Ty, c: &[Option<Attr>], ident: fn(ApFloat) -> bool, f: fn(ApFloat, ApFloat) -> ApFloat) -> Option<Vec<Folded>> {
    if lhs == rhs {
        return value(rhs);
    }
    if float_at(ctx, c, 1).is_some_and(ident) {
        return value(lhs);
    }
    binary(ctx, c, out, floats(|a, b| Some(f(a, b))))
}

impl<'a> Fold<'a> for arith::MaxNumF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        float_minmax(ctx, self.lhs, self.rhs, self.result, c, ApFloat::is_nan, maxnum)
    }
}

impl<'a> Fold<'a> for arith::MinNumF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        float_minmax(ctx, self.lhs, self.rhs, self.result, c, ApFloat::is_nan, minnum)
    }
}

impl<'a> Fold<'a> for arith::MaximumF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // maximumf(x, -inf) → x
        float_minmax(ctx, self.lhs, self.rhs, self.result, c, |x| x.is_inf() && x.is_negative(), maximum)
    }
}

impl<'a> Fold<'a> for arith::MinimumF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // minimumf(x, +inf) → x
        float_minmax(ctx, self.lhs, self.rhs, self.result, c, |x| x.is_inf() && !x.is_negative(), minimum)
    }
}

// ---- 浮点比较 ----

fn cmpf(p: CmpFPredicate, a: ApFloat, b: ApFloat) -> bool {
    use CmpFPredicate::*;
    let o = a.compare(b);
    let (lt, eq, gt, un) = (o == Some(Ordering::Less), o == Some(Ordering::Equal), o == Some(Ordering::Greater), o.is_none());
    match p {
        AlwaysFalse => false,
        oeq => eq,
        ogt => gt,
        oge => gt || eq,
        olt => lt,
        ole => lt || eq,
        one => !un && !eq,
        ord => !un,
        ueq => un || eq,
        ugt => un || gt,
        uge => un || gt || eq,
        ult => un || lt,
        ule => un || lt || eq,
        une => !eq,
        uno => un,
        AlwaysTrue => true}
}

impl<'a> Fold<'a> for arith::CmpF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // 只折标量；一边是 NaN 时两边都当 NaN
        let scalar = |i| konst(c, i).filter(|k| !k.elements).and_then(|k| k.values[0].float());
        let (mut a, mut b) = (scalar(0), scalar(1));
        if let Some(x) = a.filter(|x| x.is_nan()) {
            b = Some(x);
        }
        if let Some(x) = b.filter(|x| x.is_nan()) {
            a = Some(x);
        }
        one(Folded::Attr(ctx.attr(AttrData::Bool(cmpf(self.predicate, a?, b?)))))
    }
}

// ---- 整数与浮点互转、浮点扩展截断 ----

/// 整数（数学值 `neg ? -m : m`）就近取偶转成 `kind` 的浮点。先按"向奇数舍入"压到 53 位再转，避免两次舍入出错
pub(in crate::behaviors) fn int_to_float(neg: bool, m: u128, kind: FloatKind) -> Option<ApFloat> {
    let bits = 128 - m.leading_zeros();
    let x = if kind == FloatKind::F64 || bits <= 53 {
        m as f64
    } else {
        let shift = bits - 53;
        let sticky = m & ((1u128 << shift) - 1) != 0;
        let t = (m >> shift) | u128::from(sticky);
        (t as f64) * 2f64.powi(shift as i32)
    };
    ApFloat::from_f64(kind, if neg { -x } else { x })
}

/// 浮点向零截成 `w` 位整数；NaN、无穷、超出范围（转换"无效"）返回 `None`
pub(in crate::behaviors) fn float_to_int(x: ApFloat, w: u32, signed: bool) -> Option<ApInt> {
    let v = x.to_f64();
    if !v.is_finite() || w > 127 {
        return None;
    }
    let t = libm_trunc(v);
    let (lo, hi) = if signed {
        (-(2f64.powi(w as i32 - 1)), 2f64.powi(w as i32 - 1))
    } else {
        (0.0, 2f64.powi(w as i32))
    };
    (t >= lo && t < hi).then(|| ApInt::new(w, t as i128))
}

/// 向零取整（no_std 下没有 `f64::trunc`）
fn libm_trunc(v: f64) -> f64 {
    if v.abs() >= 2f64.powi(52) { v } else { (v as i128) as f64 }
}

impl<'a> Fold<'a> for arith::SIToFP {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let kind = float_kind(ctx, self.out)?;
        unary(ctx, c, self.out, |s| {
            let a = s.int()?;
            let v = a.signed();
            Some(Scalar::Float(int_to_float(v < 0, v.unsigned_abs(), kind)?))
        })
    }
}

impl<'a> Fold<'a> for arith::UIToFP {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let kind = float_kind(ctx, self.out)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Float(int_to_float(false, s.int()?.unsigned(), kind)?)))
    }
}

impl<'a> Fold<'a> for arith::FPToSI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = Shaped::int_width_of(ctx.elem(self.out), ctx).map(|w| w.0)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Int(float_to_int(s.float()?, w, true)?)))
    }
}

impl<'a> Fold<'a> for arith::FPToUI {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = Shaped::int_width_of(ctx.elem(self.out), ctx).map(|w| w.0)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Int(float_to_int(s.float()?, w, false)?)))
    }
}

/// 精确地转成 `kind`；会丢信息（舍入、溢出）返回 `None`（MLIR 的 `convertFloatValue`）
fn convert_exact(x: ApFloat, kind: FloatKind) -> Option<ApFloat> {
    let r = x.convert(kind)?;
    (r.to_f64() == x.to_f64() || (x.is_nan() && r.is_nan())).then_some(r)
}

impl<'a> Fold<'a> for arith::ExtF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // extf(truncf(x)) → x：x 与结果同类型，且两个 op 都带 contract
        if let Some(t) = def::<arith::TruncF>(ssa, self.input)
            && ssa.value(t.input).ty() == self.out
            && has_flags(&t.fastmath, &["contract"])
            && has_flags(&self.fastmath, &["contract"])
        {
            return value(t.input);
        }
        let kind = float_kind(ctx, self.out)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Float(convert_exact(s.float()?, kind)?)))
    }
}

/// `a` 的每个值都能被 `b` 精确表示（LLVM 的 `isRepresentableBy`；只列常用格式，其余保守地答否）
fn representable_by(a: FloatKind, b: FloatKind) -> bool {
    use FloatKind::*;
    a == b || matches!((a, b), (F16 | BF16 | TF32, F32 | F64) | (F32, F64))
}

impl<'a> Fold<'a> for arith::TruncF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // truncf(extf(x)) → x：x 的元素类型就是结果的
        if let Some(e) = def::<arith::ExtF>(ssa, self.input)
            && let (Some(src), Some(mid)) = (float_kind(ctx, ssa.value(e.input).ty()), float_kind(ctx, e.out))
            && representable_by(src, mid)
            && ctx.elem(ssa.value(e.input).ty()) == ctx.elem(self.out)
        {
            return value(e.input);
        }
        // 只折精确的截断（与舍入方式无关）
        let kind = float_kind(ctx, self.out)?;
        unary(ctx, c, self.out, |s| {
            let x = s.float()?;
            (!x.is_nan()).then_some(())?;
            Some(Scalar::Float(convert_exact(x, kind)?))
        })
    }

    /// truncf(extf(x)) → truncf(x)：x 比结果宽
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        let e = def::<arith::ExtF>(ssa, self.input)?;
        let (src, mid) = (float_kind(ctx, ssa.value(e.input).ty())?, float_kind(ctx, e.out)?);
        let wider = ctx.bit_width(ssa.value(e.input).ty())? > ctx.bit_width(self.out)?;
        (representable_by(src, mid) && wider).then(|| Self { input: e.input, ..self.clone() })
    }
}

impl<'a> Fold<'a> for arith::ConvertF {
    /// 只折精确的转换（MLIR 的 `convertFloatValue` 丢信息就失败，所以舍入方式不起作用）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let kind = float_kind(ctx, self.out)?;
        unary(ctx, c, self.out, |s| Some(Scalar::Float(convert_exact(s.float()?, kind)?)))
    }
}

/// 最小的正规格数；格式不在表里返回 `None`
pub(super) fn min_normal(kind: FloatKind) -> Option<f64> {
    Some(match kind {
        FloatKind::F16 => 2f64.powi(-14),
        FloatKind::BF16 | FloatKind::TF32 | FloatKind::F32 => 2f64.powi(-126),
        FloatKind::F64 => f64::MIN_POSITIVE,
        _ => return None})
}

impl<'a> Fold<'a> for arith::FlushDenormals {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // flush_denormals(flush_denormals(x)) → flush_denormals(x)
        if def::<arith::FlushDenormals>(ssa, self.operand).is_some() {
            return value(self.operand);
        }
        // 非规格数 → 同号的零
        let min = min_normal(float_kind(ctx, self.result)?)?;
        unary(ctx, c, self.result, |s| {
            let x = s.float()?;
            let f = x.to_f64();
            let denormal = f != 0.0 && f.abs() < min;
            Some(Scalar::Float(if denormal { ApFloat::from_f64(x.kind, if x.is_negative() { -0.0 } else { 0.0 })? } else { x }))
        })
    }
}

// ---- bitcast ----

/// 按位重解释成 `out` 的元素类型
fn bitcast_scalar(ctx: &Context, s: Scalar, out: Ty) -> Option<Scalar> {
    let bits = match s {
        Scalar::Int(i) => i.bits(),
        Scalar::Float(f) => u128::from(f.bits),
        _ => return None};
    Some(match ctx.ty_data(out) {
        TypeData::Float(kind) => Scalar::Float(ApFloat::from_bits(*kind, u64::try_from(bits).ok()?)?),
        t => Scalar::Int(ApInt::from_bits(Shaped::int_width_of(t, ctx)?.0, bits))})
}

impl<'a> Fold<'a> for arith::Bitcast {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // 输入输出类型相同（MLIR 在 CastOpInterface 一层折掉）
        if ssa.value(self.input).ty() == self.out {
            return value(self.input);
        }
        // 常量（标量、dense 元素）逐元素按位重解释；poison → poison
        let elem = ctx.elem(self.out).clone();
        unary(ctx, c, self.out, |s| bitcast_scalar(ctx, s, elem))
    }
}
