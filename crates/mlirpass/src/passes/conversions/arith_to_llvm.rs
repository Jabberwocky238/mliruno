//! `ArithToLlvm`：arith 方言 → llvm 方言（对应 MLIR 的 `-convert-arith-to-llvm`）。
//!
//! 一个 arith op 一条规则，多数是一对一换成同义的 llvm op；`index` 按 [`LlvmTypes`] 换成整数。
//! 标量与一维向量直接转；多维向量（LLVM 没有）不转，留下来报错。
//! 不转：`ceildiv*` / `floordivsi` 等需先展开的 op、带舍入方式的浮点运算、`scaling_*`、`flush_denormals`。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{arith, llvm};
use mlirformat::{Exec, SsaCfg};

use super::{Cast, Lowering, LlvmTypes, rename_flags};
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
        Self { lowering: Lowering::new(rules, &["arith"]) }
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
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
    t.add(AddUIExtended(ty)).add(SubUIExtended(ty)).add(MulSIExtended(ty)).add(MulUIExtended(ty));
}

// ---- 共用 ----

impl LlvmTypes {
    /// LLVM 能直接表示的类型：标量或一维向量
    fn direct(&self, ty: &Type<'_>) -> bool {
        match ty {
            Type::Shaped(s) => s.kind == ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| d.len() == 1),
            _ => true,
        }
    }
}

/// 二元 op 的两个操作数转好类型；结果类型不能直接表示时为 `None`
fn binary(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, ty: &Type<'_>, op: OpId) -> Option<(ValueId, ValueId, Type<'static>)> {
    if !t.direct(ty) {
        return None;
    }
    let l = Cast::operand(rw, t, lhs, op);
    let r = Cast::operand(rw, t, rhs, op);
    Some((l, r, t.convert(ty)))
}

/// 一元转换 op 的操作数转好类型，连同转换后的源类型、目标类型
fn unary(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: &Type<'_>, op: OpId) -> Option<(ValueId, Type<'static>, Type<'static>)> {
    let in_ty = rw.ssa().value_type(input).clone();
    if !t.direct(out) || !t.direct(&in_ty) {
        return None;
    }
    let v = Cast::operand(rw, t, input, op);
    Some((v, t.convert(&in_ty), t.convert(out)))
}

fn overflow(a: &Option<Attribute<'_>>) -> Option<Attribute<'static>> {
    rename_flags(a, "llvm.overflow")
}

fn fastmath(a: &Option<Attribute<'_>>) -> Option<Attribute<'static>> {
    rename_flags(a, "llvm.fastmath")
}

/// 位置属性 `array<i64: i>`
fn position(i: i64) -> Attribute<'static> {
    Attribute::DenseArray { ty: Type::int(64), values: alloc::vec![Str::from(alloc::format!("{i}"))].into_boxed_slice() }
}

// ---- 常量 ----

/// arith.constant → llvm.mlir.constant
struct Constant(LlvmTypes);

impl<'a> Rule<'a> for Constant {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !self.0.direct(&r.result) {
            return false;
        }
        Cast::replace_with(rw, op, &llvm::ConstantOp { value: self.0.convert_attr(&r.value), res: self.0.convert(&r.result), ..Default::default() })
    }
}

// ---- 整数运算 ----

/// arith.addi → llvm.add
struct AddI(LlvmTypes);

impl<'a> Rule<'a> for AddI {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::AddOp { lhs, rhs, overflow_flags: overflow(&r.overflow_flags), res, ..Default::default() })
    }
}

/// arith.subi → llvm.sub
struct SubI(LlvmTypes);

impl<'a> Rule<'a> for SubI {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SubOp { lhs, rhs, overflow_flags: overflow(&r.overflow_flags), res, ..Default::default() })
    }
}

/// arith.muli → llvm.mul
struct MulI(LlvmTypes);

impl<'a> Rule<'a> for MulI {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::MulOp { lhs, rhs, overflow_flags: overflow(&r.overflow_flags), res, ..Default::default() })
    }
}

/// arith.divsi → llvm.sdiv
struct DivSI(LlvmTypes);

impl<'a> Rule<'a> for DivSI {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SDivOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }
}

/// arith.divui → llvm.udiv
struct DivUI(LlvmTypes);

impl<'a> Rule<'a> for DivUI {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::UDivOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }
}

/// arith.remsi → llvm.srem
struct RemSI(LlvmTypes);

impl<'a> Rule<'a> for RemSI {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SRemOp { lhs, rhs, res, ..Default::default() })
    }
}

/// arith.remui → llvm.urem
struct RemUI(LlvmTypes);

