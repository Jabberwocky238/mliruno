//! 浮点的选指令规则（F / D 扩展）：四则运算、取负、比较、与整数的转换、精度转换、位转换、常量。不是 pass。
//!
//! - 舍入模式同 LLVM：除浮点转整数用 `rtz`（1，C 语义的截断）外都用指令的缺省（会舍入的为 `dyn`，
//!   精确的 `fcvt.d.s`、`fcvt.d.w[u]` 为 `rne`），汇编不打印。
//! - `fcmp`：有序比较 `oeq` / `olt` / `ole` 直接是 `feq` / `flt` / `fle`（`ogt` / `oge` 对调两边）；`one` 为两个 `flt`
//!   相或，`ord` 为两个自比较 `feq` 相与；无序的谓词是对应有序谓词的取反（`ult` = `!oge` …）。
//! - 整数的值约定见 `emit.rs`（符号扩展）：`fcvt.wu.*`、`fmv.x.w` 的结果本就符号扩展，正合约定。
//! - `frem` 等要调库函数的不在这里（规则不匹配）。
//! - 与源方言无关的部分（[`fbinary`]、[`fcmp`]、[`int_to_fp`] …）也给 `arith_to_riscv` 用；RV32（ilp32d）上
//!   `f64` 与通用寄存器之间不能 `fmv`，常量用 `fcvt.d.s` / `fcvt.d.w`（`f32` 或 32 位整数能精确表示的）或常量池。

use crate::passes::RvXlen;
use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm::{self, FCmpPredicate};
use mlirformat::dialects::riscv;

use super::super::Cast;
use super::abi::{f64_to_pair, pair_to_f64};
use super::emit::{Class, Emit, wide};
use super::int::select_value;
use crate::behaviors::FpWidth;
use crate::{Rewriter, Rule, RuleTable};

/// 舍入模式：向零
const RTZ: u8 = 1;

/// 浮点二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum FBin {
    Add,
    Sub,
    Mul,
    Div,
}

