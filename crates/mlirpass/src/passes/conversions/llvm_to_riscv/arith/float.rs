//! arith 的浮点规则（F / D）：四则运算、取负、比较、最小最大、与整数的转换、精度转换、位转换。不是 pass。
//!
//! 四则、取负、精度转换、与整数的转换、位转换走公共的 Select（`behaviors/select/float.rs` 的 `register_arith_float`）；
//! 这里只剩比较与最小最大（用 `llvm_to_riscv` 的 [`fcmp`]、[`fmin_max`]）。`minnumf` / `maxnumf` 即
//! `fmin` / `fmax`（有一边是 NaN 时取另一边）；`minimumf` / `maximumf` 有 NaN 时要得 NaN：两边都有序时取
//! `fmin` / `fmax`，否则取 `a + b`。`remf` 要调库函数，不在这里（规则不匹配）。浮点常量见 `int.rs` 的
//! `arith.constant`。

use crate::passes::RvXlen;

use mlirformat::dialects::llvm::FCmpPredicate;
use mlirformat::dialects::arith;

use crate::behaviors::op_rule;
use crate::passes::conversions::llvm_to_riscv::{MinMax, fcmp, fmin_max};
use crate::RuleTable;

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

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(op_rule(|r: &arith::MinNumF, op, rw| fmin_max::<X>(rw, op, MinMax::Num, false, r.lhs, r.rhs, r.result)));
    t.add(op_rule(|r: &arith::MaxNumF, op, rw| fmin_max::<X>(rw, op, MinMax::Num, true, r.lhs, r.rhs, r.result)));
    t.add(op_rule(|r: &arith::MinimumF, op, rw| fmin_max::<X>(rw, op, MinMax::Imum, false, r.lhs, r.rhs, r.result)));
    t.add(op_rule(|r: &arith::MaximumF, op, rw| fmin_max::<X>(rw, op, MinMax::Imum, true, r.lhs, r.rhs, r.result)));
    t.add(op_rule(|r: &arith::CmpF, op, rw| fcmp::<X>(rw, op, cmpf_predicate(r.predicate), r.lhs, r.rhs)));
}
