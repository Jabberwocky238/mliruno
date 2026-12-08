//! arith 的浮点规则（F / D）：四则运算、取负、比较、最小最大、与整数的转换、精度转换、位转换。不是 pass。
//!
//! 能对上 llvm op 的直接用 `llvm_to_riscv` 的部件（[`fbinary`]、[`fcmp`] …）。`minnumf` / `maxnumf` 即
//! `fmin` / `fmax`（有一边是 NaN 时取另一边）；`minimumf` / `maximumf` 有 NaN 时要得 NaN：两边都有序时取
//! `fmin` / `fmax`，否则取 `a + b`。`remf` 要调库函数，不在这里（规则不匹配）。浮点常量见 `int.rs` 的
//! `arith.constant`。

use core::marker::PhantomData;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::FCmpPredicate;
use mlirformat::dialects::{arith, riscv};

use super::super::Cast;
use super::super::llvm_to_riscv::{Class, Emit, FBin, bitcast, fbinary, fcmp, fneg, fp_resize, fp_to_int, int_to_fp, select_value};
use crate::{Rewriter, Rule, RuleTable};

/// 浮点二元运算的规则：根是 `T`
struct FBinary<T> {
    k: FBin,
    _t: PhantomData<fn() -> T>,
}

impl<T> FBinary<T> {
    const fn new(k: FBin) -> Self {
        Self { k, _t: PhantomData }
    }
}

impl<'a> Rule<'a> for FBinary<arith::AddF> {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, self.k, r.lhs, r.rhs, &r.result)
    }
}

impl<'a> Rule<'a> for FBinary<arith::SubF> {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, self.k, r.lhs, r.rhs, &r.result)
    }
}

impl<'a> Rule<'a> for FBinary<arith::MulF> {
    type Root = arith::MulF;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, self.k, r.lhs, r.rhs, &r.result)
    }
}

impl<'a> Rule<'a> for FBinary<arith::DivF> {
    type Root = arith::DivF;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, self.k, r.lhs, r.rhs, &r.result)
    }
}

/// arith.negf
struct NegF;

impl<'a> Rule<'a> for NegF {
    type Root = arith::NegF;

    fn rewrite(&self, r: &arith::NegF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fneg(rw, op, r.operand, &r.result)
    }
}

/// `arith.cmpf` 的谓词对应的 llvm 谓词
const fn cmpf_predicate(p: arith::CmpFPredicate) -> FCmpPredicate {
    match p {
        arith::CmpFPredicate::AlwaysFalse => FCmpPredicate::False,
        arith::CmpFPredicate::oeq => FCmpPredicate::Oeq,
        arith::CmpFPredicate::ogt => FCmpPredicate::Ogt,
        arith::CmpFPredicate::oge => FCmpPredicate::Oge,
        arith::CmpFPredicate::olt => FCmpPredicate::Olt,
        arith::CmpFPredicate::ole => FCmpPredicate::Ole,
        arith::CmpFPredicate::one => FCmpPredicate::One,
        arith::CmpFPredicate::ord => FCmpPredicate::Ord,
        arith::CmpFPredicate::ueq => FCmpPredicate::Ueq,
        arith::CmpFPredicate::ugt => FCmpPredicate::Ugt,
        arith::CmpFPredicate::uge => FCmpPredicate::Uge,
        arith::CmpFPredicate::ult => FCmpPredicate::Ult,
        arith::CmpFPredicate::ule => FCmpPredicate::Ule,
        arith::CmpFPredicate::une => FCmpPredicate::Une,
        arith::CmpFPredicate::uno => FCmpPredicate::Uno,
        arith::CmpFPredicate::AlwaysTrue => FCmpPredicate::True,
    }
}

/// arith.cmpf
struct CmpF {
    xlen: u32,
}

impl<'a> Rule<'a> for CmpF {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fcmp(rw, op, self.xlen, cmpf_predicate(r.predicate), r.lhs, r.rhs)
    }
}

/// 最小 / 最大的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MinMax {
    /// `minnumf` / `maxnumf`：NaN 让给另一边
    Num,
    /// `minimumf` / `maximumf`：NaN 传下去
    Imum,
}

