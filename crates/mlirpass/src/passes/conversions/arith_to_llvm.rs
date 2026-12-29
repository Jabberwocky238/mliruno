//! `ArithToLlvm`：arith 方言 → llvm 方言（对应 MLIR 的 `-convert-arith-to-llvm`）。
//!
//! 一个 arith op 一条规则，多数是一对一换成同义的 llvm op；`index` 按 [`LlvmTypes`] 换成整数。
//! 标量与一维向量直接转；多维向量（LLVM 没有）不转，留下来报错。
//! 不转：`ceildiv*` / `floordivsi` 等需先展开的 op、带舍入方式的浮点运算、`scaling_*`、`flush_denormals`。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Sym, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, llvm};
use mlircontext::StaticSingleAssignment;
use mlirformat::OverflowFlags;

use super::{Cast, Lowering, LlvmTypes, nd_lead, positions, rename_flags, unroll};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arith → llvm
pub struct ArithToLlvm {
    lowering: Lowering,
}

impl Default for ArithToLlvm {
    fn default() -> Self {
        Self::new(LlvmTypes::default())
    }
}

impl ArithToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        let mut rules = RuleTable::new();
        register(&mut rules, types);
        Self { lowering: Lowering::partial(rules, &["arith"]) }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl Pass for ArithToLlvm {
    fn name(&self) -> &str {
        "convert-arith-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

/// 登记 arith → llvm 的全部规则
pub(super) fn register(t: &mut RuleTable, ty: LlvmTypes) {
    t.add(Constant(ty));
    t.add(AddI(ty)).add(SubI(ty)).add(MulI(ty)).add(DivSI(ty)).add(DivUI(ty)).add(RemSI(ty)).add(RemUI(ty));
    t.add(AndI(ty)).add(OrI(ty)).add(XOrI(ty)).add(ShLI(ty)).add(ShRSI(ty)).add(ShRUI(ty));
    t.add(MaxSI(ty)).add(MaxUI(ty)).add(MinSI(ty)).add(MinUI(ty));
    t.add(AddF(ty)).add(SubF(ty)).add(MulF(ty)).add(DivF(ty)).add(RemF(ty)).add(NegF(ty));
    t.add(ConstrainedAddF(ty)).add(ConstrainedSubF(ty)).add(ConstrainedMulF(ty)).add(ConstrainedDivF(ty));
    t.add(MaximumF(ty)).add(MinimumF(ty)).add(MaxNumF(ty)).add(MinNumF(ty));
    t.add(ExtSI(ty)).add(ExtUI(ty)).add(TruncI(ty)).add(ExtF(ty)).add(TruncF(ty)).add(ConstrainedTruncF(ty)).add(ConvertF(ty));
    t.add(SIToFP(ty)).add(UIToFP(ty)).add(FPToSI(ty)).add(FPToUI(ty)).add(Bitcast(ty));
    t.add(IndexCast(ty)).add(IndexCastUI(ty));
    t.add(CmpI(ty)).add(CmpF(ty)).add(Select(ty));
    t.add(CeilDivSI(ty)).add(CeilDivUI(ty)).add(FloorDivSI(ty));
    t.add(AddUIExtended(ty)).add(SubUIExtended(ty)).add(MulSIExtended(ty)).add(MulUIExtended(ty));
}

// ---- 共用 ----

impl LlvmTypes {
    /// LLVM 能直接表示的类型：标量、0 维（转成 `vector<1xT>`）或一维向量；元素是没有转换规则的浮点（`tf32`，同 MLIR
    /// `convertFloatType` 给空）不算，op 原样留着
    fn direct(&self, ty: Ty) -> bool {
        match ty {
            TypeData::Shaped(_) => Shaped::vector(ty).is_ok_and(|v| v.rank().is_some_and(|n| n <= 1) && self.direct(v.elem())),
            TypeData::Float(k) => LlvmTypes::float_convertible(*k),
            _ => true,
        }
    }

}

/// 二元 op 的两个操作数转好类型；结果类型不能直接表示时为 `None`
fn binary(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, ty: Ty, op: OpId) -> Option<(ValueId, ValueId, Ty)> {
    if !t.direct(ty) {
        return None;
    }
    let l = Cast::operand(rw, t, lhs, op);
    let r = Cast::operand(rw, t, rhs, op);
    Some((l, r, t.convert(ty)))
}

/// 一元转换 op 的操作数转好类型，连同转换后的源类型、目标类型
fn unary(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, op: OpId) -> Option<(ValueId, Ty, Ty)> {
    let in_ty = rw.ty_of(input);
    if !t.direct(out) || !t.direct(in_ty) {
        return None;
    }
    let v = Cast::operand(rw, t, input, op);
    Some((v, t.convert(in_ty), t.convert(out)))
}

fn fastmath(a: &Option<Attr>) -> Option<Attr> {
    rename_flags(a, "llvm.fastmath")
}


// ---- 常量 ----

/// arith.constant → llvm.mlir.constant
struct Constant(LlvmTypes);

impl<'a> Rule<'a> for Constant {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // n 维向量常量也转：结果类型是嵌套数组，属性照搬（同 MLIR）
        let nd_ok = nd_lead(rw.ssa().cfg().interners().legacy_type(r.result)).is_some() && matches!(rw.ssa().cfg().interners().legacy_type(r.result), TypeData::Shaped(s) if self.0.direct(&s.elem));
        if !self.0.direct(rw.ssa().cfg().interners().legacy_type(r.result)) && !nd_ok {
            return false;
        }
        // 属性原样搬（`42 : index` 留着 index，同 MLIR 的 `oneToOneRewrite`），只转结果类型
        Cast::replace_with(rw, op, &llvm::ConstantOp { value: r.value.clone(), res: rw.ssa().cfg().interners().legacy_ty(&self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result))), ..Default::default() })
    }
}