impl<'a> Rule<'a> for RemUI {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::URemOp { lhs, rhs, res, ..Default::default() })
    }
}

/// arith.andi → llvm.and
struct AndI(LlvmTypes);

impl<'a> Rule<'a> for AndI {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::AndOp { lhs, rhs, res, ..Default::default() })
    }
}

/// arith.ori → llvm.or
struct OrI(LlvmTypes);

impl<'a> Rule<'a> for OrI {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::OrOp { lhs, rhs, is_disjoint: false, res, ..Default::default() })
    }
}

/// arith.xori → llvm.xor
struct XOrI(LlvmTypes);

impl<'a> Rule<'a> for XOrI {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::XOrOp { lhs, rhs, res, ..Default::default() })
    }
}

/// arith.shli → llvm.shl
struct ShLI(LlvmTypes);

impl<'a> Rule<'a> for ShLI {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::ShlOp { lhs, rhs, overflow_flags: overflow(&r.overflow_flags), res, ..Default::default() })
    }
}

/// arith.shrsi → llvm.ashr
struct ShRSI(LlvmTypes);

impl<'a> Rule<'a> for ShRSI {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::AShrOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }
}

/// arith.shrui → llvm.lshr
struct ShRUI(LlvmTypes);

impl<'a> Rule<'a> for ShRUI {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::LShrOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }
}

/// arith.maxsi → llvm.intr.smax
struct MaxSI(LlvmTypes);

impl<'a> Rule<'a> for MaxSI {
    type Root = arith::MaxSI;

    fn rewrite(&self, r: &arith::MaxSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SMaxOp { a, b, res, ..Default::default() })
    }
}

/// arith.maxui → llvm.intr.umax
struct MaxUI(LlvmTypes);

impl<'a> Rule<'a> for MaxUI {
    type Root = arith::MaxUI;

    fn rewrite(&self, r: &arith::MaxUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::UMaxOp { a, b, res, ..Default::default() })
    }
}

/// arith.minsi → llvm.intr.smin
struct MinSI(LlvmTypes);

impl<'a> Rule<'a> for MinSI {
    type Root = arith::MinSI;

    fn rewrite(&self, r: &arith::MinSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SMinOp { a, b, res, ..Default::default() })
    }
}

/// arith.minui → llvm.intr.umin
struct MinUI(LlvmTypes);

impl<'a> Rule<'a> for MinUI {
    type Root = arith::MinUI;

    fn rewrite(&self, r: &arith::MinUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::UMinOp { a, b, res, ..Default::default() })
    }
}

// ---- 浮点运算（带舍入方式的不转：LLVM 普通浮点指令只有缺省舍入） ----

/// arith.addf → llvm.fadd
struct AddF(LlvmTypes);

impl<'a> Rule<'a> for AddF {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FAddOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.subf → llvm.fsub
struct SubF(LlvmTypes);

impl<'a> Rule<'a> for SubF {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FSubOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.mulf → llvm.fmul
struct MulF(LlvmTypes);

impl<'a> Rule<'a> for MulF {
    type Root = arith::MulF;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FMulOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.divf → llvm.fdiv
struct DivF(LlvmTypes);

impl<'a> Rule<'a> for DivF {
    type Root = arith::DivF;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FDivOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.remf → llvm.frem
struct RemF(LlvmTypes);

impl<'a> Rule<'a> for RemF {
    type Root = arith::RemF;

