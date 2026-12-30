//! 两倍 XLEN 宽的整数（RV32 的 `i64`）的 arith 规则：都用 `llvm_to_riscv` 的同名部件（`wide.rs`），值放在一对
//! 寄存器里。对应的整数规则（`int.rs`、`float.rs`）遇到这些类型不匹配，同一个根接着试这里的。不是 pass。

use crate::passes::RvXlen;
use mlirformat::dialects::arith;
use mlirformat::dialects::riscv::RiscvPsabi;

use crate::behaviors::op_rule;
use crate::passes::conversions::llvm_to_riscv::{
    Bit, Shift, wide_add, wide_bitwise, wide_constant, wide_divide, wide_extend, wide_fp_to_int, wide_icmp, wide_int_to_fp, wide_mul, wide_select, wide_shift, wide_sub,
    wide_truncate,
};
use super::int::cmpi_predicate;
use crate::RuleTable;

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: RiscvPsabi<X>) {
    t.add(op_rule(|r: &arith::AddI, op, rw| wide_add::<X>(rw, op, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::SubI, op, rw| wide_sub::<X>(rw, op, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::MulI, op, rw| wide_mul::<X>(rw, op, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::AndI, op, rw| wide_bitwise::<X>(rw, op, Bit::And, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::OrI, op, rw| wide_bitwise::<X>(rw, op, Bit::Or, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::XOrI, op, rw| wide_bitwise::<X>(rw, op, Bit::Xor, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::ShLI, op, rw| wide_shift::<X>(rw, op, Shift::Shl, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::ShRUI, op, rw| wide_shift::<X>(rw, op, Shift::LShr, r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::ShRSI, op, rw| wide_shift::<X>(rw, op, Shift::AShr, r.lhs, r.rhs)));
    t.add(op_rule(move |r: &arith::DivSI, op, rw| wide_divide(rw, op, cc, "div", r.lhs, r.rhs)));
    t.add(op_rule(move |r: &arith::DivUI, op, rw| wide_divide(rw, op, cc, "udiv", r.lhs, r.rhs)));
    t.add(op_rule(move |r: &arith::RemSI, op, rw| wide_divide(rw, op, cc, "mod", r.lhs, r.rhs)));
    t.add(op_rule(move |r: &arith::RemUI, op, rw| wide_divide(rw, op, cc, "umod", r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::CmpI, op, rw| wide_icmp::<X>(rw, op, cmpi_predicate(r.predicate), r.lhs, r.rhs)));
    t.add(op_rule(|r: &arith::Select, op, rw| wide_select::<X>(rw, op, r.condition, r.true_value, r.false_value, r.result)));
    t.add(op_rule(|r: &arith::ExtSI, op, rw| wide_extend::<X>(rw, op, true, r.input, r.out)));
    t.add(op_rule(|r: &arith::ExtUI, op, rw| wide_extend::<X>(rw, op, false, r.input, r.out)));
    t.add(op_rule(|r: &arith::TruncI, op, rw| wide_truncate::<X>(rw, op, r.input, r.out)));
    t.add(op_rule(|r: &arith::IndexCast, op, rw| wide_extend::<X>(rw, op, true, r.input, r.out) || wide_truncate::<X>(rw, op, r.input, r.out)));
    t.add(op_rule(|r: &arith::IndexCastUI, op, rw| wide_extend::<X>(rw, op, false, r.input, r.out) || wide_truncate::<X>(rw, op, r.input, r.out)));
    t.add(op_rule(|r: &arith::Constant, op, rw| wide_constant::<X>(rw, op, r.result)));
    t.add(op_rule(move |r: &arith::SIToFP, op, rw| wide_int_to_fp(rw, op, cc, true, r.input, r.out)));
    t.add(op_rule(move |r: &arith::UIToFP, op, rw| wide_int_to_fp(rw, op, cc, false, r.input, r.out)));
    t.add(op_rule(move |r: &arith::FPToSI, op, rw| wide_fp_to_int(rw, op, cc, true, r.input, r.out)));
    t.add(op_rule(move |r: &arith::FPToUI, op, rw| wide_fp_to_int(rw, op, cc, false, r.input, r.out)));
}