// ---- 整数运算 ----

/// arith.addi → llvm.add
struct AddI(LlvmTypes);

impl<'a> Rule<'a> for AddI {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::AddOp { lhs, rhs, overflow_flags: r.overflow_flags, res: h_res, ..Default::default() })
    }
}

/// arith.subi → llvm.sub
struct SubI(LlvmTypes);

impl<'a> Rule<'a> for SubI {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SubOp { lhs, rhs, overflow_flags: r.overflow_flags, res: h_res, ..Default::default() })
    }
}

/// arith.muli → llvm.mul
struct MulI(LlvmTypes);

impl<'a> Rule<'a> for MulI {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::MulOp { lhs, rhs, overflow_flags: r.overflow_flags, res: h_res, ..Default::default() })
    }
}

/// arith.divsi → llvm.sdiv
struct DivSI(LlvmTypes);

impl<'a> Rule<'a> for DivSI {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SDivOp { lhs, rhs, is_exact: r.is_exact, res: h_res, ..Default::default() })
    }
}

/// arith.divui → llvm.udiv
struct DivUI(LlvmTypes);

impl<'a> Rule<'a> for DivUI {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::UDivOp { lhs, rhs, is_exact: r.is_exact, res: h_res, ..Default::default() })
    }
}

/// arith.remsi → llvm.srem
struct RemSI(LlvmTypes);

impl<'a> Rule<'a> for RemSI {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SRemOp { lhs, rhs, res: h_res, ..Default::default() })
    }
}

/// arith.remui → llvm.urem
struct RemUI(LlvmTypes);

impl<'a> Rule<'a> for RemUI {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::URemOp { lhs, rhs, res: h_res, ..Default::default() })
    }
}

/// arith.andi → llvm.and
struct AndI(LlvmTypes);

impl<'a> Rule<'a> for AndI {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::AndOp { lhs, rhs, res: h_res, ..Default::default() })
    }
}

/// arith.ori → llvm.or
struct OrI(LlvmTypes);

impl<'a> Rule<'a> for OrI {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::OrOp { lhs, rhs, is_disjoint: false, res: h_res, ..Default::default() })
    }
}

/// arith.xori → llvm.xor
struct XOrI(LlvmTypes);

impl<'a> Rule<'a> for XOrI {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::XOrOp { lhs, rhs, res: h_res, ..Default::default() })
    }
}

/// arith.shli → llvm.shl
struct ShLI(LlvmTypes);

impl<'a> Rule<'a> for ShLI {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ShlOp { lhs, rhs, overflow_flags: r.overflow_flags, res: h_res, ..Default::default() })
    }
}

/// arith.shrsi → llvm.ashr
struct ShRSI(LlvmTypes);

