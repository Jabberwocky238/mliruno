//! 两倍 XLEN 宽的整数（RV32 的 `i64`）的 arith 规则：都用 `llvm_to_riscv` 的同名部件（`wide.rs`），值放在一对
//! 寄存器里。对应的整数规则（`int.rs`、`float.rs`）遇到这些类型不匹配，同一个根接着试这里的。不是 pass。

use mlircontext::OpId;
use mlirformat::dialects::arith;

use super::super::llvm_to_riscv::{
    Bit, Conv, Shift, wide_add, wide_bitwise, wide_constant, wide_divide, wide_extend, wide_fp_to_int, wide_icmp, wide_int_to_fp, wide_mul, wide_select, wide_shift, wide_sub,
    wide_truncate,
};
use super::int::cmpi_predicate;
use crate::{Rewriter, Rule, RuleTable};

/// arith.addi
struct AddI {
    xlen: u32,
}

impl<'a> Rule<'a> for AddI {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_add(rw, op, self.xlen, r.lhs, r.rhs)
    }
}

/// arith.subi
struct SubI {
    xlen: u32,
}

impl<'a> Rule<'a> for SubI {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_sub(rw, op, self.xlen, r.lhs, r.rhs)
    }
}

/// arith.muli
struct MulI {
    xlen: u32,
}

impl<'a> Rule<'a> for MulI {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_mul(rw, op, self.xlen, r.lhs, r.rhs)
    }
}

/// arith.andi
struct AndI {
    xlen: u32,
}

impl<'a> Rule<'a> for AndI {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_bitwise(rw, op, self.xlen, Bit::And, r.lhs, r.rhs)
    }
}

/// arith.ori
struct OrI {
    xlen: u32,
}

impl<'a> Rule<'a> for OrI {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_bitwise(rw, op, self.xlen, Bit::Or, r.lhs, r.rhs)
    }
}

/// arith.xori
struct XOrI {
    xlen: u32,
}

impl<'a> Rule<'a> for XOrI {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_bitwise(rw, op, self.xlen, Bit::Xor, r.lhs, r.rhs)
    }
}

/// arith.shli
struct ShLI {
    xlen: u32,
}

impl<'a> Rule<'a> for ShLI {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_shift(rw, op, self.xlen, Shift::Shl, r.lhs, r.rhs)
    }
}

/// arith.shrui
struct ShRUI {
    xlen: u32,
}

impl<'a> Rule<'a> for ShRUI {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_shift(rw, op, self.xlen, Shift::LShr, r.lhs, r.rhs)
    }
}

/// arith.shrsi
struct ShRSI {
    xlen: u32,
}

impl<'a> Rule<'a> for ShRSI {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_shift(rw, op, self.xlen, Shift::AShr, r.lhs, r.rhs)
    }
}

/// arith.divsi
struct DivSI {
    cc: Conv,
}

impl<'a> Rule<'a> for DivSI {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "div", r.lhs, r.rhs)
    }
}

/// arith.divui
struct DivUI {
    cc: Conv,
}

impl<'a> Rule<'a> for DivUI {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "udiv", r.lhs, r.rhs)
    }
}

/// arith.remsi
struct RemSI {
    cc: Conv,
}

impl<'a> Rule<'a> for RemSI {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "mod", r.lhs, r.rhs)
    }
}

/// arith.remui
struct RemUI {
    cc: Conv,
}

impl<'a> Rule<'a> for RemUI {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "umod", r.lhs, r.rhs)
    }
}

/// arith.cmpi
struct CmpI {
    xlen: u32,
}

impl<'a> Rule<'a> for CmpI {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_icmp(rw, op, self.xlen, cmpi_predicate(r.predicate), r.lhs, r.rhs)
    }
}

/// arith.select
struct Select {
    xlen: u32,
}

impl<'a> Rule<'a> for Select {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_select(rw, op, self.xlen, r.condition, r.true_value, r.false_value, &r.result)
    }
}

/// arith.extsi
struct ExtSI {
    xlen: u32,
}

impl<'a> Rule<'a> for ExtSI {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_extend(rw, op, self.xlen, true, r.input, &r.out)
    }
}

/// arith.extui
struct ExtUI {
    xlen: u32,
}

impl<'a> Rule<'a> for ExtUI {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_extend(rw, op, self.xlen, false, r.input, &r.out)
    }
}

/// arith.trunci
struct TruncI {
    xlen: u32,
}

impl<'a> Rule<'a> for TruncI {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_truncate(rw, op, self.xlen, r.input, &r.out)
    }
}

/// arith.index_cast
struct IndexCast {
    xlen: u32,
}

impl<'a> Rule<'a> for IndexCast {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_extend(rw, op, self.xlen, true, r.input, &r.out) || wide_truncate(rw, op, self.xlen, r.input, &r.out)
    }
}

/// arith.index_castui
struct IndexCastUI {
    xlen: u32,
}

impl<'a> Rule<'a> for IndexCastUI {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_extend(rw, op, self.xlen, false, r.input, &r.out) || wide_truncate(rw, op, self.xlen, r.input, &r.out)
    }
}

/// arith.constant
struct Constant {
    xlen: u32,
}

impl<'a> Rule<'a> for Constant {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_constant(rw, op, self.xlen, &r.result)
    }
}

/// arith.sitofp
struct SIToFP {
    cc: Conv,
}

impl<'a> Rule<'a> for SIToFP {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_int_to_fp(rw, op, self.cc, true, r.input, &r.out)
    }
}

/// arith.uitofp
struct UIToFP {
    cc: Conv,
}

impl<'a> Rule<'a> for UIToFP {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_int_to_fp(rw, op, self.cc, false, r.input, &r.out)
    }
}

/// arith.fptosi
struct FPToSI {
    cc: Conv,
}

impl<'a> Rule<'a> for FPToSI {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_fp_to_int(rw, op, self.cc, true, r.input, &r.out)
    }
}

/// arith.fptoui
struct FPToUI {
    cc: Conv,
}

impl<'a> Rule<'a> for FPToUI {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_fp_to_int(rw, op, self.cc, false, r.input, &r.out)
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable, cc: Conv) {
    let xlen = cc.xlen;
    t.add(AddI { xlen }).add(SubI { xlen }).add(MulI { xlen }).add(AndI { xlen }).add(OrI { xlen }).add(XOrI { xlen });
    t.add(ShLI { xlen }).add(ShRUI { xlen }).add(ShRSI { xlen }).add(DivSI { cc }).add(DivUI { cc }).add(RemSI { cc });
    t.add(RemUI { cc }).add(CmpI { xlen }).add(Select { xlen }).add(ExtSI { xlen }).add(ExtUI { xlen }).add(TruncI { xlen });
    t.add(IndexCast { xlen }).add(IndexCastUI { xlen }).add(Constant { xlen }).add(SIToFP { cc }).add(UIToFP { cc }).add(FPToSI { cc });
    t.add(FPToUI { cc });
}
