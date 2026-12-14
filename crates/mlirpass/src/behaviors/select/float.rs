//! llvm 浮点标量（`f32` / `f64`）的 [`Select`]：四则运算、取负、比较、与整数的转换、精度转换、位转换；
//! 浮点的 `select`、常量、`zero` / `poison` / `undef` 由 `int.rs` 里同一 op 的 `select` 转到这里（[`fselect`]、[`fconst`]、[`fzero`]）。
//!
//! 具体发哪条指令由目标的 [`FIsel`] 给（x86 SSE2 的 `ss` / `sd`，aarch64 的 `s` / `d` 寄存器）；这里写与目标无关的部分：
//! - 整数转浮点前按位宽扩展（`i1` 有符号时 1 即 -1，无符号窄整数零扩展，64 位与有符号的不动），浮点转整数后窄于 64 位的
//!   结果按约定补符号扩展（`i1` 取最低位）；
//! - `fcmp` 的两个条件（如 x86 的 `oeq` = e 且 np、aarch64 的 `one` = mi 或 gt）各取一次再相与 / 相或；只要一个条件、
//!   且只被同块的 `cond_br` 用一次的留给 `cond_br`（[`fcmp_single`]）；
//! - 浮点常量的原文换成位（[`float_bits`]），位经通用寄存器搬进浮点寄存器。

use alloc::string::String;

use mlircontext::{Attribute, FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use super::wide;
use super::{FBin, Isel, IselTarget, Ret, Select, SelectRule, fused_into_branch};
use crate::RuleTable;

/// `t` 是 `f64`（`Some(true)`）/ `f32`（`Some(false)`）；其余浮点、非浮点为 `None`
pub(crate) fn fkind(t: &Type<'_>) -> Option<bool> {
    match t {
        Type::Float(FloatKind::F32) => Some(false),
        Type::Float(FloatKind::F64) => Some(true),
        _ => None,
    }
}

/// 浮点常量的原文换成位（`1.5`、`-0.0`、`0x7FC00000`）
pub(crate) fn float_bits(lit: &str, double: bool) -> Option<i64> {
    let lit = lit.trim();
    if let Some(h) = lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
        return Some(u64::from_str_radix(h, 16).ok()?.cast_signed());
    }
    let x: f64 = lit.parse().ok()?;
    Some(if double { x.to_bits().cast_signed() } else { i64::from((x as f32).to_bits()) })
}

/// 只要一个条件的 `fcmp` 谓词：（条件码, 是否对调）；要两个条件或恒真 / 恒假的为 `None`
pub(crate) fn fcmp_single<'s, 'a, E: Isel<'s, 'a>>(p: FCmpPredicate) -> Option<(u8, bool)> {
    E::fcond(p).filter(|c| c.second.is_none()).map(|c| (c.cc, c.swap))
}

/// `fcmp` 的两个操作数比较（`swap` 时对调），返回标志
pub(crate) fn fcmp_flags<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, c: &llvm::FCmpOp, swap: bool) -> Option<E::Flags> {
    let double = fkind(e.rw().ssa().value(c.lhs).ty())?;
    let (a, b) = (e.get(c.lhs)?, e.get(c.rhs)?);
    let (a, b) = if swap { (b, a) } else { (a, b) };
    Some(e.fcmp(double, a, b))
}

/// 四则运算
fn fbinary<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: &Type<'_>) -> bool {
    let Some(double) = fkind(res) else { return false };
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = e.fbin(k, double, a, b);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::FAddOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        fbinary(e, op, FBin::Add, r.lhs, r.rhs, &r.res)
    }
}

impl<'a> Select<'a> for llvm::FSubOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        fbinary(e, op, FBin::Sub, r.lhs, r.rhs, &r.res)
    }
}

impl<'a> Select<'a> for llvm::FMulOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        fbinary(e, op, FBin::Mul, r.lhs, r.rhs, &r.res)
    }
}