impl<'a> Rule<'a> for ShRSI {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::AShrOp { lhs, rhs, is_exact: r.is_exact, res: h_res, ..Default::default() })
    }
}

/// arith.shrui → llvm.lshr
struct ShRUI(LlvmTypes);

impl<'a> Rule<'a> for ShRUI {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::LShrOp { lhs, rhs, is_exact: r.is_exact, res: h_res, ..Default::default() })
    }
}

/// arith.maxsi → llvm.intr.smax
struct MaxSI(LlvmTypes);

impl<'a> Rule<'a> for MaxSI {
    type Root = arith::MaxSI;

    fn rewrite(&self, r: &arith::MaxSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SMaxOp { a, b, res: h_res, ..Default::default() })
    }
}

/// arith.maxui → llvm.intr.umax
struct MaxUI(LlvmTypes);

impl<'a> Rule<'a> for MaxUI {
    type Root = arith::MaxUI;

    fn rewrite(&self, r: &arith::MaxUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::UMaxOp { a, b, res: h_res, ..Default::default() })
    }
}

/// arith.minsi → llvm.intr.smin
struct MinSI(LlvmTypes);

impl<'a> Rule<'a> for MinSI {
    type Root = arith::MinSI;

    fn rewrite(&self, r: &arith::MinSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SMinOp { a, b, res: h_res, ..Default::default() })
    }
}

/// arith.minui → llvm.intr.umin
struct MinUI(LlvmTypes);

impl<'a> Rule<'a> for MinUI {
    type Root = arith::MinUI;

    fn rewrite(&self, r: &arith::MinUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::UMinOp { a, b, res: h_res, ..Default::default() })
    }
}

// ---- 浮点运算（带舍入方式的不转：LLVM 普通浮点指令只有缺省舍入） ----

/// arith.addf → llvm.fadd
struct AddF(LlvmTypes);

