//! 浮点标量（`f32` / `f64`）的选指令规则：四则运算、取负、比较、选择、与整数的转换、精度转换、位转换、常量、
//! `zero` / `poison` / `undef`。不是 pass。
//!
//! 具体发哪条指令由目标的 [`FIsel`] 给（x86 SSE2 的 `ss` / `sd`，aarch64 的 `s` / `d` 寄存器）；这里写与目标无关的部分：
//! - 整数转浮点前按位宽扩展（`i1` 有符号时 1 即 -1，无符号窄整数零扩展，64 位与有符号的不动），浮点转整数后窄于 64 位的
//!   结果按约定补符号扩展（`i1` 取最低位）；
//! - `fcmp` 的两个条件（如 x86 的 `oeq` = e 且 np、aarch64 的 `one` = mi 或 gt）各取一次再相与 / 相或；只要一个条件、
//!   且只被同块的 `cond_br` 用一次的留给 `cond_br`（[`fcmp_single`]）；
//! - 浮点常量的原文换成位（[`float_bits`]），位经通用寄存器搬进浮点寄存器。

use core::marker::PhantomData;

use mlircontext::{Attribute, FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use super::super::Cast;
use super::{Isel, IselTarget, R, fused_into_branch};
use crate::{Rewriter, Rule, RuleTable};

/// 浮点二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum FBin {
    Add,
    Sub,
    Mul,
    Div,
}

/// `fcmp` 之后取值的条件：条件码、第二个条件码（与第一个相与 / 相或，见 `and`）、是否对调两个操作数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct FCond {
    pub cc: u8,
    pub second: Option<u8>,
    pub swap: bool,
    /// 两个条件相与（否则相或）
    pub and: bool,
}

/// 发射器的浮点基本指令；`double` 为 `f64`，否则 `f32`
pub(in super::super) trait FIsel<'s, 'a> {
    /// `fcmp` 谓词的条件；`false` / `true` 为 `None`
    fn fcond(p: FCmpPredicate) -> Option<FCond>;
    fn fbin(&mut self, k: FBin, double: bool, a: ValueId, b: ValueId) -> ValueId;
    fn fneg(&mut self, double: bool, a: ValueId) -> ValueId;
    /// 位 `bits` 放进浮点寄存器（`f32` 用低 32 位）
    fn fbits(&mut self, double: bool, bits: i64) -> ValueId;
    /// 比较 `a`、`b`，结果是标志
    fn fcmp(&mut self, double: bool, a: ValueId, b: ValueId) -> ValueId;
    /// 条件 `c`（0 / 1）成立取 `t`，否则 `f`
    fn fselect(&mut self, double: bool, c: ValueId, t: ValueId, f: ValueId) -> ValueId;
    /// 整数转浮点；`a` 是已按约定扩展到 64 位的 `w` 位整数
    fn int_to_fp(&mut self, double: bool, signed: bool, w: u32, a: ValueId) -> ValueId;
    /// 浮点转 `w` 位整数（向零舍入），结果 64 位，低 `w` 位有效
    fn fp_to_int(&mut self, double: bool, signed: bool, w: u32, a: ValueId) -> ValueId;
    /// 精度转换到 `double`（`f32` → `f64` 或反之）
    fn fp_convert(&mut self, to_double: bool, a: ValueId) -> ValueId;
    /// 浮点寄存器的位搬到通用寄存器（`f32` 为低 32 位）
    fn fp_to_gp(&mut self, double: bool, a: ValueId) -> ValueId;
    /// 通用寄存器的位搬到浮点寄存器
    fn gp_to_fp(&mut self, double: bool, a: ValueId) -> ValueId;
}

/// `t` 是 `f64`（`Some(true)`）/ `f32`（`Some(false)`）；其余浮点、非浮点为 `None`
pub(in super::super) fn fkind(t: &Type<'_>) -> Option<bool> {
    match t {
        Type::Float(FloatKind::F32) => Some(false),
        Type::Float(FloatKind::F64) => Some(true),
        _ => None,
    }
}

/// 浮点常量的原文换成位（`1.5`、`-0.0`、`0x7FC00000`）
pub(in crate::passes) fn float_bits(lit: &str, double: bool) -> Option<i64> {
    let lit = lit.trim();
    if let Some(h) = lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
        return Some(u64::from_str_radix(h, 16).ok()?.cast_signed());
    }
    let x: f64 = lit.parse().ok()?;
    Some(if double { x.to_bits().cast_signed() } else { i64::from((x as f32).to_bits()) })
}

/// 只要一个条件的 `fcmp` 谓词：（条件码, 是否对调）；要两个条件或恒真 / 恒假的为 `None`
pub(in super::super) fn fcmp_single<'s, 'a, E: Isel<'s, 'a>>(p: FCmpPredicate) -> Option<(u8, bool)> {
    E::fcond(p).filter(|c| c.second.is_none()).map(|c| (c.cc, c.swap))
}

