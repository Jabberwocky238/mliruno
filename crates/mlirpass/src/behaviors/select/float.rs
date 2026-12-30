//! llvm 浮点标量（`f32` / `f64`）的 [`Select`]：四则运算、取负、比较、与整数的转换、精度转换、位转换；
//! 浮点的 `select`、常量、`zero` / `poison` / `undef` 由 `int.rs` 里同一 op 的 `select` 转到这里（[`fselect`]、[`fconst`]、[`fzero`]）。
//!
//! 具体发哪条指令由目标的 [`FISel`] 给（x86 SSE2 的 `ss` / `sd`，aarch64 的 `s` / `d` 寄存器）；这里写与目标无关的部分：
//! - 整数转浮点前按位宽扩展（`i1` 有符号时 1 即 -1，无符号窄整数零扩展，64 位与有符号的不动），浮点转整数后窄于 64 位的
//!   结果按约定补符号扩展（`i1` 取最低位）；
//! - `fcmp` 的两个条件（如 x86 的 `oeq` = e 且 np、aarch64 的 `one` = mi 或 gt）各取一次再相与 / 相或；只要一个条件、
//!   且只被同块的 `cond_br` 用一次的留给 `cond_br`（[`fcmp_single`]）；
//! - 浮点常量的原文换成位（[`FpWidth::const_bits`]），位经通用寄存器搬进浮点寄存器。

use alloc::string::String;

use mlircontext::{Attr, OpId, Ty, ValueId, Context};
use mlirformat::dialects::arith;
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use super::wide;
use super::{HighBits, FBin, ISel, ISelTarget, Ret, Select, SelectRule, select_as, cond_flags, erase_if_dead, flag_users, fused_into_branch};
use crate::RuleTable;

/// 浮点道宽：`f32` / `f64`（IR 里的数据类型，不是目标变体）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FpWidth {
    F32,
    F64,
}

impl FpWidth {
    /// `t` 是 `f32` / `f64` 时的宽度；其余浮点、非浮点为 `None`
    pub(crate) fn of(t: Ty) -> Option<Self> {
        match t {
            Ty::F32 => Some(Self::F32),
            Ty::F64 => Some(Self::F64),
            _ => None,
        }
    }

    /// 另一种宽度（精度转换的源）
    pub(crate) fn other(self) -> Self {
        match self {
            Self::F32 => Self::F64,
            Self::F64 => Self::F32,
        }
    }

    /// 浮点常量属性的位（`f32` 为低 32 位、零扩展）：十进制、`0x` 位型写法都按本宽度读（经 [`mlirformat::ApFloat::of_attr`]，不拆字面量）
    pub(crate) fn const_bits(self, ctx: &Context, a: Attr) -> Option<i64> {
        let ty = match self {
            Self::F64 => Ty::F64,
            Self::F32 => Ty::F32,
        };
        Some(mlirformat::ApFloat::of_attr(ctx, a, ty)?.bits.cast_signed())
    }
}

/// 只要一个条件的 `fcmp` 谓词：（条件码, 是否对调）；要两个条件或恒真 / 恒假的为 `None`
pub(crate) fn fcmp_single<'s, 'a, E: ISel<'s, 'a>>(p: FCmpPredicate) -> Option<(u8, bool)> {
    E::fcond(p).filter(|c| c.second.is_none()).map(|c| (c.cc, c.swap))
}

/// `fcmp` 的两个操作数比较（`swap` 时对调），返回标志
pub(crate) fn fcmp_flags<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, c: &llvm::FCmpOp, swap: bool) -> Option<E::Flags> {
    let fw = FpWidth::of(e.rw().ssa().value(c.lhs).ty())?;
    let (a, b) = (e.get(c.lhs)?, e.get(c.rhs)?);
    let (a, b) = if swap { (b, a) } else { (a, b) };
    Some(e.fcmp(fw, a, b))
}