impl<'a> Rule<'a> for AddF {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        if r.roundingmode.is_some() {
            return false;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FAddOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.subf → llvm.fsub
struct SubF(LlvmTypes);

impl<'a> Rule<'a> for SubF {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        if r.roundingmode.is_some() {
            return false;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FSubOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.mulf → llvm.fmul
struct MulF(LlvmTypes);

impl<'a> Rule<'a> for MulF {
    type Root = arith::MulF;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        if r.roundingmode.is_some() {
            return false;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FMulOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.divf → llvm.fdiv
struct DivF(LlvmTypes);

impl<'a> Rule<'a> for DivF {
    type Root = arith::DivF;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        if r.roundingmode.is_some() {
            return false;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FDivOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.remf → llvm.frem
struct RemF(LlvmTypes);

impl<'a> Rule<'a> for RemF {
    type Root = arith::RemF;

    fn rewrite(&self, r: &arith::RemF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FRemOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.negf → llvm.fneg
struct NegF(LlvmTypes);

impl<'a> Rule<'a> for NegF {
    type Root = arith::NegF;

    fn rewrite(&self, r: &arith::NegF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((operand, _, res)) = unary(rw, &self.0, r.operand, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FNegOp { operand, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.maximumf → llvm.intr.maximum
struct MaximumF(LlvmTypes);

impl<'a> Rule<'a> for MaximumF {
    type Root = arith::MaximumF;

    fn rewrite(&self, r: &arith::MaximumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::MaximumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.minimumf → llvm.intr.minimum
struct MinimumF(LlvmTypes);

impl<'a> Rule<'a> for MinimumF {
    type Root = arith::MinimumF;

    fn rewrite(&self, r: &arith::MinimumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::MinimumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.maxnumf → llvm.intr.maxnum
struct MaxNumF(LlvmTypes);

impl<'a> Rule<'a> for MaxNumF {
    type Root = arith::MaxNumF;

    fn rewrite(&self, r: &arith::MaxNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::MaxNumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.minnumf → llvm.intr.minnum
struct MinNumF(LlvmTypes);

impl<'a> Rule<'a> for MinNumF {
    type Root = arith::MinNumF;

    fn rewrite(&self, r: &arith::MinNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::MinNumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

// ---- 类型转换 ----

/// arith.extsi → llvm.sext
struct ExtSI(LlvmTypes);

impl<'a> Rule<'a> for ExtSI {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, res: h_res, ..Default::default() })
    }
}

/// arith.extui → llvm.zext
struct ExtUI(LlvmTypes);

impl<'a> Rule<'a> for ExtUI {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, non_neg: r.non_neg, res: h_res, ..Default::default() })
    }
}

/// arith.trunci → llvm.trunc
struct TruncI(LlvmTypes);

impl<'a> Rule<'a> for TruncI {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::TruncOp { arg, overflow_flags: r.overflow_flags, res: h_res, ..Default::default() })
    }
}

/// arith.extf → llvm.fpext
struct ExtF(LlvmTypes);

impl<'a> Rule<'a> for ExtF {
    type Root = arith::ExtF;

    fn rewrite(&self, r: &arith::ExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FPExtOp { arg, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.truncf → llvm.fptrunc（只转缺省舍入）
struct TruncF(LlvmTypes);

impl<'a> Rule<'a> for TruncF {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        if r.roundingmode.is_some() {
            return false;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FPTruncOp { arg, fastmath_flags: fastmath(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// arith.sitofp → llvm.sitofp
struct SIToFP(LlvmTypes);

impl<'a> Rule<'a> for SIToFP {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SIToFPOp { arg, res: h_res, ..Default::default() })
    }
}

/// arith.uitofp → llvm.uitofp
struct UIToFP(LlvmTypes);

impl<'a> Rule<'a> for UIToFP {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::UIToFPOp { arg, non_neg: r.non_neg, res: h_res, ..Default::default() })
    }
}

/// arith.fptosi → llvm.fptosi
struct FPToSI(LlvmTypes);

impl<'a> Rule<'a> for FPToSI {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FPToSIOp { arg, res: h_res, ..Default::default() })
    }
}

/// arith.fptoui → llvm.fptoui
struct FPToUI(LlvmTypes);

impl<'a> Rule<'a> for FPToUI {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FPToUIOp { arg, res: h_res, ..Default::default() })
    }
}

/// arith.bitcast → llvm.bitcast（转换后两边类型相同时直接用操作数）
struct Bitcast(LlvmTypes);

impl<'a> Rule<'a> for Bitcast {
    type Root = arith::Bitcast;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        if same_descriptor(rw, &self.0, r.input, &out, op) {
            return true;
        }
        let out_ty = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &out_ty, op) else { return false };
        if arg_ty == res {
            Cast::replace(rw, op, &[arg]);
            return true;
        }
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::BitcastOp { arg, res: h_res, ..Default::default() })
    }
}

/// `index_cast` / `index_castui`：转换后按位宽比较，宽了扩展、窄了截断、一样直接用
/// memref 之间的转换（`index_cast` / `bitcast`）：两边转成同一个描述符就是原值（同 MLIR：转换后类型相同则直接替换）
fn same_descriptor(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, op: OpId) -> bool {
    let in_ty = rw.ssa().value(input).ty();
    let is_memref = |ty: Ty| Shaped::memref(ty).is_ok();
    if !is_memref(in_ty) || !is_memref(out) || t.convert(in_ty) != t.convert(out) {
        return false;
    }
    let v = Cast::operand(rw, t, input, op);
    Cast::replace(rw, op, &[v]);
    true
}

fn index_cast(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, signed: bool, non_neg: bool, op: OpId) -> bool {
    if same_descriptor(rw, t, input, out, op) {
        return true;
    }
    let Some((arg, arg_ty, res)) = unary(rw, t, input, out, op) else { return false };
    let (Some(from), Some(to)) = (arg_ty.bit_width(), res.bit_width()) else { return false };
    if from == to {
        Cast::replace(rw, op, &[arg]);
        return true;
    }
    if from > to {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        return Cast::replace_with(rw, op, &llvm::TruncOp { arg, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() });
    }
    if signed {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, res: h_res, ..Default::default() })
    } else {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, non_neg, res: h_res, ..Default::default() })
    }
}

/// arith.index_cast → llvm.sext / llvm.trunc / 不变
struct IndexCast(LlvmTypes);

impl<'a> Rule<'a> for IndexCast {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        index_cast(rw, &self.0, r.input, &out, true, false, op)
    }
}

/// arith.index_castui → llvm.zext / llvm.trunc / 不变
struct IndexCastUI(LlvmTypes);

impl<'a> Rule<'a> for IndexCastUI {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        index_cast(rw, &self.0, r.input, &out, false, r.non_neg, op)
    }
}

// ---- 比较与选择 ----

/// arith.cmpi → llvm.icmp
struct CmpI(LlvmTypes);

impl<'a> Rule<'a> for CmpI {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use arith::CmpIPredicate as A;
        use llvm::ICmpPredicate as L;
        let ty = rw.ty_of(r.lhs);
        let Some((lhs, rhs, _)) = binary(rw, &self.0, r.lhs, r.rhs, ty, op) else { return false };
        let predicate = match r.predicate {
            A::eq => L::Eq,
            A::ne => L::Ne,
            A::slt => L::Slt,
            A::sle => L::Sle,
            A::sgt => L::Sgt,
            A::sge => L::Sge,
            A::ult => L::Ult,
            A::ule => L::Ule,
            A::ugt => L::Ugt,
            A::uge => L::Uge,
        };
        Cast::replace_with(rw, op, &llvm::ICmpOp { lhs, rhs, predicate, res: rw.ssa().cfg().interners().legacy_ty(&self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result))), ..Default::default() })
    }
}

/// arith.cmpf → llvm.fcmp
struct CmpF(LlvmTypes);

impl<'a> Rule<'a> for CmpF {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        use arith::CmpFPredicate as A;
        use llvm::FCmpPredicate as L;
        let ty = rw.ty_of(r.lhs);
        let Some((lhs, rhs, _)) = binary(rw, &self.0, r.lhs, r.rhs, ty, op) else { return false };
        let predicate = match r.predicate {
            A::AlwaysFalse => L::False,
            A::oeq => L::Oeq,
            A::ogt => L::Ogt,
            A::oge => L::Oge,
            A::olt => L::Olt,
            A::ole => L::Ole,
            A::one => L::One,
            A::ord => L::Ord,
            A::ueq => L::Ueq,
            A::ugt => L::Ugt,
            A::uge => L::Uge,
            A::ult => L::Ult,
            A::ule => L::Ule,
            A::une => L::Une,
            A::uno => L::Uno,
            A::AlwaysTrue => L::True,
        };
        Cast::replace_with(rw, op, &llvm::FCmpOp { lhs, rhs, predicate, fastmath_flags: fastmath(&r.fastmath), res: rw.ssa().cfg().interners().legacy_ty(&self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result))), ..Default::default() })
    }
}

