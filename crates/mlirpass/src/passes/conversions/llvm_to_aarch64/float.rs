//! 浮点的选指令规则：四则运算、取负、比较、与整数的转换、精度转换、位转换、常量。不是 pass。
//!
//! - `fcmp` 之后按条件码取值（同 LLVM `changeFPCCToAArch64CC`）：`oeq` eq、`ogt` gt、`oge` ge、`olt` mi、`ole` ls、
//!   `ord` vc、`uno` vs、`ugt` hi、`uge` pl、`ult` lt、`ule` le、`une` ne；`one` 为 mi 或 gt、`ueq` 为 eq 或 vs（两个 `cset` 相或）。
//! - 浮点转整数向零舍入（`fcvtzs` / `fcvtzu`，64 位形式），窄于 64 位的结果按约定补符号扩展。
//! - 常量：位放进通用寄存器再 `fmov`（0 直接用零寄存器）。
//! - `frem` 等要调库函数的不在这里（规则不匹配）。

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::aarch64::{self, FpSize, Fpr, Gpr, Round};
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{Class, Emit, XV, fv};
use crate::{Rewriter, Rule, RuleTable};

/// 浮点二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FBin {
    Add,
    Sub,
    Mul,
    Div,
}

fn fbinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(size) = Class::of(res).and_then(Class::fp) else { return false };
    let mut e = Emit::new(rw, op);
    let (Some(rn), Some(rm)) = (e.get(lhs), e.get(rhs)) else { return false };
    let rd = fv(size);
    let v = match k {
        FBin::Add => e.v(&aarch64::Fadd { rn, rm, rd, ..Default::default() }),
        FBin::Sub => e.v(&aarch64::Fsub { rn, rm, rd, ..Default::default() }),
        FBin::Mul => e.v(&aarch64::Fmul { rn, rm, rd, ..Default::default() }),
        FBin::Div => e.v(&aarch64::Fdiv { rn, rm, rd, ..Default::default() }),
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

/// llvm.fneg
struct FNeg;

impl<'a> Rule<'a> for FNeg {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(size) = Class::of(&r.res).and_then(Class::fp) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(rn) = e.get(r.operand) else { return false };
        let v = e.v(&aarch64::Fneg { rn, rd: fv(size), ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `fcmp` 之后的条件码，要两个条件相或的给出第二个；`false` / `true` 为 `None`
pub(super) fn fcmp_cond(p: FCmpPredicate) -> Option<(u8, Option<u8>)> {
    Some(match p {
        FCmpPredicate::Oeq => (0, None),
        FCmpPredicate::Ogt => (12, None),
        FCmpPredicate::Oge => (10, None),
        FCmpPredicate::Olt => (4, None),
        FCmpPredicate::Ole => (9, None),
        FCmpPredicate::One => (4, Some(12)),
        FCmpPredicate::Ord => (7, None),
        FCmpPredicate::Uno => (6, None),
        FCmpPredicate::Ueq => (0, Some(6)),
        FCmpPredicate::Ugt => (8, None),
        FCmpPredicate::Uge => (5, None),
        FCmpPredicate::Ult => (11, None),
        FCmpPredicate::Ule => (13, None),
        FCmpPredicate::Une => (1, None),
        FCmpPredicate::False | FCmpPredicate::True => return None,
    })
}

/// `fcmp a, b`，返回标志
pub(super) fn fcmp(e: &mut Emit<'_, '_, '_>, c: &llvm::FCmpOp) -> Option<ValueId> {
    let size = Class::of(e.rw.ssa().value(c.lhs).ty()).and_then(Class::fp)?;
    let (rn, rm) = (e.get(c.lhs)?, e.get(c.rhs)?);
    Some(e.v(&aarch64::Fcmp { rn, rm, size, ..Default::default() }))
}

/// llvm.fcmp：只被同一块里的 `cond_br` 用一次（且只要一个条件）时留给 `cond_br`
struct FCmp;

impl<'a> Rule<'a> for FCmp {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let cond = fcmp_cond(r.predicate);
        if matches!(cond, Some((_, None))) && super::super::isel::fused_into_branch(rw, op).is_some() {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let v = match cond {
            None => e.li(i64::from(r.predicate == FCmpPredicate::True)),
            Some((c1, c2)) => {
                let Some(flags) = fcmp(&mut e, r) else { return false };
                let x = e.setcc(flags, c1);
                match c2 {
                    None => x,
                    Some(c2) => {
                        let y = e.setcc(flags, c2);
                        e.or(x, y)
                    }
                }
            }
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 整数转浮点：`signed` 为 `sitofp`（一律 64 位形式：值已按约定扩展）
fn int_to_fp(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(w) = Class::of(rw.ssa().value(arg).ty()).and_then(Class::width) else { return false };
    let Some(size) = Class::of(res).and_then(Class::fp) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let rn = match (w, signed) {
        // i1 为 0 / 1：有符号时 1 即 -1
        (1, true) => e.neg(a),
        (1, false) | (64, _) | (_, true) => a,
        (_, false) => e.zext(a, w),
    };
    let v = e.v(&aarch64::Cvtf { rn, rd: Fpr { size, num: None }, wide: true, signed });
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.sitofp
struct SIToFP;

impl<'a> Rule<'a> for SIToFP {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, true, r.arg, &r.res)
    }
}

/// llvm.uitofp
struct UIToFP;

impl<'a> Rule<'a> for UIToFP {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, false, r.arg, &r.res)
    }
}

/// 浮点转整数（向零舍入）：`signed` 为 `fptosi`
fn fp_to_int(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(w) = Class::of(res).and_then(Class::width) else { return false };
    let Some(from) = Class::of(rw.ssa().value(arg).ty()).and_then(Class::fp) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(rn) = e.get(arg) else { return false };
    let v = e.v(&aarch64::FcvtInt { rn, rd: XV, from, round: Round::Z, signed });
    let v = match w {
        1 => e.and_imm(v, 1),
        2..64 => e.sext(v, w),
        _ => v,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fptosi
struct FPToSI;

impl<'a> Rule<'a> for FPToSI {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, true, r.arg, &r.res)
    }
}

/// llvm.fptoui
struct FPToUI;

impl<'a> Rule<'a> for FPToUI {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, false, r.arg, &r.res)
    }
}

/// 精度转换（`fcvt`）
fn fp_convert(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let (Some(from), Some(to)) = (Class::of(rw.ssa().value(arg).ty()).and_then(Class::fp), Class::of(res).and_then(Class::fp)) else { return false };
    if from == to {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(rn) = e.get(arg) else { return false };
    let v = e.v(&aarch64::Fcvt { rn, rd: Fpr { size: to, num: None }, from });
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fpext
struct FPExt;

impl<'a> Rule<'a> for FPExt {
    type Root = llvm::FPExtOp;

    fn rewrite(&self, r: &llvm::FPExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_convert(rw, op, r.arg, &r.res)
    }
}

/// llvm.fptrunc
struct FPTrunc;

impl<'a> Rule<'a> for FPTrunc {
    type Root = llvm::FPTruncOp;

    fn rewrite(&self, r: &llvm::FPTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_convert(rw, op, r.arg, &r.res)
    }
}

/// llvm.bitcast：同类寄存器不用指令；整数 ⇄ 浮点用 `fmov`（32 位整数取出后补符号扩展）
struct Bitcast;

impl<'a> Rule<'a> for Bitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(from), Some(to)) = (Class::of(rw.ssa().value(r.arg).ty()), Class::of(&r.res)) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(rn) = e.get(r.arg) else { return false };
        let v = match (from, to) {
            (Class::X(a), Class::X(b)) if a == b => rn,
            (Class::F32, Class::F32) | (Class::F64, Class::F64) => rn,
            (Class::X(32), Class::F32) => e.v(&aarch64::FmovToFp { rn, rd: Fpr { size: FpSize::S, num: None }, wide: false }),
            (Class::X(64), Class::F64) => e.v(&aarch64::FmovToFp { rn, rd: Fpr { size: FpSize::D, num: None }, wide: true }),
            (Class::F32, Class::X(32)) => {
                let w = e.v(&aarch64::FmovToGp { rn, rd: Gpr { wide: false, num: None }, from: FpSize::S });
                e.sext(w, 32)
            }
            (Class::F64, Class::X(64)) => e.v(&aarch64::FmovToGp { rn, rd: XV, from: FpSize::D }),
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 浮点常量的原文换成位（`1.5`、`-0.0`、`0x7FC00000`）
fn float_bits(lit: &str, double: bool) -> Option<i64> {
    let lit = lit.trim();
    if let Some(h) = lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
        return Some(u64::from_str_radix(h, 16).ok()? as i64);
    }
    let x: f64 = lit.parse().ok()?;
    Some(if double { x.to_bits() as i64 } else { i64::from((x as f32).to_bits()) })
}

/// llvm.mlir.constant（浮点）：位放进通用寄存器再 `fmov`（0 直接用零寄存器）
struct FConstant;

impl<'a> Rule<'a> for FConstant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(size) = Class::of(&r.res).and_then(Class::fp) else { return false };
        // 浮点类型的整数字面量（`0x7FF0000000000000 : f64`）是位型
        let (Attribute::Float { lit, .. } | Attribute::Int { lit, .. }) = &r.value else { return false };
        let Some(bits) = float_bits(lit, size == FpSize::D) else { return false };
        let mut e = Emit::new(rw, op);
        let x = if bits == 0 { e.zero() } else { e.li(bits) };
        let v = e.v(&aarch64::FmovToFp { rn: x, rd: Fpr { size, num: None }, wide: size == FpSize::D });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则
/// llvm.select（浮点）：`cmp c, #0` + `fcsel`；整数见 `conversions/isel/int.rs`
struct FSelect;

impl<'a> Rule<'a> for FSelect {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(size) = Class::of(&r.res).and_then(Class::fp) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(c), Some(a), Some(b)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let flags = e.cmp_imm(c, 0);
        let v = e.v(&aarch64::Fcsel { rn: a, rm: b, flags, rd: fv(size), cond: aarch64::Cond(1), ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（浮点）：零寄存器 `fmov` 过去
fn fzero(rw: &mut Rewriter<'_, '_>, op: OpId, ty: &mlircontext::Type<'_>) -> bool {
    let Some(size) = Class::of(ty).and_then(Class::fp) else { return false };
    let mut e = Emit::new(rw, op);
    let x = e.zero();
    let v = e.v(&aarch64::FmovToFp { rn: x, rd: Fpr { size, num: None }, wide: size == FpSize::D });
    Cast::replace(e.rw, op, &[v]);
    true
}

struct FZero;

impl<'a> Rule<'a> for FZero {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, r: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fzero(rw, op, &r.res)
    }
}

struct FPoison;

impl<'a> Rule<'a> for FPoison {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, r: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fzero(rw, op, &r.res)
    }
}

struct FUndef;

impl<'a> Rule<'a> for FUndef {
    type Root = llvm::UndefOp;

    fn rewrite(&self, r: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fzero(rw, op, &r.res)
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(FAdd).add(FSub).add(FMul).add(FDiv).add(FNeg).add(FCmp).add(FSelect).add(FZero).add(FPoison).add(FUndef);
    t.add(SIToFP).add(UIToFP).add(FPToSI).add(FPToUI).add(FPExt).add(FPTrunc).add(Bitcast).add(FConstant);
}