/// 浮点二元运算：转换并替换 `op`
pub(in super::super) fn fbinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(c) = Class::of(res) else { return false };
    let mut e = Emit::<riscv::Rv64>::new(rw, op); // 浮点运算与 XLEN 无关（原来也按 RV64 建）
    let (Some(rs1), Some(rs2)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = match (c, k) {
        (Class::F32, FBin::Add) => e.v(&riscv::FaddS { rs1, rs2, ..Default::default() }),
        (Class::F32, FBin::Sub) => e.v(&riscv::FsubS { rs1, rs2, ..Default::default() }),
        (Class::F32, FBin::Mul) => e.v(&riscv::FmulS { rs1, rs2, ..Default::default() }),
        (Class::F32, FBin::Div) => e.v(&riscv::FdivS { rs1, rs2, ..Default::default() }),
        (Class::F64, FBin::Add) => e.v(&riscv::FaddD { rs1, rs2, ..Default::default() }),
        (Class::F64, FBin::Sub) => e.v(&riscv::FsubD { rs1, rs2, ..Default::default() }),
        (Class::F64, FBin::Mul) => e.v(&riscv::FmulD { rs1, rs2, ..Default::default() }),
        (Class::F64, FBin::Div) => e.v(&riscv::FdivD { rs1, rs2, ..Default::default() }),
        (Class::X(_) | Class::H, _) => return false,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fadd
struct FAdd;

impl<'a> Rule<'a> for FAdd {
    type Root = llvm::FAddOp;

    fn rewrite(&self, r: &llvm::FAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Add, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fsub
struct FSub;

impl<'a> Rule<'a> for FSub {
    type Root = llvm::FSubOp;

    fn rewrite(&self, r: &llvm::FSubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Sub, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fmul
struct FMul;

impl<'a> Rule<'a> for FMul {
    type Root = llvm::FMulOp;

    fn rewrite(&self, r: &llvm::FMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Mul, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fdiv
struct FDiv;

impl<'a> Rule<'a> for FDiv {
    type Root = llvm::FDivOp;

    fn rewrite(&self, r: &llvm::FDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Div, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fneg：`fneg`（`fsgnjn a, a`）
struct FNeg;

impl<'a> Rule<'a> for FNeg {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fneg(rw, op, r.operand, &r.res)
    }
}

/// 取负：`fneg`（`fsgnjn a, a`）
pub(in super::super) fn fneg(rw: &mut Rewriter<'_, '_>, op: OpId, operand: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(c) = Class::of(res) else { return false };
    let mut e = Emit::<riscv::Rv64>::new(rw, op); // 浮点运算与 XLEN 无关（原来也按 RV64 建）
    let Some(a) = e.get(operand) else { return false };
    let v = match c {
        Class::F32 => e.v(&riscv::FsgnjnS { rs1: a, rs2: a, ..Default::default() }),
        Class::F64 => e.v(&riscv::FsgnjnD { rs1: a, rs2: a, ..Default::default() }),
        // 半精度：翻符号位（第 15 位，连同符号扩展出来的高位）
        Class::H => {
            let k = e.li(-0x8000);
            e.xor(a, k)
        }
        Class::X(_) => return false,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 有序比较的基本形
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ord3 {
    Eq,
    Lt,
    Le,
}

fn fcmp3<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, fw: FpWidth, k: Ord3, a: ValueId, b: ValueId) -> ValueId {
    match (fw, k) {
        (FpWidth::F32, Ord3::Eq) => e.v(&riscv::FeqS { rs1: a, rs2: b, ..Default::default() }),
        (FpWidth::F32, Ord3::Lt) => e.v(&riscv::FltS { rs1: a, rs2: b, ..Default::default() }),
        (FpWidth::F32, Ord3::Le) => e.v(&riscv::FleS { rs1: a, rs2: b, ..Default::default() }),
        (FpWidth::F64, Ord3::Eq) => e.v(&riscv::FeqD { rs1: a, rs2: b, ..Default::default() }),
        (FpWidth::F64, Ord3::Lt) => e.v(&riscv::FltD { rs1: a, rs2: b, ..Default::default() }),
        (FpWidth::F64, Ord3::Le) => e.v(&riscv::FleD { rs1: a, rs2: b, ..Default::default() }),
    }
}

/// 有序谓词的值（0 / 1）；`p` 必须是有序谓词
fn ordered<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, fw: FpWidth, p: FCmpPredicate, a: ValueId, b: ValueId) -> ValueId {
    match p {
        FCmpPredicate::Oeq => fcmp3(e, fw, Ord3::Eq, a, b),
        FCmpPredicate::Olt => fcmp3(e, fw, Ord3::Lt, a, b),
        FCmpPredicate::Ole => fcmp3(e, fw, Ord3::Le, a, b),
        FCmpPredicate::Ogt => fcmp3(e, fw, Ord3::Lt, b, a),
        FCmpPredicate::Oge => fcmp3(e, fw, Ord3::Le, b, a),
        FCmpPredicate::One => {
            let x = fcmp3(e, fw, Ord3::Lt, a, b);
            let y = fcmp3(e, fw, Ord3::Lt, b, a);
            e.or(x, y)
        }
        _ => {
            let x = fcmp3(e, fw, Ord3::Eq, a, a);
            let y = fcmp3(e, fw, Ord3::Eq, b, b);
            e.and(x, y)
        }
    }
}

/// llvm.fcmp
struct FCmp<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FCmp<X> {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fcmp::<X>(rw, op, r.predicate, r.lhs, r.rhs)
    }
}

/// 浮点比较（结果 0 / 1）：转换并替换 `op`
pub(in super::super) fn fcmp<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, predicate: FCmpPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let fw = match Class::of(rw.ssa().value(lhs).ty()) {
        Some(Class::F32) => FpWidth::F32,
        Some(Class::F64) => FpWidth::F64,
        _ => return false,
    };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = fcmp_value(&mut e, fw, predicate, a, b);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 浮点比较 `a predicate b` 的值（0 / 1）
pub(super) fn fcmp_value<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, fw: FpWidth, predicate: FCmpPredicate, a: ValueId, b: ValueId) -> ValueId {
    // 无序谓词：对应有序谓词取反
    let (p, negate) = match predicate {
        FCmpPredicate::Ueq => (FCmpPredicate::One, true),
        FCmpPredicate::Ugt => (FCmpPredicate::Ole, true),
        FCmpPredicate::Uge => (FCmpPredicate::Olt, true),
        FCmpPredicate::Ult => (FCmpPredicate::Oge, true),
        FCmpPredicate::Ule => (FCmpPredicate::Ogt, true),
        FCmpPredicate::Une => (FCmpPredicate::Oeq, true),
        FCmpPredicate::Uno => (FCmpPredicate::Ord, true),
        p => (p, false),
    };
    match p {
        FCmpPredicate::False => e.li(0),
        FCmpPredicate::True => e.li(1),
        p => {
            let v = ordered(e, fw, p, a, b);
            if negate { e.xori(v, 1) } else { v }
        }
    }
}

/// 整数转浮点：`signed` 为 `sitofp`
pub(in super::super) fn int_to_fp<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width) else { return false };
    let fw = match Class::of(res) {
        Some(Class::F32) => FpWidth::F32,
        Some(Class::F64) => FpWidth::F64,
        _ => return false,
    };
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    // 归到 32 位有符号（w 形式）、32 位无符号（wu）或 64 位（l / lu）
    let (rs1, wide, unsigned) = match (w, signed) {
        // i1 为 0 / 1：有符号时 1 即 -1
        (1, true) => (e.neg(a), false, false),
        (1, false) => (a, false, false),
        (2..32, true) => (a, false, false),
        (2..32, false) => (e.zext(a, w), false, false),
        (32, s) => (a, false, !s),
        (_, s) => (a, true, !s),
    };
    let v = cvt_to_fp(&mut e, fw, wide, unsigned, rs1);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// `fcvt.{s,d}.{w,wu,l,lu}`：`wide` 读 64 位（否则 32 位），`unsigned` 按无符号读
pub(super) fn cvt_to_fp<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, fw: FpWidth, wide: bool, unsigned: bool, rs1: ValueId) -> ValueId {
    match (fw, wide, unsigned) {
        (FpWidth::F32, false, false) => e.v(&riscv::FcvtSW { rs1, ..Default::default() }),
        (FpWidth::F32, false, true) => e.v(&riscv::FcvtSWu { rs1, ..Default::default() }),
        (FpWidth::F32, true, false) => e.v(&riscv::FcvtSL { rs1, ..Default::default() }),
        (FpWidth::F32, true, true) => e.v(&riscv::FcvtSLu { rs1, ..Default::default() }),
        (FpWidth::F64, false, false) => e.v(&riscv::FcvtDW { rs1, ..Default::default() }),
        (FpWidth::F64, false, true) => e.v(&riscv::FcvtDWu { rs1, ..Default::default() }),
        (FpWidth::F64, true, false) => e.v(&riscv::FcvtDL { rs1, ..Default::default() }),
        (FpWidth::F64, true, true) => e.v(&riscv::FcvtDLu { rs1, ..Default::default() }),
    }
}

/// llvm.sitofp
struct SIToFP<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SIToFP<X> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<X>(rw, op, true, r.arg, &r.res)
    }
}

/// llvm.uitofp
struct UIToFP<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for UIToFP<X> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<X>(rw, op, false, r.arg, &r.res)
    }
}

/// 浮点转整数（向零舍入）：`signed` 为 `fptosi`
pub(in super::super) fn fp_to_int<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(res, xlen).and_then(Class::width) else { return false };
    let fw = match Class::of(rw.ssa().value(arg).ty()) {
        Some(Class::F32) => FpWidth::F32,
        Some(Class::F64) => FpWidth::F64,
        _ => return false,
    };
    let mut e = Emit::<X>::new(rw, op);
    let Some(rs1) = e.get(arg) else { return false };
    // 窄于 32 位的结果（范围内的值）用有符号的 w 形式算，再按约定截取
    let v = cvt_to_int(&mut e, fw, w == 64, !signed && w >= 32, rs1);
    let v = match w {
        1 => e.andi(v, 1),
        2..32 => e.sext(v, w),
        _ => v,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// `fcvt.{w,wu,l,lu}.{s,d}`（向零舍入）：`wide` 出 64 位（否则 32 位，结果符号扩展），`unsigned` 按无符号
pub(super) fn cvt_to_int<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, fw: FpWidth, wide: bool, unsigned: bool, rs1: ValueId) -> ValueId {
    let rm = riscv::Rm(RTZ);
    match (fw, wide, unsigned) {
        (FpWidth::F32, false, false) => e.v(&riscv::FcvtWS { rs1, rm, ..Default::default() }),
        (FpWidth::F32, false, true) => e.v(&riscv::FcvtWuS { rs1, rm, ..Default::default() }),
        (FpWidth::F32, true, false) => e.v(&riscv::FcvtLS { rs1, rm, ..Default::default() }),
        (FpWidth::F32, true, true) => e.v(&riscv::FcvtLuS { rs1, rm, ..Default::default() }),
        (FpWidth::F64, false, false) => e.v(&riscv::FcvtWD { rs1, rm, ..Default::default() }),
        (FpWidth::F64, false, true) => e.v(&riscv::FcvtWuD { rs1, rm, ..Default::default() }),
        (FpWidth::F64, true, false) => e.v(&riscv::FcvtLD { rs1, rm, ..Default::default() }),
        (FpWidth::F64, true, true) => e.v(&riscv::FcvtLuD { rs1, rm, ..Default::default() }),
    }
}

/// llvm.fptosi
struct FPToSI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToSI<X> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<X>(rw, op, true, r.arg, &r.res)
    }
}

