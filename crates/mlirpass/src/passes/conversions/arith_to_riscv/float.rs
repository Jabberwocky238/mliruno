//! arith 的浮点规则（F / D）：四则运算、取负、比较、最小最大、与整数的转换、精度转换、位转换。不是 pass。
//!
//! 能对上 llvm op 的直接用 `llvm_to_riscv` 的部件（[`fbinary`]、[`fcmp`] …）。`minnumf` / `maxnumf` 即
//! `fmin` / `fmax`（有一边是 NaN 时取另一边）；`minimumf` / `maximumf` 有 NaN 时要得 NaN：两边都有序时取
//! `fmin` / `fmax`，否则取 `a + b`。`remf` 要调库函数，不在这里（规则不匹配）。浮点常量见 `int.rs` 的
//! `arith.constant`。

use crate::passes::RvXlen;
use core::marker::PhantomData;

use mlircontext::OpId;
use mlirformat::dialects::llvm::FCmpPredicate;
use mlirformat::dialects::arith;

use super::super::llvm_to_riscv::{FBin, MinMax, bitcast, fbinary, fcmp, fmin_max, fneg, fp_resize, fp_to_int, int_to_fp};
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
struct CmpF<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CmpF<X> {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fcmp::<X>(rw, op, cmpf_predicate(r.predicate), r.lhs, r.rhs)
    }
}

/// 浮点最小 / 最大的规则：根是 `T`
struct FMinMax<T, X> {
    k: MinMax,
    max: bool,
    _x: core::marker::PhantomData<fn() -> X>,
    _t: PhantomData<fn() -> T>,
}

impl<T, X: RvXlen> FMinMax<T, X> {
    const fn new(k: MinMax, max: bool) -> Self {
        Self { k, max, _x: core::marker::PhantomData, _t: PhantomData }
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MinNumF, X> {
    type Root = arith::MinNumF;

    fn rewrite(&self, r: &arith::MinNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MaxNumF, X> {
    type Root = arith::MaxNumF;

    fn rewrite(&self, r: &arith::MaxNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MinimumF, X> {
    type Root = arith::MinimumF;

    fn rewrite(&self, r: &arith::MinimumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MaximumF, X> {
    type Root = arith::MaximumF;

    fn rewrite(&self, r: &arith::MaximumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &r.result)
    }
}

/// 浮点与整数的转换的规则：根是 `T`，`signed` 为有符号
struct Convert<T, X> {
    signed: bool,
    _x: core::marker::PhantomData<fn() -> X>,
    _t: PhantomData<fn() -> T>,
}

impl<T, X: RvXlen> Convert<T, X> {
    const fn new(signed: bool) -> Self {
        Self { signed, _x: core::marker::PhantomData, _t: PhantomData }
    }
}

impl<'a, X: RvXlen> Rule<'a> for Convert<arith::SIToFP, X> {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Convert<arith::UIToFP, X> {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Convert<arith::FPToSI, X> {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Convert<arith::FPToUI, X> {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<X>(rw, op, self.signed, r.input, &r.out)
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
struct Bitcast<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Bitcast<X> {
    type Root = arith::Bitcast;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitcast::<X>(rw, op, r.input, &r.out)
    }
}

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(FBinary::<arith::AddF>::new(FBin::Add));
    t.add(FBinary::<arith::SubF>::new(FBin::Sub));
    t.add(FBinary::<arith::MulF>::new(FBin::Mul));
    t.add(FBinary::<arith::DivF>::new(FBin::Div));
    t.add(FMinMax::<arith::MinNumF, X>::new(MinMax::Num, false));
    t.add(FMinMax::<arith::MaxNumF, X>::new(MinMax::Num, true));
    t.add(FMinMax::<arith::MinimumF, X>::new(MinMax::Imum, false));
    t.add(FMinMax::<arith::MaximumF, X>::new(MinMax::Imum, true));
    t.add(Convert::<arith::SIToFP, X>::new(true)).add(Convert::<arith::UIToFP, X>::new(false));
    t.add(Convert::<arith::FPToSI, X>::new(true)).add(Convert::<arith::FPToUI, X>::new(false));
    t.add(NegF).add(CmpF::<X> { _x: core::marker::PhantomData }).add(ExtF).add(TruncF).add(Bitcast::<X> { _x: core::marker::PhantomData });
}
