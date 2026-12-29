//! arith 的浮点规则（F / D）：四则运算、取负、比较、最小最大、与整数的转换、精度转换、位转换。不是 pass。
//!
//! 四则、取负、精度转换、与整数的转换、位转换走公共的 Select（`behaviors/select/float.rs` 的 `register_arith_float`）；
//! 这里只剩比较与最小最大（用 `llvm_to_riscv` 的 [`fcmp`]、[`fmin_max`]）。`minnumf` / `maxnumf` 即
//! `fmin` / `fmax`（有一边是 NaN 时取另一边）；`minimumf` / `maximumf` 有 NaN 时要得 NaN：两边都有序时取
//! `fmin` / `fmax`，否则取 `a + b`。`remf` 要调库函数，不在这里（规则不匹配）。浮点常量见 `int.rs` 的
//! `arith.constant`。

use crate::passes::RvXlen;
use core::marker::PhantomData;

use mlircontext::OpId;
use mlirformat::dialects::llvm::FCmpPredicate;
use mlirformat::dialects::arith;

use crate::passes::conversions::llvm_to_riscv::{MinMax, fcmp, fmin_max};
use crate::{Rewriter, Rule, RuleTable};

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
        let h4 = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &h4)
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MaxNumF, X> {
    type Root = arith::MaxNumF;

    fn rewrite(&self, r: &arith::MaxNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h3 = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &h3)
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MinimumF, X> {
    type Root = arith::MinimumF;

    fn rewrite(&self, r: &arith::MinimumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &h2)
    }
}

impl<'a, X: RvXlen> Rule<'a> for FMinMax<arith::MaximumF, X> {
    type Root = arith::MaximumF;

    fn rewrite(&self, r: &arith::MaximumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        fmin_max::<X>(rw, op, self.k, self.max, r.lhs, r.rhs, &h1)
    }
}

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(FMinMax::<arith::MinNumF, X>::new(MinMax::Num, false));
    t.add(FMinMax::<arith::MaxNumF, X>::new(MinMax::Num, true));
    t.add(FMinMax::<arith::MinimumF, X>::new(MinMax::Imum, false));
    t.add(FMinMax::<arith::MaximumF, X>::new(MinMax::Imum, true));
    t.add(CmpF::<X> { _x: core::marker::PhantomData });
}