    fn rewrite(&self, r: &arith::RemF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lhs, rhs, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FRemOp { lhs, rhs, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.negf → llvm.fneg
struct NegF(LlvmTypes);

impl<'a> Rule<'a> for NegF {
    type Root = arith::NegF;

    fn rewrite(&self, r: &arith::NegF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((operand, _, res)) = unary(rw, &self.0, r.operand, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FNegOp { operand, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.maximumf → llvm.intr.maximum
struct MaximumF(LlvmTypes);

impl<'a> Rule<'a> for MaximumF {
    type Root = arith::MaximumF;

    fn rewrite(&self, r: &arith::MaximumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::MaximumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.minimumf → llvm.intr.minimum
struct MinimumF(LlvmTypes);

impl<'a> Rule<'a> for MinimumF {
    type Root = arith::MinimumF;

    fn rewrite(&self, r: &arith::MinimumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::MinimumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.maxnumf → llvm.intr.maxnum
struct MaxNumF(LlvmTypes);

impl<'a> Rule<'a> for MaxNumF {
    type Root = arith::MaxNumF;

    fn rewrite(&self, r: &arith::MaxNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::MaxNumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

/// arith.minnumf → llvm.intr.minnum
struct MinNumF(LlvmTypes);

impl<'a> Rule<'a> for MinNumF {
    type Root = arith::MinNumF;

    fn rewrite(&self, r: &arith::MinNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, b, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::MinNumOp { a, b, fastmath_flags: fastmath(&r.fastmath), res, ..Default::default() })
    }
}

// ---- 类型转换 ----

/// arith.extsi → llvm.sext
struct ExtSI(LlvmTypes);

impl<'a> Rule<'a> for ExtSI {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, arg_ty, res, ..Default::default() })
    }
}

/// arith.extui → llvm.zext
struct ExtUI(LlvmTypes);

impl<'a> Rule<'a> for ExtUI {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, non_neg: r.non_neg, arg_ty, res, ..Default::default() })
    }
}

/// arith.trunci → llvm.trunc
struct TruncI(LlvmTypes);

impl<'a> Rule<'a> for TruncI {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::TruncOp { arg, overflow_flags: overflow(&r.overflow_flags), arg_ty, res, ..Default::default() })
    }
}

/// arith.extf → llvm.fpext
struct ExtF(LlvmTypes);

impl<'a> Rule<'a> for ExtF {
    type Root = arith::ExtF;

    fn rewrite(&self, r: &arith::ExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FPExtOp { arg, fastmath_flags: fastmath(&r.fastmath), arg_ty, res, ..Default::default() })
    }
}

/// arith.truncf → llvm.fptrunc（只转缺省舍入）
struct TruncF(LlvmTypes);

impl<'a> Rule<'a> for TruncF {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FPTruncOp { arg, fastmath_flags: fastmath(&r.fastmath), arg_ty, res, ..Default::default() })
    }
}

/// arith.sitofp → llvm.sitofp
struct SIToFP(LlvmTypes);

impl<'a> Rule<'a> for SIToFP {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SIToFPOp { arg, arg_ty, res, ..Default::default() })
    }
}

/// arith.uitofp → llvm.uitofp
struct UIToFP(LlvmTypes);

impl<'a> Rule<'a> for UIToFP {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::UIToFPOp { arg, non_neg: r.non_neg, arg_ty, res, ..Default::default() })
    }
}

/// arith.fptosi → llvm.fptosi
struct FPToSI(LlvmTypes);

impl<'a> Rule<'a> for FPToSI {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FPToSIOp { arg, arg_ty, res, ..Default::default() })
    }
}

/// arith.fptoui → llvm.fptoui
struct FPToUI(LlvmTypes);

impl<'a> Rule<'a> for FPToUI {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FPToUIOp { arg, arg_ty, res, ..Default::default() })
    }
}

/// arith.bitcast → llvm.bitcast（转换后两边类型相同时直接用操作数）
struct Bitcast(LlvmTypes);

impl<'a> Rule<'a> for Bitcast {
    type Root = arith::Bitcast;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        if arg_ty == res {
            Cast::replace(rw, op, &[arg]);
            return true;
        }
        Cast::replace_with(rw, op, &llvm::BitcastOp { arg, arg_ty, res, ..Default::default() })
    }
}

/// `index_cast` / `index_castui`：转换后按位宽比较，宽了扩展、窄了截断、一样直接用
fn index_cast(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: &Type<'_>, signed: bool, non_neg: bool, op: OpId) -> bool {
    let Some((arg, arg_ty, res)) = unary(rw, t, input, out, op) else { return false };
    let (Some(from), Some(to)) = (arg_ty.bit_width(), res.bit_width()) else { return false };
    if from == to {
        Cast::replace(rw, op, &[arg]);
        return true;
    }
    if from > to {
        return Cast::replace_with(rw, op, &llvm::TruncOp { arg, overflow_flags: None, arg_ty, res, ..Default::default() });
    }
    if signed {
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, arg_ty, res, ..Default::default() })
    } else {
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, non_neg, arg_ty, res, ..Default::default() })
    }
}

/// arith.index_cast → llvm.sext / llvm.trunc / 不变
struct IndexCast(LlvmTypes);

impl<'a> Rule<'a> for IndexCast {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        index_cast(rw, &self.0, r.input, &r.out, true, false, op)
    }
}

/// arith.index_castui → llvm.zext / llvm.trunc / 不变
struct IndexCastUI(LlvmTypes);

impl<'a> Rule<'a> for IndexCastUI {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        index_cast(rw, &self.0, r.input, &r.out, false, r.non_neg, op)
    }
}

// ---- 比较与选择 ----

/// arith.cmpi → llvm.icmp
struct CmpI(LlvmTypes);