/// arith.select → llvm.select
struct Select(LlvmTypes);

impl<'a> Rule<'a> for Select {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let cond_ty = rw.ssa().value(r.condition).ty();
        if !self.0.direct(cond_ty) {
            return false;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((true_value, false_value, res)) = binary(rw, &self.0, r.true_value, r.false_value, &result, op) else { return false };
        let condition = Cast::operand(rw, &self.0, r.condition, op);
        let res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(
            rw,
            op,
            &llvm::SelectOp { condition, true_value, false_value, fastmath_flags: None, res, ..Default::default() },
        )
    }
}

// ---- 扩展精度 ----

/// arith.addui_extended → llvm.intr.uadd.with.overflow + 两个 llvm.extractvalue（只转标量）
struct AddUIExtended(LlvmTypes);

impl<'a> Rule<'a> for AddUIExtended {
    type Root = arith::AddUIExtended;

    fn rewrite(&self, r: &arith::AddUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let sum_ty = rw.ssa().cfg().interners().legacy_type(r.sum).clone();
        let Some((a, b, sum)) = binary(rw, &self.0, r.lhs, r.rhs, &sum_ty, op) else { return false };
        let overflow = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.overflow));
        let pair = llvm_struct(&[sum.clone(), overflow.clone()]);
        let h_pair = rw.ssa().cfg().interners().legacy_ty(&pair);
        let s = Cast::make(
            rw,
            op,
            &llvm::UAddWithOverflowOp { operand0: a, operand1: b, res: h_pair, ..Default::default() },
        );
        let h_res = rw.ssa().cfg().interners().legacy_ty(&sum);
        let lo = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(&[0]), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&overflow);
        let of = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(&[1]), res: h_res, ..Default::default() });
        Cast::replace(rw, op, &[lo, of]);
        true
    }
}

// ---- ceildivsi / ceildivui / floordivsi（同 MLIR arith-to-llvm 先跑的 `populateCeilFloorDivExpandOpsPatterns`，
// 展开成的 arith 运算直接写成对应的 llvm op）----