/// `a`、`b`（已在寄存器里）按谓词 `p` 比较的 0 / 1
pub(super) fn fcmp_value<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, p: FCmpPredicate, fw: FpWidth, a: ValueId, b: ValueId) -> ValueId {
    let Some(c) = E::fcond(p) else { return e.li(i64::from(p == FCmpPredicate::True)) };
    let (a, b) = if c.swap { (b, a) } else { (a, b) };
    let flags = e.fcmp(fw, a, b);
    let x = e.setcc(flags, c.cc);
    let Some(c2) = c.second else { return x };
    let y = e.setcc(flags, c2);
    if c.and { e.and(x, y) } else { e.or(x, y) }
}

/// 四则运算（两边，结果类型）
struct FBinary(FBin, ValueId, ValueId, Ty);

impl<'a> Select<'a> for FBinary {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let &Self(k, lhs, rhs, res) = self;
        let Some(fw) = FpWidth::of(res) else { return false };
        let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
        let v = e.fbin(k, fw, a, b);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.fneg
impl<'a> Select<'a> for llvm::FNegOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(fw) = FpWidth::of(r.res) else { return false };
        let Some(a) = e.get(r.operand) else { return false };
        let v = e.fneg(fw, a);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.fcmp：只要一个条件、且只被同一块里的 `cond_br` 用一次时留给 `cond_br`
impl<'a> Select<'a> for llvm::FCmpOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let cond = E::fcond(r.predicate);
        if cond.is_some_and(|c| c.second.is_none()) && (fused_into_branch::<E>(e.rw(), op).is_some() || flag_users::<E>(e.rw(), op, true)) {
            return false;
        }
        let v = match cond {
            None => e.li(i64::from(r.predicate == FCmpPredicate::True)),
            Some(_) => {
                let Some(fw) = FpWidth::of(e.rw().ssa().value(r.lhs).ty()) else { return false };
                let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
                fcmp_value(e, r.predicate, fw, a, b)
            }
        };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.select（浮点结果）：由 `llvm.select` 的 [`Select`] 转来
pub(crate) fn fselect<'s, 'a: 's, E: ISel<'s, 'a>>(ctx: &Context, e: &mut E, op: OpId, r: &llvm::SelectOp) -> bool {
    {
        let Some(fw) = FpWidth::of(r.res) else { return false };
        // 条件是只当条件用的比较（[`flag_users`]）：跟前重发比较，`fcsel` 直接读标志；目标没有时先算成 0 / 1
        if let Some(d) = e.rw().ssa().value(r.condition).defining_op()
            && flag_users::<E>(e.rw(), d, false)
        {
            let (Some(t), Some(f)) = (e.get(r.true_value), e.get(r.false_value)) else { return false };
            let Some((flags, cond)) = cond_flags(ctx, e, d) else { return false };
            let v = match e.fselect_flags(fw, flags, cond, t, f) {
                Some(v) => v,
                None => {
                    let c = e.setcc(flags, cond);
                    e.fselect(fw, c, t, f)
                }
            };
            e.replace(op, &[v]);
            erase_if_dead(e, d);
            return true;
        }
        let (Some(c), Some(t), Some(f)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let v = e.fselect(fw, c, t, f);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.frem：调 C 库的 `fmod` / `fmodf`（同 llc）
impl<'a> Select<'a> for llvm::FRemOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let Some(fw) = FpWidth::of(self.res) else { return false };
        let (name, ret) = match fw {
            FpWidth::F64 => ("fmod", Ret::F64),
            FpWidth::F32 => ("fmodf", Ret::F32),
        };
        let Some(v) = e.libcall(String::from(name), &[self.lhs, self.rhs], &[ret]) else { return false };
        e.replace(op, &v);
        true
    }
}

/// 整数转浮点（有符号，操作数，结果类型）
struct IntToFp(bool, ValueId, Ty);

impl<'a> Select<'a> for IntToFp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let &Self(signed, arg, res) = self;
        if wide::int_to_fp(e.rw().ctx(), e, op, signed, arg, res) {
            return true;
        }
        let ctx = e.rw().ctx();
        let Some(w) = E::width_of(ctx, e.rw().ssa().value(arg).ty()) else { return false };
        let Some(fw) = FpWidth::of(res) else { return false };
        let Some(a) = e.get(arg) else { return false };
        let src = match (w, signed) {
            // i1 为 0 / 1：有符号时 1 即 -1
            (1, true) => e.neg(a),
            (2..32, true) if E::HighBits::ANYEXT => e.sext(a, w),
            (1, false) | (_, true) => a,
            (w, _) if w >= E::XLEN => a,
            (32, false) if E::FEATURES.cvtf_w32 => a,
            (_, false) => e.zext(a, w),
        };
        let v = e.int_to_fp(fw, signed, w, src);
        e.replace(op, &[v]);
        true
    }
}

