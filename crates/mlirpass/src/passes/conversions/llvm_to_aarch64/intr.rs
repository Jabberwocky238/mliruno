//! aarch64 自己的 llvm 内建函数选指令规则；与目标无关的（`memcpy`、`ctlz`、`bswap`、最值、饱和加减……）在
//! `conversions/isel/intr.rs`。
//!
//! - `fabs`：`fabs`；`maxnum` / `minnum`：`fmaxnm` / `fminnm`。
//! - `llvm.aarch64.neon.pmull64(i64, i64)`：两个源各 `fmov d, x` 后 `pmull`；结果是 `vector<16xi8>`（同 LLVM）就是那个 q 寄存器，
//!   是 `i128` 时低半 `fmov x, d`、高半 `ext #8` 后 `fmov x, d`，放一对 `x`。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::aarch64::{self, FloatReg, FpSize, Fpr};
use mlirformat::dialects::llvm;

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{Class, Emit, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 浮点类的大小；不是 f32 / f64 时为 `None`
fn fp(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<FloatReg> {
    Class::of(rw.ssa().value(v).ty()).and_then(Class::fp).map(|size| FloatReg { size, num: None })
}

struct FAbs;

impl<'a> Rule<'a> for FAbs {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.in_) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.v(&aarch64::Fabs { rn: x, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct MaxNum;

impl<'a> Rule<'a> for MaxNum {
    type Root = llvm::MaxNumOp;

    fn rewrite(&self, r: &llvm::MaxNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.a) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(x), Some(y)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = e.v(&aarch64::Fmaxnm { rn: x, rm: y, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct MinNum;

impl<'a> Rule<'a> for MinNum {
    type Root = llvm::MinNumOp;

    fn rewrite(&self, r: &llvm::MinNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.a) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(x), Some(y)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = e.v(&aarch64::Fminnm { rn: x, rm: y, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct Pmull64;

impl<'a> Rule<'a> for Pmull64 {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(&r.intrin, mlircontext::Attribute::Str { lit, .. } if &**lit == "llvm.aarch64.neon.pmull64") || r.args.len() != 2 {
            return false;
        }
        let d = Fpr { size: FpSize::D, num: None };
        let mut e = Emit::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.args[0]), e.get(r.args[1])) else { return false };
        let a = e.v(&aarch64::FmovToFp { rn: a, rd: d, wide: true });
        let b = e.v(&aarch64::FmovToFp { rn: b, rd: d, wide: true });
        let p = e.v(&aarch64::Pmull { rn: a, rm: b, rd: aarch64::V1q::default(), ..Default::default() });
        // LLVM 的签名是 `<16 x i8>`（向量放一个 q 寄存器）；`i128` 的放一对 x
        if !r.results.first().is_some_and(super::emit::is_wide) {
            Cast::replace(e.rw, op, &[p]);
            return true;
        }
        let lo = e.v(&aarch64::FmovToGp { rn: p, rd: XV, from: FpSize::D });
        let hi = e.v(&aarch64::ExtV { rn: p, rm: p, imm: mlirformat::UImm::<4>(8), rd: aarch64::VBytes::Q, ..Default::default() });
        let hi = e.v(&aarch64::FmovToGp { rn: hi, rd: XV, from: FpSize::D });
        Cast::replace_many(e.rw, op, &[lo, hi]);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(FAbs).add(MaxNum).add(MinNum);
    t.add(Pmull64);
}