/// llvm.fptoui
struct FPToUI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToUI<X> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<X>(rw, op, false, r.arg, &r.res)
    }
}

/// llvm.fpext：`fcvt.d.s`
struct FPExt;

impl<'a> Rule<'a> for FPExt {
    type Root = llvm::FPExtOp;

    fn rewrite(&self, r: &llvm::FPExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_resize(rw, op, r.arg, &r.res)
    }
}

/// 精度转换：`fcvt.d.s` / `fcvt.s.d`
pub(in super::super) fn fp_resize(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let classes = (Class::of(rw.ssa().value(arg).ty()), Class::of(res));
    let mut e = Emit::<riscv::Rv64>::new(rw, op); // 浮点运算与 XLEN 无关（原来也按 RV64 建）
    let Some(rs1) = e.get(arg) else { return false };
    let v = match classes {
        (Some(Class::F32), Some(Class::F64)) => e.v(&riscv::FcvtDS { rs1, ..Default::default() }),
        (Some(Class::F64), Some(Class::F32)) => e.v(&riscv::FcvtSD { rs1, ..Default::default() }),
        _ => return false,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fptrunc：`fcvt.s.d`
struct FPTrunc;

impl<'a> Rule<'a> for FPTrunc {
    type Root = llvm::FPTruncOp;

    fn rewrite(&self, r: &llvm::FPTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_resize(rw, op, r.arg, &r.res)
    }
}

/// llvm.bitcast：同类寄存器不用指令；整数 ⇄ 浮点用 `fmv`
struct Bitcast<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Bitcast<X> {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitcast::<X>(rw, op, r.arg, &r.res)
    }
}

/// 位转换：同类寄存器不用指令；整数 ⇄ 浮点用 `fmv`
pub(in super::super) fn bitcast<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    // `f64` 不能直接 fmv（RV32）：`i64` ↔ `f64` 经栈上的临时槽
    if !X::FMV_D {
        let from = rw.ssa().value(arg).ty().clone();
        if wide(&from, xlen) == Some(64) && Class::of_xlen(res, xlen) == Some(Class::F64) {
            let mut e = Emit::<X>::new(rw, op);
            let Some((lo, hi)) = e.pair(arg) else { return false };
            let v = pair_to_f64(&mut e, lo, hi);
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        if wide(res, xlen) == Some(64) && Class::of_xlen(&from, xlen) == Some(Class::F64) {
            let mut e = Emit::<X>::new(rw, op);
            let Some(x) = e.get(arg) else { return false };
            let (lo, hi) = f64_to_pair(&mut e, x);
            e.replace_pair(op, lo, hi);
            return true;
        }
    }
    let (Some(from), Some(to)) = (Class::of_xlen(rw.ssa().value(arg).ty(), xlen), Class::of_xlen(res, xlen)) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some(rs1) = e.get(arg) else { return false };
    let v = match (from, to) {
        (Class::X(a), Class::X(b)) if a == b => rs1,
        (Class::X(16), Class::H) | (Class::H, Class::X(16)) | (Class::H, Class::H) => rs1,
        (Class::F32, Class::F32) | (Class::F64, Class::F64) => rs1,
        (Class::X(32), Class::F32) => e.v(&riscv::FmvWX { rs1, ..Default::default() }),
        (Class::X(64), Class::F64) => e.v(&riscv::FmvDX { rs1, ..Default::default() }),
        (Class::F32, Class::X(32)) => e.v(&riscv::FmvXW { rs1, ..Default::default() }),
        (Class::F64, Class::X(64)) => e.v(&riscv::FmvXD { rs1, ..Default::default() }),
        _ => return false,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 浮点常量的位（`f32` 的 32 位按 RV64 约定符号扩展，见 [`FpWidth::literal_bits`](crate::behaviors::FpWidth::literal_bits)）
pub(super) fn const_bits(lit: &str, fw: FpWidth) -> Option<i64> {
    let b = fw.literal_bits(lit)?;
    Some(match fw {
        FpWidth::F64 => b,
        FpWidth::F32 => i64::from(b as i32),
    })
}

/// 最小 / 最大的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum MinMax {
    /// `minnumf` / `maxnumf`：NaN 让给另一边
    Num,
    /// `minimumf` / `maximumf`：NaN 传下去
    Imum,
}

/// 浮点最小 / 最大（`max` 为最大，`fmin` / `fmax`；`k` 为 [`MinMax::Imum`] 时有 NaN 就得 NaN）：转换并替换 `op`
pub(in super::super) fn fmin_max<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: MinMax, max: bool, lhs: ValueId, rhs: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let Some(c @ (Class::F32 | Class::F64)) = Class::of_xlen(res, xlen) else { return false };
    let fw = if c == Class::F64 { FpWidth::F64 } else { FpWidth::F32 };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let (rs1, rs2) = (a, b);
    let m = match (fw, max) {
        (FpWidth::F32, false) => e.v(&riscv::FminS { rs1, rs2, ..Default::default() }),
        (FpWidth::F32, true) => e.v(&riscv::FmaxS { rs1, rs2, ..Default::default() }),
        (FpWidth::F64, false) => e.v(&riscv::FminD { rs1, rs2, ..Default::default() }),
        (FpWidth::F64, true) => e.v(&riscv::FmaxD { rs1, rs2, ..Default::default() }),
    };
    let v = match k {
        MinMax::Num => m,
        MinMax::Imum => {
            let (oa, ob, nan) = if fw == FpWidth::F64 {
                (e.v(&riscv::FeqD { rs1: a, rs2: a, ..Default::default() }), e.v(&riscv::FeqD { rs1: b, rs2: b, ..Default::default() }), e.v(&riscv::FaddD { rs1, rs2, ..Default::default() }))
            } else {
                (e.v(&riscv::FeqS { rs1: a, rs2: a, ..Default::default() }), e.v(&riscv::FeqS { rs1: b, rs2: b, ..Default::default() }), e.v(&riscv::FaddS { rs1, rs2, ..Default::default() }))
            };
            let ord = e.and(oa, ob);
            select_value(&mut e, c, ord, m, nan)
        }
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.intr.maxnum
struct MaxNum<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for MaxNum<X> {
    type Root = llvm::MaxNumOp;

    fn rewrite(&self, r: &llvm::MaxNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, MinMax::Num, true, r.a, r.b, &r.res)
    }
}

/// llvm.intr.minnum
struct MinNum<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for MinNum<X> {
    type Root = llvm::MinNumOp;

    fn rewrite(&self, r: &llvm::MinNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, MinMax::Num, false, r.a, r.b, &r.res)
    }
}

/// llvm.intr.maximum
struct Maximum<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Maximum<X> {
    type Root = llvm::MaximumOp;

    fn rewrite(&self, r: &llvm::MaximumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, MinMax::Imum, true, r.a, r.b, &r.res)
    }
}