/// 展开时用的小工具：在 `op` 之前建 llvm op，类型都是 `ty`
struct Expand<'r, 'x, 'y> {
    rw: &'r mut Rewriter<'x, 'y>,
    op: OpId,
    ty: Ty,
    bool_ty: Ty,
}

impl Expand<'_, '_, '_> {
    fn new<'r, 'x, 'y>(rw: &'r mut Rewriter<'x, 'y>, op: OpId, ty: Ty) -> Expand<'r, 'x, 'y> {
        let bool_ty = ty.with_element(Ty::I1);
        Expand { rw, op, ty, bool_ty }
    }

    fn constant(&mut self, v: i64) -> ValueId {
        let value = match &self.ty {
            TypeData::Shaped(_) => AttrData::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<{v}>")), ty: Some(self.ty.clone()) },
            _ => Attribute::of_int(v as i128, self.ty.clone()),
        };
        Cast::make(self.rw, self.op, &llvm::ConstantOp { value, res: self.rw.ssa().cfg().interners().legacy_ty(&self.ty), ..Default::default() })
    }

    fn icmp(&mut self, predicate: llvm::ICmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.bool_ty);
        Cast::make(self.rw, self.op, &llvm::ICmpOp { lhs, rhs, predicate, res: h_res, ..Default::default() })
    }

    fn and(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.bool_ty);
        Cast::make(self.rw, self.op, &llvm::AndOp { lhs, rhs, res: h_res, ..Default::default() })
    }

    fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::AddOp { lhs, rhs, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() })
    }

    fn sub(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::SubOp { lhs, rhs, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() })
    }

    fn mul(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::MulOp { lhs, rhs, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() })
    }

    fn sdiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::SDivOp { lhs, rhs, is_exact: false, res: h_res, ..Default::default() })
    }

    fn udiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::UDivOp { lhs, rhs, is_exact: false, res: h_res, ..Default::default() })
    }

    /// `cond ? t : f` 替换掉 `op`
    fn select_replace(self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> bool {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::replace_with(self.rw, self.op, &llvm::SelectOp { condition, true_value, false_value, fastmath_flags: None, res: h_res, ..Default::default() })
    }
}

/// arith.ceildivsi：`q = a / b`；`a != q * b` 且 a、b 同号时 `q + 1`
struct CeilDivSI(LlvmTypes);

impl<'a> Rule<'a> for CeilDivSI {
    type Root = arith::CeilDivSI;

    fn rewrite(&self, r: &arith::CeilDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use llvm::ICmpPredicate as P;
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, ty)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let mut e = Expand::new(rw, op, ty);
        let zero = e.constant(0);
        let one = e.constant(1);
        let q = e.sdiv(a, b);
        let prod = e.mul(q, b);
        let inexact = e.icmp(P::Ne, a, prod);
        let a_neg = e.icmp(P::Slt, a, zero);
        let b_neg = e.icmp(P::Slt, b, zero);
        let same = e.icmp(P::Eq, a_neg, b_neg);
        let cond = e.and(inexact, same);
        let q1 = e.add(q, one);
        e.select_replace(cond, q1, q)
    }
}

/// arith.ceildivui：`a == 0 ? 0 : (a - 1) / b + 1`
struct CeilDivUI(LlvmTypes);

impl<'a> Rule<'a> for CeilDivUI {
    type Root = arith::CeilDivUI;

    fn rewrite(&self, r: &arith::CeilDivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use llvm::ICmpPredicate as P;
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, ty)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let mut e = Expand::new(rw, op, ty);
        let zero = e.constant(0);
        let is_zero = e.icmp(P::Eq, a, zero);
        let one = e.constant(1);
        let am1 = e.sub(a, one);
        let q = e.udiv(am1, b);
        let q1 = e.add(q, one);
        e.select_replace(is_zero, zero, q1)
    }
}

/// arith.floordivsi：`q = a / b`；`a != q * b` 且 a、b 异号时 `q - 1`
struct FloorDivSI(LlvmTypes);

impl<'a> Rule<'a> for FloorDivSI {
    type Root = arith::FloorDivSI;