/// `fcmp` 的两个操作数比较（`swap` 时对调），返回标志
pub(in super::super) fn fcmp_flags<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, c: &llvm::FCmpOp, swap: bool) -> Option<ValueId> {
    let double = fkind(e.rw().ssa().value(c.lhs).ty())?;
    let (a, b) = (e.get(c.lhs)?, e.get(c.rhs)?);
    let (a, b) = if swap { (b, a) } else { (a, b) };
    Some(e.fcmp(double, a, b))
}

/// 四则运算
struct Arith;

fn fbinary<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: &Type<'_>) -> bool {
    let Some(double) = fkind(res) else { return false };
    let mut e = T::emit(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = e.fbin(k, double, a, b);
    Cast::replace(e.rw(), op, &[v]);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, (Arith, llvm::FAddOp)> {
    type Root = llvm::FAddOp;

    fn rewrite(&self, r: &llvm::FAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary::<T>(rw, op, FBin::Add, r.lhs, r.rhs, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, (Arith, llvm::FSubOp)> {
    type Root = llvm::FSubOp;

    fn rewrite(&self, r: &llvm::FSubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary::<T>(rw, op, FBin::Sub, r.lhs, r.rhs, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, (Arith, llvm::FMulOp)> {
    type Root = llvm::FMulOp;

    fn rewrite(&self, r: &llvm::FMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary::<T>(rw, op, FBin::Mul, r.lhs, r.rhs, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, (Arith, llvm::FDivOp)> {
    type Root = llvm::FDivOp;

    fn rewrite(&self, r: &llvm::FDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary::<T>(rw, op, FBin::Div, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fneg
impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FNegOp> {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(double) = fkind(&r.res) else { return false };
        let mut e = T::emit(rw, op);
        let Some(a) = e.get(r.operand) else { return false };
        let v = e.fneg(double, a);
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// llvm.fcmp：只要一个条件、且只被同一块里的 `cond_br` 用一次时留给 `cond_br`
impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FCmpOp> {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let cond = <T::E<'_, '_, '_> as FIsel<'_, '_>>::fcond(r.predicate);
        if cond.is_some_and(|c| c.second.is_none()) && fused_into_branch(rw, op).is_some() {
            return false;
        }
        let mut e = T::emit(rw, op);
        let v = match cond {
            None => e.li(i64::from(r.predicate == FCmpPredicate::True)),
            Some(c) => {
                let Some(flags) = fcmp_flags(&mut e, r, c.swap) else { return false };
                let x = e.setcc(flags, c.cc);
                match c.second {
                    None => x,
                    Some(c2) => {
                        let y = e.setcc(flags, c2);
                        if c.and { e.and(x, y) } else { e.or(x, y) }
                    }
                }
            }
        };
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// llvm.select（浮点）；整数见 `int.rs`
struct Select;

impl<'a, T: IselTarget> Rule<'a> for R<T, (Select, llvm::SelectOp)> {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(double) = fkind(&r.res) else { return false };
        let mut e = T::emit(rw, op);
        let (Some(c), Some(t), Some(f)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let v = e.fselect(double, c, t, f);
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// 整数转浮点：`signed` 为 `sitofp`
fn int_to_fp<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let Some(w) = T::width_of(rw.ssa().value(arg).ty()) else { return false };
    let Some(double) = fkind(res) else { return false };
    let mut e = T::emit(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let src = match (w, signed) {
        // i1 为 0 / 1：有符号时 1 即 -1
        (1, true) => e.neg(a),
        (1, false) | (64, _) | (_, true) => a,
        (_, false) => e.zext(a, w),
    };
    let v = e.int_to_fp(double, signed, w, src);
    Cast::replace(e.rw(), op, &[v]);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::SIToFPOp> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<T>(rw, op, true, r.arg, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::UIToFPOp> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<T>(rw, op, false, r.arg, &r.res)
    }
}

/// 浮点转整数（向零舍入）：`signed` 为 `fptosi`
fn fp_to_int<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let Some(w) = T::width_of(res) else { return false };
    let Some(double) = fkind(rw.ssa().value(arg).ty()) else { return false };
    let mut e = T::emit(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let v = e.fp_to_int(double, signed, w, a);
    let v = match w {
        1 => e.and_imm(v, 1),
        2..64 => e.sext(v, w),
        _ => v,
    };
    Cast::replace(e.rw(), op, &[v]);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FPToSIOp> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<T>(rw, op, true, r.arg, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FPToUIOp> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<T>(rw, op, false, r.arg, &r.res)
    }
}

/// 精度转换（`fpext` / `fptrunc`）
fn fp_convert<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &Type<'_>) -> bool {
    let (Some(from), Some(to)) = (fkind(rw.ssa().value(arg).ty()), fkind(res)) else { return false };
    if from == to {
        return false;
    }
    let mut e = T::emit(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let v = e.fp_convert(to, a);
    Cast::replace(e.rw(), op, &[v]);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FPExtOp> {
    type Root = llvm::FPExtOp;

    fn rewrite(&self, r: &llvm::FPExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_convert::<T>(rw, op, r.arg, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FPTruncOp> {
    type Root = llvm::FPTruncOp;

    fn rewrite(&self, r: &llvm::FPTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_convert::<T>(rw, op, r.arg, &r.res)
    }
}

/// 标量的寄存器类：通用寄存器（位宽）或浮点（是否 `f64`）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scalar {
    Gp(u32),
    Fp(bool),
}

fn scalar<T: IselTarget>(t: &Type<'_>) -> Option<Scalar> {
    fkind(t).map(Scalar::Fp).or_else(|| T::width_of(t).map(Scalar::Gp))
}

/// llvm.bitcast（标量）：同类寄存器不用指令；整数 ⇄ 浮点搬位（32 位整数取出后补符号扩展）
impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::BitcastOp> {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(from), Some(to)) = (scalar::<T>(rw.ssa().value(r.arg).ty()), scalar::<T>(&r.res)) else { return false };
        let mut e = T::emit(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        let v = match (from, to) {
            (x, y) if x == y => a,
            (Scalar::Gp(32), Scalar::Fp(false)) => e.gp_to_fp(false, a),
            (Scalar::Gp(64), Scalar::Fp(true)) => e.gp_to_fp(true, a),
            (Scalar::Fp(false), Scalar::Gp(32)) => {
                let w = e.fp_to_gp(false, a);
                e.sext(w, 32)
            }
            (Scalar::Fp(true), Scalar::Gp(64)) => e.fp_to_gp(true, a),
            _ => return false,
        };
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// llvm.mlir.constant（浮点）：浮点类型的整数字面量（`0x7FF0000000000000 : f64`）是位型
struct Constant;

impl<'a, T: IselTarget> Rule<'a> for R<T, (Constant, llvm::ConstantOp)> {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(double) = fkind(&r.res) else { return false };
        let (Attribute::Float { lit, .. } | Attribute::Int { lit, .. }) = &r.value else { return false };
        let Some(bits) = float_bits(lit, double) else { return false };
        let mut e = T::emit(rw, op);
        let v = e.fbits(double, bits);
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（浮点）：取 0
fn fzero<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, ty: &Type<'_>) -> bool {
    let Some(double) = fkind(ty) else { return false };
    let mut e = T::emit(rw, op);
    let v = e.fbits(double, 0);
    Cast::replace(e.rw(), op, &[v]);
    true
}

/// `zero` / `poison` / `undef` 三种 op 的规则
struct Zero<O>(PhantomData<O>);

impl<'a, T: IselTarget> Rule<'a> for R<T, Zero<llvm::ZeroOp>> {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, r: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fzero::<T>(rw, op, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, Zero<llvm::PoisonOp>> {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, r: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fzero::<T>(rw, op, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, Zero<llvm::UndefOp>> {
    type Root = llvm::UndefOp;

    fn rewrite(&self, r: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fzero::<T>(rw, op, &r.res)
    }
}

/// 登记本文件的规则（目标 `T`）
pub(in super::super) fn register<T: IselTarget>(t: &mut RuleTable) {
    t.add(R::<T, (Arith, llvm::FAddOp)>::new()).add(R::<T, (Arith, llvm::FSubOp)>::new());
    t.add(R::<T, (Arith, llvm::FMulOp)>::new()).add(R::<T, (Arith, llvm::FDivOp)>::new());
    t.add(R::<T, llvm::FNegOp>::new()).add(R::<T, llvm::FCmpOp>::new()).add(R::<T, (Select, llvm::SelectOp)>::new());
    t.add(R::<T, Zero<llvm::ZeroOp>>::new()).add(R::<T, Zero<llvm::PoisonOp>>::new()).add(R::<T, Zero<llvm::UndefOp>>::new());
    t.add(R::<T, llvm::SIToFPOp>::new()).add(R::<T, llvm::UIToFPOp>::new()).add(R::<T, llvm::FPToSIOp>::new()).add(R::<T, llvm::FPToUIOp>::new());
    t.add(R::<T, llvm::FPExtOp>::new()).add(R::<T, llvm::FPTruncOp>::new()).add(R::<T, llvm::BitcastOp>::new());
    t.add(R::<T, (Constant, llvm::ConstantOp)>::new());
}