impl<'a> Select<'a> for llvm::FDivOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        fbinary(e, op, FBin::Div, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fneg
impl<'a> Select<'a> for llvm::FNegOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(double) = fkind(&r.res) else { return false };
        let Some(a) = e.get(r.operand) else { return false };
        let v = e.fneg(double, a);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.fcmp：只要一个条件、且只被同一块里的 `cond_br` 用一次时留给 `cond_br`
impl<'a> Select<'a> for llvm::FCmpOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let cond = E::fcond(r.predicate);
        if cond.is_some_and(|c| c.second.is_none()) && fused_into_branch(e.rw(), op, E::XLEN).is_some() {
            return false;
        }
        let v = match cond {
            None => e.li(i64::from(r.predicate == FCmpPredicate::True)),
            Some(c) => {
                let Some(flags) = fcmp_flags(e, r, c.swap) else { return false };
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
        e.replace(op, &[v]);
        true
    }
}

/// llvm.select（浮点结果）：由 `llvm.select` 的 [`Select`] 转来
pub(crate) fn fselect<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SelectOp) -> bool {
    {
        let Some(double) = fkind(&r.res) else { return false };
        let (Some(c), Some(t), Some(f)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let v = e.fselect(double, c, t, f);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.frem：调 C 库的 `fmod` / `fmodf`（同 llc）
impl<'a> Select<'a> for llvm::FRemOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let Some(double) = fkind(&self.res) else { return false };
        let (name, ret) = if double { ("fmod", Ret::F64) } else { ("fmodf", Ret::F32) };
        let Some(v) = e.libcall(String::from(name), &[self.lhs, self.rhs], &[ret]) else { return false };
        e.replace(op, &v);
        true
    }
}

/// 整数转浮点：`signed` 为 `sitofp`
fn int_to_fp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let Some(w) = E::width_of(e.rw().ssa().value(arg).ty()) else { return false };
    let Some(double) = fkind(res) else { return false };
    let Some(a) = e.get(arg) else { return false };
    let src = match (w, signed) {
        // i1 为 0 / 1：有符号时 1 即 -1
        (1, true) => e.neg(a),
        (2..32, true) if E::ANYEXT => e.sext(a, w),
        (1, false) | (_, true) => a,
        (w, _) if w >= E::XLEN => a,
        (32, false) if E::CVTF_W32 => a,
        (_, false) => e.zext(a, w),
    };
    let v = e.int_to_fp(double, signed, w, src);
    e.replace(op, &[v]);
    true
}

/// `llvm::SIToFPOp`（`i128`）
fn wide_sitofp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SIToFPOp) -> bool {
    wide::int_to_fp(e, op, true, r.arg, &r.res)
}

impl<'a> Select<'a> for llvm::SIToFPOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_sitofp(e, op, self) {
            return true;
        }
        let r = self;
        int_to_fp(e, op, true, r.arg, &r.res)
    }
}

/// `llvm::UIToFPOp`（`i128`）
fn wide_uitofp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::UIToFPOp) -> bool {
    wide::int_to_fp(e, op, false, r.arg, &r.res)
}

impl<'a> Select<'a> for llvm::UIToFPOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_uitofp(e, op, self) {
            return true;
        }
        let r = self;
        int_to_fp(e, op, false, r.arg, &r.res)
    }
}

/// 浮点转整数（向零舍入）：`signed` 为 `fptosi`
fn fp_to_int<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let Some(w) = E::width_of(res) else { return false };
    let Some(double) = fkind(e.rw().ssa().value(arg).ty()) else { return false };
    let Some(a) = e.get(arg) else { return false };
    let v = e.fp_to_int(double, signed, w, a);
    let v = match w {
        1 => e.and_imm(v, 1),
        2..=32 if E::ANYEXT => v,
        w if w < E::XLEN => e.sext(v, w),
        _ => v,
    };
    e.replace(op, &[v]);
    true
}

/// `llvm::FPToSIOp`（`i128`）
fn wide_fptosi<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::FPToSIOp) -> bool {
    wide::fp_to_int(e, op, true, r.arg)
}

impl<'a> Select<'a> for llvm::FPToSIOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_fptosi(e, op, self) {
            return true;
        }
        let r = self;
        fp_to_int(e, op, true, r.arg, &r.res)
    }
}

/// `llvm::FPToUIOp`（`i128`）
fn wide_fptoui<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::FPToUIOp) -> bool {
    wide::fp_to_int(e, op, false, r.arg)
}