    fn rewrite(&self, r: &arith::FloorDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use llvm::ICmpPredicate as P;
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((a, b, ty)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let mut e = Expand::new(rw, op, ty);
        let q = e.sdiv(a, b);
        let prod = e.mul(q, b);
        let inexact = e.icmp(P::Ne, a, prod);
        let zero = e.constant(0);
        let a_neg = e.icmp(P::Slt, a, zero);
        let b_neg = e.icmp(P::Slt, b, zero);
        let opposite = e.icmp(P::Ne, a_neg, b_neg);
        let cond = e.and(inexact, opposite);
        let minus_one = e.constant(-1);
        let qm1 = e.add(q, minus_one);
        e.select_replace(cond, qm1, q)
    }
}

/// `mulsi_extended` / `mului_extended`：扩到两倍位宽相乘，低半截断、高半右移后截断（标量或一维向量）
fn mul_extended(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, low: Ty, signed: bool, op: OpId) -> bool {
    let Some((a, b, ty)) = binary(rw, t, lhs, rhs, low, op) else { return false };
    let (wide, shift_attr) = match &ty {
        TypeData::Shaped(s) => {
            let Some(w) = s.elem.bit_width() else { return false };
            let wide = ty.with_element(Type::int(w * 2));
            let splat = AttrData::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<{w}>")), ty: Some(wide.clone()) };
            (wide, splat)
        }
        _ => {
            let Some(w) = ty.bit_width() else { return false };
            let wide = Type::int(w * 2);
            (wide.clone(), Attribute::of_int(w as i128, wide))
        }
    };
    let ext = |rw: &mut Rewriter<'_, '_>, v: ValueId| {
        if signed {
            let h_res = rw.ssa().cfg().interners().legacy_ty(&wide);
            Cast::make(rw, op, &llvm::SExtOp { arg: v, res: h_res, ..Default::default() })
        } else {
            let h_res = rw.ssa().cfg().interners().legacy_ty(&wide);
            Cast::make(rw, op, &llvm::ZExtOp { arg: v, non_neg: false, res: h_res, ..Default::default() })
        }
    };
    let (wa, wb) = (ext(rw, a), ext(rw, b));
    let h_res = rw.ssa().cfg().interners().legacy_ty(&wide);
    let prod = Cast::make(rw, op, &llvm::MulOp { lhs: wa, rhs: wb, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() });
    let h_res = rw.ssa().cfg().interners().legacy_ty(&ty);
    let lo = Cast::make(rw, op, &llvm::TruncOp { arg: prod, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() });
    let shift = Cast::make(rw, op, &llvm::ConstantOp { value: shift_attr, res: rw.ssa().cfg().interners().legacy_ty(&wide), ..Default::default() });
    let h_res = rw.ssa().cfg().interners().legacy_ty(&wide);
    let hi_wide = Cast::make(rw, op, &llvm::LShrOp { lhs: prod, rhs: shift, is_exact: false, res: h_res, ..Default::default() });
    let h_res = rw.ssa().cfg().interners().legacy_ty(&ty);
    let hi = Cast::make(rw, op, &llvm::TruncOp { arg: hi_wide, overflow_flags: OverflowFlags::NONE, res: h_res, ..Default::default() });
    Cast::replace(rw, op, &[lo, hi]);
    true
}

/// arith.mulsi_extended
struct MulSIExtended(LlvmTypes);

impl<'a> Rule<'a> for MulSIExtended {
    type Root = arith::MulSIExtended;

    fn rewrite(&self, r: &arith::MulSIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let low = rw.ssa().cfg().interners().legacy_type(r.low).clone();
        mul_extended(rw, &self.0, r.lhs, r.rhs, &low, true, op)
    }
}

/// arith.mului_extended
struct MulUIExtended(LlvmTypes);

impl<'a> Rule<'a> for MulUIExtended {
    type Root = arith::MulUIExtended;