/// 浮点转整数（向零舍入；有符号，操作数，结果类型）
struct FpToInt(bool, ValueId, Ty);

impl<'a> Select<'a> for FpToInt {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let &Self(signed, arg, res) = self;
        if wide::fp_to_int(e, op, signed, arg) {
            return true;
        }
        let ctx = e.rw().ctx();
        let Some(w) = E::width_of(ctx, res) else { return false };
        let Some(fw) = FpWidth::of(e.rw().ssa().value(arg).ty()) else { return false };
        let Some(a) = e.get(arg) else { return false };
        let v = e.fp_to_int(fw, signed, w, a);
        let v = match w {
            1 => e.and_imm(v, 1),
            2..=32 if E::HighBits::ANYEXT => v,
            // 32 位形式的转换结果自带符号扩展（RV64 的 `fcvt.w`）
            w if E::HighBits::w32_sext(w) => v,
            w if w < E::XLEN => e.sext(v, w),
            _ => v,
        };
        e.replace(op, &[v]);
        true
    }
}

/// 精度转换（`fpext` / `fptrunc`；操作数，结果类型）
struct FpConvert(ValueId, Ty);

impl<'a> Select<'a> for FpConvert {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let &Self(arg, res) = self;
        let (Some(from), Some(to)) = (FpWidth::of(e.rw().ssa().value(arg).ty()), FpWidth::of(res)) else { return false };
        if from == to {
            return false;
        }
        let Some(a) = e.get(arg) else { return false };
        let v = e.fp_convert(to, a);
        e.replace(op, &[v]);
        true
    }
}

/// 标量的寄存器类：通用寄存器（位宽）或浮点（宽度）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scalar {
    Gp(u32),
    Fp(FpWidth),
}

fn scalar<'s, 'a: 's, E: ISel<'s, 'a>>(ctx: &Context, t: Ty) -> Option<Scalar> {
    FpWidth::of(t).map(Scalar::Fp).or_else(|| E::width_of(ctx, t).map(Scalar::Gp))
}

/// llvm.bitcast（标量）：同类寄存器不用指令；整数 ⇄ 浮点搬位（32 位整数取出后补符号扩展）
impl<'a> Select<'a> for llvm::BitcastOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = e.rw().ctx();
        let r = self;
        let (Some(from), Some(to)) = (scalar::<E>(ctx, e.rw().ssa().value(r.arg).ty()), scalar::<E>(ctx, r.res)) else { return false };
        let Some(a) = e.get(r.arg) else { return false };
        let v = match (from, to) {
            (x, y) if x == y => a,
            (Scalar::Gp(32), Scalar::Fp(FpWidth::F32)) => e.gp_to_fp(FpWidth::F32, a),
            (Scalar::Gp(64), Scalar::Fp(FpWidth::F64)) => e.gp_to_fp(FpWidth::F64, a),
            (Scalar::Fp(FpWidth::F32), Scalar::Gp(32)) => {
                let w = e.fp_to_gp(FpWidth::F32, a);
                if E::HighBits::ANYEXT { w } else { e.sext(w, 32) }
            }
            (Scalar::Fp(FpWidth::F64), Scalar::Gp(64)) => e.fp_to_gp(FpWidth::F64, a),
            _ => return false,
        };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.mlir.constant（浮点）：浮点类型的整数字面量（`0x7FF0000000000000 : f64`）是位型
