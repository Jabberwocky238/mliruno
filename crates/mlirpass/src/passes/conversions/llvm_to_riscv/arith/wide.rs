//! 两倍 XLEN 宽的整数（RV32 的 `i64`）的 arith 规则：都用 `llvm_to_riscv` 的同名部件（`wide.rs`），值放在一对
//! 寄存器里。对应的整数规则（`int.rs`、`float.rs`）遇到这些类型不匹配，同一个根接着试这里的。不是 pass。

use crate::passes::RvXlen;
use mlircontext::OpId;
use mlirformat::dialects::arith;
use mlirformat::dialects::riscv::RiscvPsabi;

use crate::passes::conversions::llvm_to_riscv::{
    Bit, Shift, wide_add, wide_bitwise, wide_constant, wide_divide, wide_extend, wide_fp_to_int, wide_icmp, wide_int_to_fp, wide_mul, wide_select, wide_shift, wide_sub,
    wide_truncate,
};
use super::int::cmpi_predicate;
use crate::{Rewriter, Rule, RuleTable};

/// arith.addi
struct AddI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for AddI<X> {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_add::<X>(rw, op, r.lhs, r.rhs)
    }
}

/// arith.subi
struct SubI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SubI<X> {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_sub::<X>(rw, op, r.lhs, r.rhs)
    }
}

/// arith.muli
struct MulI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for MulI<X> {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_mul::<X>(rw, op, r.lhs, r.rhs)
    }
}

/// arith.andi
struct AndI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for AndI<X> {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_bitwise::<X>(rw, op, Bit::And, r.lhs, r.rhs)
    }
}

/// arith.ori
struct OrI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for OrI<X> {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_bitwise::<X>(rw, op, Bit::Or, r.lhs, r.rhs)
    }
}

/// arith.xori
struct XOrI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for XOrI<X> {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_bitwise::<X>(rw, op, Bit::Xor, r.lhs, r.rhs)
    }
}

/// arith.shli
struct ShLI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ShLI<X> {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_shift::<X>(rw, op, Shift::Shl, r.lhs, r.rhs)
    }
}

/// arith.shrui
struct ShRUI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ShRUI<X> {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_shift::<X>(rw, op, Shift::LShr, r.lhs, r.rhs)
    }
}

/// arith.shrsi
struct ShRSI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ShRSI<X> {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_shift::<X>(rw, op, Shift::AShr, r.lhs, r.rhs)
    }
}

/// arith.divsi
struct DivSI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for DivSI<X> {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "div", r.lhs, r.rhs)
    }
}

/// arith.divui
struct DivUI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for DivUI<X> {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "udiv", r.lhs, r.rhs)
    }
}

/// arith.remsi
struct RemSI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for RemSI<X> {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "mod", r.lhs, r.rhs)
    }
}

/// arith.remui
struct RemUI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for RemUI<X> {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_divide(rw, op, self.cc, "umod", r.lhs, r.rhs)
    }
}

/// arith.cmpi
struct CmpI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CmpI<X> {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_icmp::<X>(rw, op, cmpi_predicate(r.predicate), r.lhs, r.rhs)
    }
}

/// arith.select
struct Select<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Select<X> {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h12 = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        wide_select::<X>(rw, op, r.condition, r.true_value, r.false_value, &h12)
    }
}

/// arith.extsi
struct ExtSI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ExtSI<X> {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h11 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_extend::<X>(rw, op, true, r.input, &h11)
    }
}

/// arith.extui
struct ExtUI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ExtUI<X> {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h10 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_extend::<X>(rw, op, false, r.input, &h10)
    }
}

/// arith.trunci
struct TruncI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for TruncI<X> {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h9 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_truncate::<X>(rw, op, r.input, &h9)
    }
}

/// arith.index_cast
struct IndexCast<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for IndexCast<X> {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h7 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let h8 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_extend::<X>(rw, op, true, r.input, &h7) || wide_truncate::<X>(rw, op, r.input, &h8)
    }
}

/// arith.index_castui
struct IndexCastUI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for IndexCastUI<X> {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h5 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let h6 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_extend::<X>(rw, op, false, r.input, &h5) || wide_truncate::<X>(rw, op, r.input, &h6)
    }
}

/// arith.constant
struct Constant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Constant<X> {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        wide_constant::<X>(rw, op, &h1)
    }
}

/// arith.sitofp
struct SIToFP<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for SIToFP<X> {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h4 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_int_to_fp(rw, op, self.cc, true, r.input, &h4)
    }
}

/// arith.uitofp
struct UIToFP<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for UIToFP<X> {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h3 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_int_to_fp(rw, op, self.cc, false, r.input, &h3)
    }
}

/// arith.fptosi
struct FPToSI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToSI<X> {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_fp_to_int(rw, op, self.cc, true, r.input, &h2)
    }
}

/// arith.fptoui
struct FPToUI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToUI<X> {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        wide_fp_to_int(rw, op, self.cc, false, r.input, &h1)
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: RiscvPsabi<X>) {
    t.add(AddI::<X> { _x: core::marker::PhantomData }).add(SubI::<X> { _x: core::marker::PhantomData }).add(MulI::<X> { _x: core::marker::PhantomData }).add(AndI::<X> { _x: core::marker::PhantomData }).add(OrI::<X> { _x: core::marker::PhantomData }).add(XOrI::<X> { _x: core::marker::PhantomData });
    t.add(ShLI::<X> { _x: core::marker::PhantomData }).add(ShRUI::<X> { _x: core::marker::PhantomData }).add(ShRSI::<X> { _x: core::marker::PhantomData }).add(DivSI { cc }).add(DivUI { cc }).add(RemSI { cc });
    t.add(RemUI { cc }).add(CmpI::<X> { _x: core::marker::PhantomData }).add(Select::<X> { _x: core::marker::PhantomData }).add(ExtSI::<X> { _x: core::marker::PhantomData }).add(ExtUI::<X> { _x: core::marker::PhantomData }).add(TruncI::<X> { _x: core::marker::PhantomData });
    t.add(IndexCast::<X> { _x: core::marker::PhantomData }).add(IndexCastUI::<X> { _x: core::marker::PhantomData }).add(Constant::<X> { _x: core::marker::PhantomData }).add(SIToFP { cc }).add(UIToFP { cc }).add(FPToSI { cc });
    t.add(FPToUI { cc });
}