/// llvm.intr.minimum
struct Minimum<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Minimum<X> {
    type Root = llvm::MinimumOp;

    fn rewrite(&self, r: &llvm::MinimumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, MinMax::Imum, false, r.a, r.b, &r.res)
    }
}

/// RV32 上 `f64` 常量池里的全局量的名字前缀：后接 16 位十六进制的位（`__mliruno_f64_3fb999999999999a`）
pub(in super::super) const F64_POOL: &str = "__mliruno_f64_";

/// 浮点常量：位放进通用寄存器再 `fmv`（0 直接用 `x0`）。RV32 的 `f64` 不能 `fmv.d.x`：`f32` 能精确表示的
/// 经 `fcvt.d.s`，32 位整数能精确表示的经 `fcvt.d.w`，其余从常量池读（[`F64_POOL`]）
pub(in super::super) fn fconstant<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, value: &Attribute<'_>, res: &mlircontext::Type<'_>) -> bool {
    let fw = match Class::of(res) {
        Some(Class::F32) => FpWidth::F32,
        Some(Class::F64) => FpWidth::F64,
        _ => return false,
    };
    // 浮点类型的整数字面量（`0x7FF0000000000000 : f64`）是位型
    let (Attribute::Float { lit, .. } | Attribute::Int { lit, .. }) = value else { return false };
    let Some(bits) = const_bits(lit, fw) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let v = fbits_value(&mut e, fw, bits);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 位样式 `bits` 的浮点常量放进浮点寄存器：RV32 的 `f64` 能由 32 位整数 / `f32` 精确表示的经 `fcvt`，其余从常量池读
pub(super) fn fbits_value<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, fw: FpWidth, bits: i64) -> ValueId {
    if fw == FpWidth::F64 && !X::FMV_D {
        let x = f64::from_bits(bits as u64);
        if x == f64::from(x as i32) && !(x == 0.0 && x.is_sign_negative()) {
            let i = if x == 0.0 { e.zero() } else { e.li(i64::from(x as i32)) };
            e.v(&riscv::FcvtDW { rs1: i, ..Default::default() })
        } else if f64::from(x as f32) == x || x.is_nan() {
            let i = e.li(i64::from((x as f32).to_bits() as i32));
            let s = e.v(&riscv::FmvWX { rs1: i, ..Default::default() });
            e.v(&riscv::FcvtDS { rs1: s, ..Default::default() })
        } else {
            // 常量池：`auipc` + `fld %pcrel_lo`，池里的全局量由选指令 pass 在函数外补上（见 [`F64_POOL`]）
            let name = alloc::format!("{F64_POOL}{:016x}", bits as u64);
            let hi = e.v(&riscv::Auipc { imm: riscv::Hi20::Symbol(riscv::Symbol { name: name.into(), addend: 0 }), ..Default::default() });
            e.v(&riscv::Fld { rs1: hi, offset: riscv::Lo12::PcrelLo(hi), ..Default::default() })
        }
    } else {
        let x = if bits == 0 { e.zero() } else { e.li(bits) };
        match fw {
            FpWidth::F64 => e.v(&riscv::FmvDX { rs1: x, ..Default::default() }),
            FpWidth::F32 => e.v(&riscv::FmvWX { rs1: x, ..Default::default() }),
        }
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(FAdd).add(FSub).add(FMul).add(FDiv).add(FNeg).add(FCmp::<X> { _x: core::marker::PhantomData });
    t.add(SIToFP::<X> { _x: core::marker::PhantomData }).add(UIToFP::<X> { _x: core::marker::PhantomData }).add(FPToSI::<X> { _x: core::marker::PhantomData }).add(FPToUI::<X> { _x: core::marker::PhantomData }).add(FPExt).add(FPTrunc).add(Bitcast::<X> { _x: core::marker::PhantomData });
    t.add(MaxNum::<X> { _x: core::marker::PhantomData }).add(MinNum::<X> { _x: core::marker::PhantomData }).add(Maximum::<X> { _x: core::marker::PhantomData }).add(Minimum::<X> { _x: core::marker::PhantomData });
}