impl<'a> Rule<'a> for CmpI {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use arith::CmpIPredicate as A;
        use llvm::ICmpPredicate as L;
        let ty = rw.ssa().value_type(r.lhs).clone();
        let Some((lhs, rhs, lhs_ty)) = binary(rw, &self.0, r.lhs, r.rhs, &ty, op) else { return false };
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
        Cast::replace_with(rw, op, &llvm::ICmpOp { lhs, rhs, predicate, lhs_ty, res: self.0.convert(&r.result), ..Default::default() })
    }
}

/// arith.cmpf → llvm.fcmp
struct CmpF(LlvmTypes);

impl<'a> Rule<'a> for CmpF {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use arith::CmpFPredicate as A;
        use llvm::FCmpPredicate as L;
        let ty = rw.ssa().value_type(r.lhs).clone();
        let Some((lhs, rhs, lhs_ty)) = binary(rw, &self.0, r.lhs, r.rhs, &ty, op) else { return false };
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
        Cast::replace_with(rw, op, &llvm::FCmpOp { lhs, rhs, predicate, fastmath_flags: fastmath(&r.fastmath), lhs_ty, res: self.0.convert(&r.result), ..Default::default() })
    }
}

/// arith.select → llvm.select
struct Select(LlvmTypes);

impl<'a> Rule<'a> for Select {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let cond_ty = rw.ssa().value_type(r.condition).clone();
        if !self.0.direct(&cond_ty) {
            return false;
        }
        let Some((true_value, false_value, res)) = binary(rw, &self.0, r.true_value, r.false_value, &r.result, op) else { return false };
        let condition = Cast::operand(rw, &self.0, r.condition, op);
        Cast::replace_with(
            rw,
            op,
            &llvm::SelectOp { condition, true_value, false_value, fastmath_flags: None, condition_ty: self.0.convert(&cond_ty), res, ..Default::default() },
        )
    }
}

// ---- 扩展精度 ----

/// arith.addui_extended → llvm.intr.uadd.with.overflow + 两个 llvm.extractvalue（只转标量）
struct AddUIExtended(LlvmTypes);

impl<'a> Rule<'a> for AddUIExtended {
    type Root = arith::AddUIExtended;

    fn rewrite(&self, r: &arith::AddUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if matches!(r.sum, Type::Shaped(_)) {
            return false;
        }
        let Some((a, b, sum)) = binary(rw, &self.0, r.lhs, r.rhs, &r.sum, op) else { return false };
        let pair = llvm_struct(&[sum.clone(), Type::I1]);
        let s = Cast::make(
            rw,
            op,
            &llvm::UAddWithOverflowOp { operand0: a, operand1: b, operand0_ty: sum.clone(), operand1_ty: sum.clone(), res: pair.clone(), ..Default::default() },
        );
        let lo = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: position(0), container_ty: pair.clone(), res: sum, ..Default::default() });
        let of = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: position(1), container_ty: pair, res: Type::I1, ..Default::default() });
        Cast::replace(rw, op, &[lo, of]);
        true
    }
}

/// `mulsi_extended` / `mului_extended`：扩到两倍位宽相乘，低半截断、高半右移后截断（只转标量）
fn mul_extended(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, low: &Type<'_>, signed: bool, op: OpId) -> bool {
    if matches!(low, Type::Shaped(_)) {
        return false;
    }
    let Some((a, b, ty)) = binary(rw, t, lhs, rhs, low, op) else { return false };
    let Some(w) = ty.bit_width() else { return false };
    let wide = Type::int(w * 2);
    let ext = |rw: &mut Rewriter<'_, '_>, v: ValueId| {
        if signed {
            Cast::make(rw, op, &llvm::SExtOp { arg: v, arg_ty: ty.clone(), res: wide.clone(), ..Default::default() })
        } else {
            Cast::make(rw, op, &llvm::ZExtOp { arg: v, non_neg: false, arg_ty: ty.clone(), res: wide.clone(), ..Default::default() })
        }
    };
    let (wa, wb) = (ext(rw, a), ext(rw, b));
    let prod = Cast::make(rw, op, &llvm::MulOp { lhs: wa, rhs: wb, overflow_flags: None, res: wide.clone(), ..Default::default() });
    let lo = Cast::make(rw, op, &llvm::TruncOp { arg: prod, overflow_flags: None, arg_ty: wide.clone(), res: ty.clone(), ..Default::default() });
    let shift = Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{w}")), ty: Some(wide.clone()) }, res: wide.clone(), ..Default::default() });
    let hi_wide = Cast::make(rw, op, &llvm::LShrOp { lhs: prod, rhs: shift, is_exact: false, res: wide.clone(), ..Default::default() });
    let hi = Cast::make(rw, op, &llvm::TruncOp { arg: hi_wide, overflow_flags: None, arg_ty: wide, res: ty, ..Default::default() });
    Cast::replace(rw, op, &[lo, hi]);
    true
}