    fn rewrite(&self, r: &arith::MulUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let low = rw.ssa().cfg().interners().legacy_type(r.low).clone();
        mul_extended(rw, &self.0, r.lhs, r.rhs, &low, false, op)
    }
}

/// `!llvm.struct<(a, b, ..)>`
pub(super) fn llvm_struct(fields: &[Ty]) -> Ty {
    let body: Vec<alloc::string::String> = fields.iter().map(alloc::string::ToString::to_string).collect();
    TypeData::Extended(alloc::boxed::Box::new(Extended {
        name: Str::from("llvm.struct"),
        body: Some(Str::from(alloc::format!("<({})>", body.join(", ")))),
        params: Vec::new(),
    }))
}

// ---- 带舍入模式的浮点运算（同 MLIR 的 Constrained*OpLowering）----

/// `arith` 舍入模式 → `llvm` 舍入模式（同 MLIR `convertArithRoundingModeToLLVM`）
pub(super) fn llvm_rounding(m: arith::RoundingMode) -> llvm::RoundingMode {
    match m {
        arith::RoundingMode::downward => llvm::RoundingMode::Downward,
        arith::RoundingMode::to_nearest_away => llvm::RoundingMode::Tonearestaway,
        arith::RoundingMode::to_nearest_even => llvm::RoundingMode::Tonearest,
        arith::RoundingMode::toward_zero => llvm::RoundingMode::Towardzero,
        arith::RoundingMode::upward => llvm::RoundingMode::Upward,
    }
}

/// arith.addf（带舍入模式）→ llvm.intr.experimental.constrained.fadd（不带 fastmath，异常行为 `ignore`）
struct ConstrainedAddF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedAddF {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        let Some(m) = r.roundingmode else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ConstrainedFAddIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res: h_res, ..Default::default() })
    }
}

/// arith.subf（带舍入模式）→ llvm.intr.experimental.constrained.fsub
struct ConstrainedSubF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedSubF {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        let Some(m) = r.roundingmode else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ConstrainedFSubIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res: h_res, ..Default::default() })
    }
}

/// arith.mulf（带舍入模式）→ llvm.intr.experimental.constrained.fmul
struct ConstrainedMulF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedMulF {
    type Root = arith::MulF;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        let Some(m) = r.roundingmode else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ConstrainedFMulIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res: h_res, ..Default::default() })
    }
}

/// arith.divf（带舍入模式）→ llvm.intr.experimental.constrained.fdiv
struct ConstrainedDivF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedDivF {
    type Root = arith::DivF;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        let Some(m) = r.roundingmode else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ConstrainedFDivIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res: h_res, ..Default::default() })
    }
}

/// arith.truncf（带舍入模式）→ llvm.intr.experimental.constrained.fptrunc
struct ConstrainedTruncF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedTruncF {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        let Some(m) = r.roundingmode else { return false };
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg_0, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ConstrainedFPTruncIntr { arg_0, roundingmode, fp_exception_behavior, res: h_res, ..Default::default() })
    }
}

/// arith.convertf（只有 bf16 ↔ f16）→ 先 `llvm.fpext` 到 f32 再 `llvm.fptrunc`（同 MLIR `ConvertFOpLowering`）
struct ConvertF(LlvmTypes);

impl<'a> Rule<'a> for ConvertF {
    type Root = arith::ConvertF;

    fn rewrite(&self, r: &arith::ConvertF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &out, op) else { return false };
        let f32_ty = match &res {
            TypeData::Shaped(_) => IntoStatic::into_static(res.with_element(TypeData::Float(mlircontext::FloatKind::F32))),
            _ => TypeData::Float(mlircontext::FloatKind::F32),
        };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&f32_ty);
        let ext = Cast::make(rw, op, &llvm::FPExtOp { arg, res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FPTruncOp { arg: ext, res: h_res, ..Default::default() })
    }
}

/// arith.subui_extended → llvm.intr.usub.with.overflow + 两个 extractvalue（标量与一维向量）
struct SubUIExtended(LlvmTypes);

impl<'a> Rule<'a> for SubUIExtended {
    type Root = arith::SubUIExtended;

    fn rewrite(&self, r: &arith::SubUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let diff_ty = rw.ssa().cfg().interners().legacy_type(r.diff).clone();
        let Some((operand0, operand1, diff)) = binary(rw, &self.0, r.lhs, r.rhs, &diff_ty, op) else { return false };
        let borrow = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.borrow));
        let pair = llvm_struct(&[diff.clone(), borrow.clone()]);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&pair);
        let s = Cast::make(rw, op, &llvm::USubWithOverflowOp { operand0, operand1, res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&diff);
        let d = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(&[0]), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&borrow);
        let b = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(&[1]), res: h_res, ..Default::default() });
        Cast::replace(rw, op, &[d, b]);
        true
    }
}