pub(crate) fn fconst<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ConstantOp) -> bool {
    let ctx = e.rw().ctx();
    {
        let Some(fw) = FpWidth::of(r.res) else { return false };
        let Some(bits) = fw.const_bits(ctx, r.value) else { return false };
        let v = e.fbits(fw, bits);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（浮点）：取 0
pub(crate) fn fzero<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, ty: Ty) -> bool {
    let Some(fw) = FpWidth::of(ty) else { return false };
    let v = e.fbits(fw, 0);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for arith::TruncF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        // 舍入模式只做缺省的
        self.roundingmode.is_none() && FpConvert(self.input, self.out).select(op, e)
    }
}

/// arith 的浮点（四则、取负、精度转换、与整数的转换、位转换）走公共的 Select（arith → 目标直接选，不经 llvm 方言；比较、最小最大还在目标里）
pub(crate) fn register_arith_float<T: ISelTarget>(t: &mut RuleTable, target: T) {
    select_as(t, target, |o: &arith::AddF| FBinary(FBin::Add, o.lhs, o.rhs, o.result));
    select_as(t, target, |o: &arith::SubF| FBinary(FBin::Sub, o.lhs, o.rhs, o.result));
    select_as(t, target, |o: &arith::MulF| FBinary(FBin::Mul, o.lhs, o.rhs, o.result));
    select_as(t, target, |o: &arith::DivF| FBinary(FBin::Div, o.lhs, o.rhs, o.result));
    select_as(t, target, |o: &arith::NegF| llvm::FNegOp { operand: o.operand, res: o.result, ..Default::default() });
    select_as(t, target, |o: &arith::ExtF| FpConvert(o.input, o.out));
    t.add(SelectRule::<T, arith::TruncF>::new(target));
    select_as(t, target, |o: &arith::SIToFP| IntToFp(true, o.input, o.out));
    select_as(t, target, |o: &arith::UIToFP| IntToFp(false, o.input, o.out));
    select_as(t, target, |o: &arith::FPToSI| FpToInt(true, o.input, o.out));
    select_as(t, target, |o: &arith::FPToUI| FpToInt(false, o.input, o.out));
    select_as(t, target, |o: &arith::Bitcast| llvm::BitcastOp { arg: o.input, res: o.out, ..Default::default() });
}

/// 登记目标 `T` 的 llvm 浮点选指令（`select`、常量、`zero` / `poison` / `undef` 随整数的登记）
pub(crate) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    select_as(t, target, |o: &llvm::FAddOp| FBinary(FBin::Add, o.lhs, o.rhs, o.res));
    select_as(t, target, |o: &llvm::FSubOp| FBinary(FBin::Sub, o.lhs, o.rhs, o.res));
    select_as(t, target, |o: &llvm::FMulOp| FBinary(FBin::Mul, o.lhs, o.rhs, o.res));
    select_as(t, target, |o: &llvm::FDivOp| FBinary(FBin::Div, o.lhs, o.rhs, o.res));
    select_as(t, target, |o: &llvm::SIToFPOp| IntToFp(true, o.arg, o.res));
    select_as(t, target, |o: &llvm::UIToFPOp| IntToFp(false, o.arg, o.res));
    select_as(t, target, |o: &llvm::FPToSIOp| FpToInt(true, o.arg, o.res));
    select_as(t, target, |o: &llvm::FPToUIOp| FpToInt(false, o.arg, o.res));
    select_as(t, target, |o: &llvm::FPExtOp| FpConvert(o.arg, o.res));
    select_as(t, target, |o: &llvm::FPTruncOp| FpConvert(o.arg, o.res));
    t.add(SelectRule::<T, llvm::FRemOp>::new(target)).add(SelectRule::<T, llvm::FNegOp>::new(target));
    t.add(SelectRule::<T, llvm::FCmpOp>::new(target)).add(SelectRule::<T, llvm::BitcastOp>::new(target));
    super::fmath::register(t, target);
}
