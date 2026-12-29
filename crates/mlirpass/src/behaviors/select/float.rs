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

use mlircontext::{Attr, AttrData, FloatKind, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::arith;
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use super::wide;
use super::{HighBits, FBin, ISel, ISelTarget, Ret, Select, SelectRule, cond_flags, erase_if_dead, flag_users, fused_into_branch};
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

    /// 浮点常量属性的位（`f32` 为低 32 位、零扩展）：十进制、`0x` 位型写法都按本宽度读（经 [`Attribute::float_at`]，不拆字面量）
    pub(crate) fn const_bits(self, a: Attr) -> Option<i64> {
        let kind = match self {
            Self::F64 => FloatKind::F64,
            Self::F32 => FloatKind::F32,
        };
        Some(a.float_at(&TypeData::Float(kind))?.bits.cast_signed())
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

/// 四则运算
fn fbinary<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: Ty) -> bool {
    let Some(fw) = FpWidth::of(res) else { return false };
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = e.fbin(k, fw, a, b);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::FAddOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fbinary(e, op, FBin::Add, r.lhs, r.rhs, &res)
    }
}

impl<'a> Select<'a> for llvm::FSubOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fbinary(e, op, FBin::Sub, r.lhs, r.rhs, &res)
    }
}

impl<'a> Select<'a> for llvm::FMulOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fbinary(e, op, FBin::Mul, r.lhs, r.rhs, &res)
    }
}

impl<'a> Select<'a> for llvm::FDivOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fbinary(e, op, FBin::Div, r.lhs, r.rhs, &res)
    }
}

/// llvm.fneg
impl<'a> Select<'a> for llvm::FNegOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(fw) = FpWidth::of(e.ir().cfg().interners().legacy_type(r.res)) else { return false };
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
pub(crate) fn fselect<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SelectOp) -> bool {
    {
        let Some(fw) = FpWidth::of(e.ir().cfg().interners().legacy_type(r.res)) else { return false };
        // 条件是只当条件用的比较（[`flag_users`]）：跟前重发比较，`fcsel` 直接读标志；目标没有时先算成 0 / 1
        if let Some(d) = e.rw().ssa().value(r.condition).defining_op()
            && flag_users::<E>(e.rw(), d, false)
        {
            let (Some(t), Some(f)) = (e.get(r.true_value), e.get(r.false_value)) else { return false };
            let Some((flags, cond)) = cond_flags(e, d) else { return false };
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
        let Some(fw) = FpWidth::of(e.ir().cfg().interners().legacy_type(self.res)) else { return false };
        let (name, ret) = match fw {
            FpWidth::F64 => ("fmod", Ret::F64),
            FpWidth::F32 => ("fmodf", Ret::F32),
        };
        let Some(v) = e.libcall(String::from(name), &[self.lhs, self.rhs], &[ret]) else { return false };
        e.replace(op, &v);
        true
    }
}

/// 整数转浮点：`signed` 为 `sitofp`
fn int_to_fp<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, res: Ty) -> bool {
    let Some(w) = E::width_of(e.rw().ssa().value(arg).ty()) else { return false };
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

/// `llvm::SIToFPOp`（`i128`）
fn wide_sitofp<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SIToFPOp) -> bool {
    let res = e.ir().cfg().interners().legacy_type(r.res).clone();
    wide::int_to_fp(e, op, true, r.arg, &res)
}

impl<'a> Select<'a> for llvm::SIToFPOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_sitofp(e, op, self) {
            return true;
        }
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        int_to_fp(e, op, true, r.arg, &res)
    }
}

/// `llvm::UIToFPOp`（`i128`）
fn wide_uitofp<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::UIToFPOp) -> bool {
    let res = e.ir().cfg().interners().legacy_type(r.res).clone();
    wide::int_to_fp(e, op, false, r.arg, &res)
}

impl<'a> Select<'a> for llvm::UIToFPOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_uitofp(e, op, self) {
            return true;
        }
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        int_to_fp(e, op, false, r.arg, &res)
    }
}

/// 浮点转整数（向零舍入）：`signed` 为 `fptosi`
fn fp_to_int<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, res: Ty) -> bool {
    let Some(w) = E::width_of(res) else { return false };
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

/// `llvm::FPToSIOp`（`i128`）
fn wide_fptosi<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::FPToSIOp) -> bool {
    wide::fp_to_int(e, op, true, r.arg)
}

impl<'a> Select<'a> for llvm::FPToSIOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_fptosi(e, op, self) {
            return true;
        }
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fp_to_int(e, op, true, r.arg, &res)
    }
}

/// `llvm::FPToUIOp`（`i128`）
fn wide_fptoui<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::FPToUIOp) -> bool {
    wide::fp_to_int(e, op, false, r.arg)
}

impl<'a> Select<'a> for llvm::FPToUIOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_fptoui(e, op, self) {
            return true;
        }
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fp_to_int(e, op, false, r.arg, &res)
    }
}

/// 精度转换（`fpext` / `fptrunc`）
fn fp_convert<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, arg: ValueId, res: Ty) -> bool {
    let (Some(from), Some(to)) = (FpWidth::of(e.rw().ssa().value(arg).ty()), FpWidth::of(res)) else { return false };
    if from == to {
        return false;
    }
    let Some(a) = e.get(arg) else { return false };
    let v = e.fp_convert(to, a);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::FPExtOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fp_convert(e, op, r.arg, &res)
    }
}