/// 浮点最小 / 最大（`max` 为最大）：转换并替换 `op`
fn min_max(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, k: MinMax, max: bool, lhs: ValueId, rhs: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(c @ (Class::F32 | Class::F64)) = Class::of_xlen(res, xlen) else { return false };
    let double = c == Class::F64;
    let mut e = Emit::with_xlen(rw, op, xlen);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let (rs1, rs2) = (a, b);
    let m = match (double, max) {
        (false, false) => e.v(&riscv::FminS { rs1, rs2, ..Default::default() }),
        (false, true) => e.v(&riscv::FmaxS { rs1, rs2, ..Default::default() }),
        (true, false) => e.v(&riscv::FminD { rs1, rs2, ..Default::default() }),
        (true, true) => e.v(&riscv::FmaxD { rs1, rs2, ..Default::default() }),
    };
    let v = match k {
        MinMax::Num => m,
        MinMax::Imum => {
            let (oa, ob, nan) = if double {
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

/// 浮点最小 / 最大的规则：根是 `T`
struct FMinMax<T> {
    k: MinMax,
    max: bool,
    xlen: u32,
    _t: PhantomData<fn() -> T>,
}

impl<T> FMinMax<T> {
    const fn new(k: MinMax, max: bool, xlen: u32) -> Self {
        Self { k, max, xlen, _t: PhantomData }
    }
}

impl<'a> Rule<'a> for FMinMax<arith::MinNumF> {
    type Root = arith::MinNumF;

    fn rewrite(&self, r: &arith::MinNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, self.xlen, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

impl<'a> Rule<'a> for FMinMax<arith::MaxNumF> {
    type Root = arith::MaxNumF;

    fn rewrite(&self, r: &arith::MaxNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, self.xlen, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

impl<'a> Rule<'a> for FMinMax<arith::MinimumF> {
    type Root = arith::MinimumF;

    fn rewrite(&self, r: &arith::MinimumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, self.xlen, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

impl<'a> Rule<'a> for FMinMax<arith::MaximumF> {
    type Root = arith::MaximumF;

    fn rewrite(&self, r: &arith::MaximumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, self.xlen, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

/// 浮点与整数的转换的规则：根是 `T`，`signed` 为有符号
struct Convert<T> {
    signed: bool,
    xlen: u32,
    _t: PhantomData<fn() -> T>,
}

impl<T> Convert<T> {
    const fn new(signed: bool, xlen: u32) -> Self {
        Self { signed, xlen, _t: PhantomData }
    }
}

impl<'a> Rule<'a> for Convert<arith::SIToFP> {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Convert<arith::UIToFP> {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Convert<arith::FPToSI> {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Convert<arith::FPToUI> {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

/// arith.extf：`fcvt.d.s`
struct ExtF;

impl<'a> Rule<'a> for ExtF {
    type Root = arith::ExtF;

    fn rewrite(&self, r: &arith::ExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_resize(rw, op, r.input, &r.out)
    }
}

/// arith.truncf：`fcvt.s.d`（舍入模式只做缺省的）
struct TruncF;

impl<'a> Rule<'a> for TruncF {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        r.roundingmode.is_none() && fp_resize(rw, op, r.input, &r.out)
    }
}

/// arith.bitcast
struct Bitcast {
    xlen: u32,
}

impl<'a> Rule<'a> for Bitcast {
    type Root = arith::Bitcast;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitcast(rw, op, self.xlen, r.input, &r.out)
    }
}

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register(t: &mut RuleTable, xlen: u32) {
    t.add(FBinary::<arith::AddF>::new(FBin::Add));
    t.add(FBinary::<arith::SubF>::new(FBin::Sub));
    t.add(FBinary::<arith::MulF>::new(FBin::Mul));
    t.add(FBinary::<arith::DivF>::new(FBin::Div));
    t.add(FMinMax::<arith::MinNumF>::new(MinMax::Num, false, xlen));
    t.add(FMinMax::<arith::MaxNumF>::new(MinMax::Num, true, xlen));
    t.add(FMinMax::<arith::MinimumF>::new(MinMax::Imum, false, xlen));
    t.add(FMinMax::<arith::MaximumF>::new(MinMax::Imum, true, xlen));
    t.add(Convert::<arith::SIToFP>::new(true, xlen)).add(Convert::<arith::UIToFP>::new(false, xlen));
    t.add(Convert::<arith::FPToSI>::new(true, xlen)).add(Convert::<arith::FPToUI>::new(false, xlen));
    t.add(NegF).add(CmpF { xlen }).add(ExtF).add(TruncF).add(Bitcast { xlen });
}