/// arith.mulsi_extended
struct MulSIExtended(LlvmTypes);

impl<'a> Rule<'a> for MulSIExtended {
    type Root = arith::MulSIExtended;

    fn rewrite(&self, r: &arith::MulSIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul_extended(rw, &self.0, r.lhs, r.rhs, &r.low, true, op)
    }
}

/// arith.mului_extended
struct MulUIExtended(LlvmTypes);

impl<'a> Rule<'a> for MulUIExtended {
    type Root = arith::MulUIExtended;

    fn rewrite(&self, r: &arith::MulUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul_extended(rw, &self.0, r.lhs, r.rhs, &r.low, false, op)
    }
}

/// `!llvm.struct<(a, b, ..)>`
pub(super) fn llvm_struct(fields: &[Type<'static>]) -> Type<'static> {
    let body: Vec<alloc::string::String> = fields.iter().map(alloc::string::ToString::to_string).collect();
    Type::Extended(alloc::boxed::Box::new(mlircontext::Extended {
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
        let Some(m) = r.roundingmode else { return false };
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        Cast::replace_with(rw, op, &llvm::ConstrainedFAddIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// arith.subf（带舍入模式）→ llvm.intr.experimental.constrained.fsub
struct ConstrainedSubF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedSubF {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = r.roundingmode else { return false };
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        Cast::replace_with(rw, op, &llvm::ConstrainedFSubIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// arith.mulf（带舍入模式）→ llvm.intr.experimental.constrained.fmul
struct ConstrainedMulF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedMulF {
    type Root = arith::MulF;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = r.roundingmode else { return false };
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        Cast::replace_with(rw, op, &llvm::ConstrainedFMulIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// arith.divf（带舍入模式）→ llvm.intr.experimental.constrained.fdiv
struct ConstrainedDivF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedDivF {
    type Root = arith::DivF;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = r.roundingmode else { return false };
        let Some((arg_0, arg_1, res)) = binary(rw, &self.0, r.lhs, r.rhs, &r.result, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        Cast::replace_with(rw, op, &llvm::ConstrainedFDivIntr { arg_0, arg_1, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// arith.truncf（带舍入模式）→ llvm.intr.experimental.constrained.fptrunc
struct ConstrainedTruncF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedTruncF {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = r.roundingmode else { return false };
        let Some((arg_0, _, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        Cast::replace_with(rw, op, &llvm::ConstrainedFPTruncIntr { arg_0, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// arith.convertf（只有 bf16 ↔ f16）→ 先 `llvm.fpext` 到 f32 再 `llvm.fptrunc`（同 MLIR `ConvertFOpLowering`）
struct ConvertF(LlvmTypes);

impl<'a> Rule<'a> for ConvertF {
    type Root = arith::ConvertF;

    fn rewrite(&self, r: &arith::ConvertF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, &r.out, op) else { return false };
        let f32_ty = match &res {
            Type::Shaped(_) => mlircontext::IntoStatic::into_static(res.with_element(Type::Float(mlircontext::FloatKind::F32))),
            _ => Type::Float(mlircontext::FloatKind::F32),
        };
        let ext = Cast::make(rw, op, &llvm::FPExtOp { arg, res: f32_ty, ..Default::default() });
        Cast::replace_with(rw, op, &llvm::FPTruncOp { arg: ext, res, ..Default::default() })
    }
}

/// arith.subui_extended → llvm.intr.usub.with.overflow + 两个 extractvalue（标量与一维向量）
struct SubUIExtended(LlvmTypes);

impl<'a> Rule<'a> for SubUIExtended {
    type Root = arith::SubUIExtended;

    fn rewrite(&self, r: &arith::SubUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((operand0, operand1, diff)) = binary(rw, &self.0, r.lhs, r.rhs, &r.diff, op) else { return false };
        let borrow = self.0.convert(&r.borrow);
        let pair = llvm_struct(&[diff.clone(), borrow.clone()]);
        let s = Cast::make(rw, op, &llvm::USubWithOverflowOp { operand0, operand1, res: pair, ..Default::default() });
        let d = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: position(0), res: diff, ..Default::default() });
        let b = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: position(1), res: borrow, ..Default::default() });
        Cast::replace(rw, op, &[d, b]);
        true
    }
}