impl<'a> Select<'a> for llvm::FPTruncOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let res = e.ir().cfg().interners().legacy_type(r.res).clone();
        fp_convert(e, op, r.arg, &res)
    }
}

/// 标量的寄存器类：通用寄存器（位宽）或浮点（宽度）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scalar {
    Gp(u32),
    Fp(FpWidth),
}

fn scalar<'s, 'a: 's, E: ISel<'s, 'a>>(t: Ty) -> Option<Scalar> {
    FpWidth::of(t).map(Scalar::Fp).or_else(|| E::width_of(t).map(Scalar::Gp))
}

/// llvm.bitcast（标量）：同类寄存器不用指令；整数 ⇄ 浮点搬位（32 位整数取出后补符号扩展）
impl<'a> Select<'a> for llvm::BitcastOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let (Some(from), Some(to)) = (scalar::<E>(e.rw().ssa().value(r.arg).ty()), scalar::<E>(e.ir().cfg().interners().legacy_type(r.res))) else { return false };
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
    {
        let Some(fw) = FpWidth::of(e.ir().cfg().interners().legacy_type(r.res)) else { return false };
        let Some(bits) = fw.const_bits(&r.value) else { return false };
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

/// 登记目标 `T` 的 llvm 浮点选指令（`select`、常量、`zero` / `poison` / `undef` 随整数的登记）
// ---- arith 的浮点（与对应的 llvm op 同一段选法；arith → 目标直接选，不经 llvm 方言）----

impl<'a> Select<'a> for arith::AddF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ty = e.ir().cfg().interners().legacy_type(self.result).clone();
        fbinary(e, op, FBin::Add, self.lhs, self.rhs, &ty)
    }
}

impl<'a> Select<'a> for arith::SubF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ty = e.ir().cfg().interners().legacy_type(self.result).clone();
        fbinary(e, op, FBin::Sub, self.lhs, self.rhs, &ty)
    }
}

impl<'a> Select<'a> for arith::MulF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ty = e.ir().cfg().interners().legacy_type(self.result).clone();
        fbinary(e, op, FBin::Mul, self.lhs, self.rhs, &ty)
    }
}

impl<'a> Select<'a> for arith::DivF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ty = e.ir().cfg().interners().legacy_type(self.result).clone();
        fbinary(e, op, FBin::Div, self.lhs, self.rhs, &ty)
    }
}

impl<'a> Select<'a> for arith::NegF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let Some(fw) = FpWidth::of(e.ir().cfg().interners().legacy_type(self.result)) else { return false };
        let Some(a) = e.get(self.operand) else { return false };
        let v = e.fneg(fw, a);
        e.replace(op, &[v]);
        true
    }
}

impl<'a> Select<'a> for arith::ExtF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ty = e.ir().cfg().interners().legacy_type(self.out).clone();
        fp_convert(e, op, self.input, &ty)
    }
}

impl<'a> Select<'a> for arith::TruncF {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        // 舍入模式只做缺省的
        let ty = e.ir().cfg().interners().legacy_type(self.out).clone();
        self.roundingmode.is_none() && fp_convert(e, op, self.input, &ty)
    }
}

impl<'a> Select<'a> for arith::SIToFP {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::SIToFPOp { arg: self.input, res: self.out, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for arith::UIToFP {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::UIToFPOp { arg: self.input, res: self.out, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for arith::FPToSI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::FPToSIOp { arg: self.input, res: self.out, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for arith::FPToUI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::FPToUIOp { arg: self.input, res: self.out, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for arith::Bitcast {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::BitcastOp { arg: self.input, res: self.out, ..Default::default() }.select(op, e)
    }
}

/// arith 的浮点（四则、取负、精度转换、与整数的转换、位转换）走公共的 Select（比较、最小最大还在目标里）
pub(crate) fn register_arith_float<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, arith::AddF>::new(target)).add(SelectRule::<T, arith::SubF>::new(target));
    t.add(SelectRule::<T, arith::MulF>::new(target)).add(SelectRule::<T, arith::DivF>::new(target)).add(SelectRule::<T, arith::NegF>::new(target));
    t.add(SelectRule::<T, arith::ExtF>::new(target)).add(SelectRule::<T, arith::TruncF>::new(target));
    t.add(SelectRule::<T, arith::SIToFP>::new(target)).add(SelectRule::<T, arith::UIToFP>::new(target));
    t.add(SelectRule::<T, arith::FPToSI>::new(target)).add(SelectRule::<T, arith::FPToUI>::new(target)).add(SelectRule::<T, arith::Bitcast>::new(target));
}

pub(crate) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::FAddOp>::new(target)).add(SelectRule::<T, llvm::FSubOp>::new(target));
    t.add(SelectRule::<T, llvm::FMulOp>::new(target)).add(SelectRule::<T, llvm::FDivOp>::new(target)).add(SelectRule::<T, llvm::FRemOp>::new(target));
    t.add(SelectRule::<T, llvm::FNegOp>::new(target)).add(SelectRule::<T, llvm::FCmpOp>::new(target));
    t.add(SelectRule::<T, llvm::SIToFPOp>::new(target)).add(SelectRule::<T, llvm::UIToFPOp>::new(target));
    t.add(SelectRule::<T, llvm::FPToSIOp>::new(target)).add(SelectRule::<T, llvm::FPToUIOp>::new(target));
    t.add(SelectRule::<T, llvm::FPExtOp>::new(target)).add(SelectRule::<T, llvm::FPTruncOp>::new(target)).add(SelectRule::<T, llvm::BitcastOp>::new(target));
    super::fmath::register(t, target);
}