impl<'a> Select<'a> for llvm::FPToUIOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_fptoui(e, op, self) {
            return true;
        }
        let r = self;
        fp_to_int(e, op, false, r.arg, &r.res)
    }
}

/// 精度转换（`fpext` / `fptrunc`）
fn fp_convert<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, arg: ValueId, res: &Type<'_>) -> bool {
    let (Some(from), Some(to)) = (fkind(e.rw().ssa().value(arg).ty()), fkind(res)) else { return false };
    if from == to {
        return false;
    }
    let Some(a) = e.get(arg) else { return false };
    let v = e.fp_convert(to, a);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::FPExtOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        fp_convert(e, op, r.arg, &r.res)
    }
}

impl<'a> Select<'a> for llvm::FPTruncOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        fp_convert(e, op, r.arg, &r.res)
    }
}

/// 标量的寄存器类：通用寄存器（位宽）或浮点（是否 `f64`）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scalar {
    Gp(u32),
    Fp(bool),
}

fn scalar<'s, 'a: 's, E: Isel<'s, 'a>>(t: &Type<'_>) -> Option<Scalar> {
    fkind(t).map(Scalar::Fp).or_else(|| E::width_of(t).map(Scalar::Gp))
}

/// llvm.bitcast（标量）：同类寄存器不用指令；整数 ⇄ 浮点搬位（32 位整数取出后补符号扩展）
impl<'a> Select<'a> for llvm::BitcastOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let (Some(from), Some(to)) = (scalar::<E>(e.rw().ssa().value(r.arg).ty()), scalar::<E>(&r.res)) else { return false };
        let Some(a) = e.get(r.arg) else { return false };
        let v = match (from, to) {
            (x, y) if x == y => a,
            (Scalar::Gp(32), Scalar::Fp(false)) => e.gp_to_fp(false, a),
            (Scalar::Gp(64), Scalar::Fp(true)) => e.gp_to_fp(true, a),
            (Scalar::Fp(false), Scalar::Gp(32)) => {
                let w = e.fp_to_gp(false, a);
                if E::ANYEXT { w } else { e.sext(w, 32) }
            }
            (Scalar::Fp(true), Scalar::Gp(64)) => e.fp_to_gp(true, a),
            _ => return false,
        };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.mlir.constant（浮点）：浮点类型的整数字面量（`0x7FF0000000000000 : f64`）是位型
pub(crate) fn fconst<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ConstantOp) -> bool {
    {
        let Some(double) = fkind(&r.res) else { return false };
        let (Attribute::Float { lit, .. } | Attribute::Int { lit, .. }) = &r.value else { return false };
        let Some(bits) = float_bits(lit, double) else { return false };
        let v = e.fbits(double, bits);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（浮点）：取 0
pub(crate) fn fzero<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, ty: &Type<'_>) -> bool {
    let Some(double) = fkind(ty) else { return false };
    let v = e.fbits(double, 0);
    e.replace(op, &[v]);
    true
}

/// 登记目标 `T` 的 llvm 浮点选指令（`select`、常量、`zero` / `poison` / `undef` 随整数的登记）
pub(crate) fn register<T: IselTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::FAddOp>::new(target)).add(SelectRule::<T, llvm::FSubOp>::new(target));
    t.add(SelectRule::<T, llvm::FMulOp>::new(target)).add(SelectRule::<T, llvm::FDivOp>::new(target)).add(SelectRule::<T, llvm::FRemOp>::new(target));
    t.add(SelectRule::<T, llvm::FNegOp>::new(target)).add(SelectRule::<T, llvm::FCmpOp>::new(target));
    t.add(SelectRule::<T, llvm::SIToFPOp>::new(target)).add(SelectRule::<T, llvm::UIToFPOp>::new(target));
    t.add(SelectRule::<T, llvm::FPToSIOp>::new(target)).add(SelectRule::<T, llvm::FPToUIOp>::new(target));
    t.add(SelectRule::<T, llvm::FPExtOp>::new(target)).add(SelectRule::<T, llvm::FPTruncOp>::new(target)).add(SelectRule::<T, llvm::BitcastOp>::new(target));
}
