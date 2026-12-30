//! `ArithToLlvm`：arith 方言 → llvm 方言（对应 MLIR 的 `-convert-arith-to-llvm`）。
//!
//! 一个 arith op 一条规则，多数是一对一换成同义的 llvm op；`index` 按 [`LlvmTypes`] 换成整数。
//! 标量与一维向量直接转；多维向量（LLVM 没有）不转，留下来报错。
//! 不转：`ceildiv*` / `floordivsi` 等需先展开的 op、带舍入方式的浮点运算、`scaling_*`、`flush_denormals`。

use mlirformat::dialects::llvm::IntegerOverflowFlags;

use functable::Executor;
use mlircontext::{AttrData, Op, OpId, Ty, TypeData, ValueId, Context, TypeTrait};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, llvm};
use mlircontext::StaticSingleAssignment;

use crate::behaviors::op_rule;
use super::{Cast, LlvmConst, Lowering, LlvmTypes, nd_lead, positions, llvm_fastmath, llvm_overflow, unroll};
use crate::{Pass, PassCx, PassError, RuleRewriter, Rule, RuleTable};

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

impl<E: Executor + Sync> Pass<E> for ArithToLlvm {
    fn name(&self) -> &str {
        "convert-arith-to-llvm"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.lowering.run((exec, cx), Pass::<E>::name(self), ssa, op)
    }
}

/// 登记 arith → llvm 的全部规则
pub(super) fn register(t: &mut RuleTable, ty: LlvmTypes) {
    t.add(Constant(ty));
    t.add(op_rule(move |r: &arith::AddI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::AddOp { lhs, rhs, overflow_flags: llvm_overflow(r.overflow_flags), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::SubI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::SubOp { lhs, rhs, overflow_flags: llvm_overflow(r.overflow_flags), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MulI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::MulOp { lhs, rhs, overflow_flags: llvm_overflow(r.overflow_flags), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::DivSI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::SDivOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::DivUI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::UDivOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::RemSI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::SRemOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::RemUI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::URemOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::AndI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::AndOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::OrI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::OrOp { lhs, rhs, is_disjoint: false, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::XOrI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::XOrOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::ShLI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::ShlOp { lhs, rhs, overflow_flags: llvm_overflow(r.overflow_flags), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::ShRSI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::AShrOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::ShRUI, op, rw| {
        int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |lhs, rhs, res| llvm::LShrOp { lhs, rhs, is_exact: r.is_exact, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MaxSI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |a, b, res| llvm::SMaxOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::MaxUI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |a, b, res| llvm::UMaxOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::MinSI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |a, b, res| llvm::SMinOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::MinUI, op, rw| int2(rw, &ty, op, [r.lhs, r.rhs], r.result, |a, b, res| llvm::UMinOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::AddF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |lhs, rhs, res| llvm::FAddOp { lhs, rhs, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::SubF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |lhs, rhs, res| llvm::FSubOp { lhs, rhs, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MulF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |lhs, rhs, res| llvm::FMulOp { lhs, rhs, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::DivF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |lhs, rhs, res| llvm::FDivOp { lhs, rhs, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::RemF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, None, |lhs, rhs, res| llvm::FRemOp { lhs, rhs, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::NegF, op, rw| {
        float1(rw, &ty, op, r.operand, r.result, None, |operand, res| llvm::FNegOp { operand, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::AddF, op, rw| {
        constrained2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |arg_0, arg_1, res, roundingmode| llvm::ConstrainedFAddIntr { arg_0, arg_1, roundingmode, fp_exception_behavior: llvm::FPExceptionBehavior::Ignore, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::SubF, op, rw| {
        constrained2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |arg_0, arg_1, res, roundingmode| llvm::ConstrainedFSubIntr { arg_0, arg_1, roundingmode, fp_exception_behavior: llvm::FPExceptionBehavior::Ignore, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MulF, op, rw| {
        constrained2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |arg_0, arg_1, res, roundingmode| llvm::ConstrainedFMulIntr { arg_0, arg_1, roundingmode, fp_exception_behavior: llvm::FPExceptionBehavior::Ignore, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::DivF, op, rw| {
        constrained2(rw, &ty, op, [r.lhs, r.rhs], r.result, r.roundingmode, |arg_0, arg_1, res, roundingmode| llvm::ConstrainedFDivIntr { arg_0, arg_1, roundingmode, fp_exception_behavior: llvm::FPExceptionBehavior::Ignore, res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MaximumF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, None, |a, b, res| llvm::MaximumOp { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MinimumF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, None, |a, b, res| llvm::MinimumOp { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MaxNumF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, None, |a, b, res| llvm::MaxNumOp { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::MinNumF, op, rw| {
        float2(rw, &ty, op, [r.lhs, r.rhs], r.result, None, |a, b, res| llvm::MinNumOp { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::ExtSI, op, rw| int1(rw, &ty, op, r.input, r.out, |arg, res| llvm::SExtOp { arg, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::ExtUI, op, rw| int1(rw, &ty, op, r.input, r.out, |arg, res| llvm::ZExtOp { arg, non_neg: r.non_neg, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::TruncI, op, rw| {
        int1(rw, &ty, op, r.input, r.out, |arg, res| llvm::TruncOp { arg, overflow_flags: llvm_overflow(r.overflow_flags), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &arith::ExtF, op, rw| {
        float1(rw, &ty, op, r.input, r.out, None, |arg, res| llvm::FPExtOp { arg, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    // arith.truncf → llvm.fptrunc（只转缺省舍入）
    t.add(op_rule(move |r: &arith::TruncF, op, rw| {
        float1(rw, &ty, op, r.input, r.out, r.roundingmode, |arg, res| llvm::FPTruncOp { arg, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(ConstrainedTruncF(ty)).add(ConvertF(ty));
    t.add(op_rule(move |r: &arith::SIToFP, op, rw| int1(rw, &ty, op, r.input, r.out, |arg, res| llvm::SIToFPOp { arg, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::UIToFP, op, rw| int1(rw, &ty, op, r.input, r.out, |arg, res| llvm::UIToFPOp { arg, non_neg: r.non_neg, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::FPToSI, op, rw| float1(rw, &ty, op, r.input, r.out, None, |arg, res| llvm::FPToSIOp { arg, res, ..Default::default() })));
    t.add(op_rule(move |r: &arith::FPToUI, op, rw| float1(rw, &ty, op, r.input, r.out, None, |arg, res| llvm::FPToUIOp { arg, res, ..Default::default() })));
    t.add(Bitcast(ty));
    t.add(op_rule(move |r: &arith::IndexCast, op, rw| unroll(rw, &ty, op) || index_cast(rw, &ty, r.input, r.out, true, false, op)));
    t.add(op_rule(move |r: &arith::IndexCastUI, op, rw| unroll(rw, &ty, op) || index_cast(rw, &ty, r.input, r.out, false, r.non_neg, op)));
    t.add(CmpI(ty)).add(CmpF(ty)).add(Select(ty));
    t.add(CeilDivSI(ty)).add(CeilDivUI(ty)).add(FloorDivSI(ty));
    t.add(AddUIExtended(ty)).add(SubUIExtended(ty));
    t.add(op_rule(move |r: &arith::MulSIExtended, op, rw| mul_extended(rw, &ty, r.lhs, r.rhs, r.low, true, op)));
    t.add(op_rule(move |r: &arith::MulUIExtended, op, rw| mul_extended(rw, &ty, r.lhs, r.rhs, r.low, false, op)));
}

// ---- 共用 ----

impl LlvmTypes {
    /// LLVM 能直接表示的类型：标量、0 维（转成 `vector<1xT>`）或一维向量；元素是没有转换规则的浮点（`tf32`，同 MLIR
    /// `convertFloatType` 给空）不算，op 原样留着
    fn direct(&self, ctx: &Context, ty: Ty) -> bool {
        match ctx.ty_data(ty) {
            _ if let Some(_s) = Shaped::of(ty, ctx) => Shaped::vector(ty, ctx).is_some_and(|v| v.rank().is_some_and(|n| n <= 1) && self.direct(ctx, v.elem)),
            TypeData::Float(k) => LlvmTypes::float_convertible(*k),
            _ => true,
        }
    }
}

/// 二元 op 的两个操作数转好类型；结果类型不能直接表示时为 `None`
fn binary(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, ty: Ty, op: OpId) -> Option<(ValueId, ValueId, Ty)> {
    let ctx = rw.ctx();
    if !t.direct(ctx, ty) {
        return None;
    }
    let l = Cast::operand(rw, t, lhs, op);
    let r = Cast::operand(rw, t, rhs, op);
    Some((l, r, t.convert(ctx, ty)))
}

/// 一元转换 op 的操作数转好类型，连同转换后的源类型、目标类型
fn unary(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, op: OpId) -> Option<(ValueId, Ty, Ty)> {
    let ctx = rw.ctx();
    let in_ty = rw.ty_of(input);
    if !t.direct(ctx, out) || !t.direct(ctx, in_ty) {
        return None;
    }
    let v = Cast::operand(rw, t, input, op);
    Some((v, t.convert(ctx, in_ty), t.convert(ctx, out)))
}

/// 一对一的整数二元运算：多维向量先按行展开（[`unroll`]），操作数转好类型后换成 `make` 给的 llvm op
fn int2<T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, [lhs, rhs]: [ValueId; 2], out: Ty, make: impl FnOnce(ValueId, ValueId, Ty) -> T) -> bool {
    if unroll(rw, t, op) {
        return true;
    }
    let Some((a, b, res)) = binary(rw, t, lhs, rhs, out, op) else { return false };
    Cast::replace_with(rw, op, &make(a, b, res))
}

/// 一对一的一元运算，做法同 [`int2`]
fn int1<T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, input: ValueId, out: Ty, make: impl FnOnce(ValueId, Ty) -> T) -> bool {
    if unroll(rw, t, op) {
        return true;
    }
    let Some((arg, _, res)) = unary(rw, t, input, out, op) else { return false };
    Cast::replace_with(rw, op, &make(arg, res))
}

/// 浮点二元运算：带舍入方式的只展开、不转（LLVM 普通浮点指令只有缺省舍入），其余同 [`int2`]
fn float2<T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, xs: [ValueId; 2], out: Ty, rounding: Option<arith::RoundingMode>, make: impl FnOnce(ValueId, ValueId, Ty) -> T) -> bool {
    !LlvmTypes::unsupported_fp(rw, op) && if rounding.is_some() { unroll(rw, t, op) } else { int2(rw, t, op, xs, out, make) }
}

/// 浮点一元运算，做法同 [`float2`]
fn float1<T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, input: ValueId, out: Ty, rounding: Option<arith::RoundingMode>, make: impl FnOnce(ValueId, Ty) -> T) -> bool {
    !LlvmTypes::unsupported_fp(rw, op) && if rounding.is_some() { unroll(rw, t, op) } else { int1(rw, t, op, input, out, make) }
}

/// 带舍入方式的浮点二元运算 → `llvm.intr.experimental.constrained.*`（不带 fastmath，异常行为由 `make` 填 `ignore`，同 MLIR 的 `Constrained*OpLowering`）
fn constrained2<T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, [lhs, rhs]: [ValueId; 2], out: Ty, rounding: Option<arith::RoundingMode>, make: impl FnOnce(ValueId, ValueId, Ty, llvm::RoundingMode) -> T) -> bool {
    if LlvmTypes::unsupported_fp(rw, op) {
        return false;
    }
    let Some(m) = rounding else { return false };
    let Some((a, b, res)) = binary(rw, t, lhs, rhs, out, op) else { return false };
    Cast::replace_with(rw, op, &make(a, b, res, llvm_rounding(m)))
}

// ---- 常量 ----

/// arith.constant → llvm.mlir.constant
struct Constant(LlvmTypes);

impl<'a> Rule<'a> for Constant {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // n 维向量常量也转：结果类型是嵌套数组，属性照搬（同 MLIR）
        let nd_ok = nd_lead(ctx, r.result).is_some() && Shaped::of(r.result, ctx).is_some_and(|s| self.0.direct(ctx, s.elem));
        if !self.0.direct(ctx, r.result) && !nd_ok {
            return false;
        }
        // 属性原样搬（`42 : index` 留着 index，同 MLIR 的 `oneToOneRewrite`），只转结果类型
        Cast::replace_with(rw, op, &llvm::ConstantOp { value: r.value, res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

// ---- 类型转换 ----

/// arith.bitcast → llvm.bitcast（转换后两边类型相同时直接用操作数）
struct Bitcast(LlvmTypes);

impl<'a> Rule<'a> for Bitcast {
    type Root = arith::Bitcast;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = r.out;
        if same_descriptor(rw, &self.0, r.input, out, op) {
            return true;
        }
        let Some((arg, arg_ty, res)) = unary(rw, &self.0, r.input, r.out, op) else { return false };
        if arg_ty == res {
            Cast::replace(rw, op, &[arg]);
            return true;
        }
        Cast::replace_with(rw, op, &llvm::BitcastOp { arg, res, ..Default::default() })
    }
}

/// memref 之间的转换（`index_cast` / `bitcast`）：两边转成同一个描述符就是原值（同 MLIR：转换后类型相同则直接替换）
fn same_descriptor(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, op: OpId) -> bool {
    let ctx = rw.ctx();
    let in_ty = rw.ssa().value(input).ty();
    let is_memref = |ty: Ty| Shaped::memref(ty, ctx).is_some();
    if !is_memref(in_ty) || !is_memref(out) || t.convert(ctx, in_ty) != t.convert(ctx, out) {
        return false;
    }
    let v = Cast::operand(rw, t, input, op);
    Cast::replace(rw, op, &[v]);
    true
}

/// `index_cast` / `index_castui`：转换后按位宽比较，宽了扩展、窄了截断、一样直接用
fn index_cast(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, signed: bool, non_neg: bool, op: OpId) -> bool {
    let ctx = rw.ctx();
    if same_descriptor(rw, t, input, out, op) {
        return true;
    }
    let Some((arg, arg_ty, res)) = unary(rw, t, input, out, op) else { return false };
    let (Some(from), Some(to)) = (ctx.bit_width(arg_ty), ctx.bit_width(res)) else { return false };
    if from == to {
        Cast::replace(rw, op, &[arg]);
        return true;
    }
    if from > to {
        return Cast::replace_with(rw, op, &llvm::TruncOp { arg, overflow_flags: IntegerOverflowFlags::none, res, ..Default::default() });
    }
    if signed {
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, res, ..Default::default() })
    } else {
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, non_neg, res, ..Default::default() })
    }
}

// ---- 比较与选择 ----

/// arith.cmpi → llvm.icmp
struct CmpI(LlvmTypes);

impl<'a> Rule<'a> for CmpI {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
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
        Cast::replace_with(rw, op, &llvm::ICmpOp { lhs, rhs, predicate, res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

/// arith.cmpf → llvm.fcmp
struct CmpF(LlvmTypes);

impl<'a> Rule<'a> for CmpF {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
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
        Cast::replace_with(rw, op, &llvm::FCmpOp { lhs, rhs, predicate, fastmath_flags: llvm_fastmath(r.fastmath), res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

/// arith.select → llvm.select
struct Select(LlvmTypes);

impl<'a> Rule<'a> for Select {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if unroll(rw, &self.0, op) {
            return true;
        }
        let cond_ty = rw.ssa().value(r.condition).ty();
        if !self.0.direct(ctx, cond_ty) {
            return false;
        }
        let result = r.result;
        let Some((true_value, false_value, res)) = binary(rw, &self.0, r.true_value, r.false_value, result, op) else { return false };
        let condition = Cast::operand(rw, &self.0, r.condition, op);
        let res = res;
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

    fn rewrite(&self, r: &arith::AddUIExtended, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((a, b, sum)) = binary(rw, &self.0, r.lhs, r.rhs, r.sum, op) else { return false };
        let overflow = self.0.convert(ctx, r.overflow);
        let pair = llvm_struct(ctx, &[sum, overflow]);
        let s = Cast::make(
            rw,
            op,
            &llvm::UAddWithOverflowOp { operand0: a, operand1: b, res: pair, ..Default::default() },
        );
        let lo = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(ctx, &[0]), res: sum, ..Default::default() });
        let of = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(ctx, &[1]), res: overflow, ..Default::default() });
        Cast::replace(rw, op, &[lo, of]);
        true
    }
}

// ---- ceildivsi / ceildivui / floordivsi（同 MLIR arith-to-llvm 先跑的 `populateCeilFloorDivExpandOpsPatterns`，
// 展开成的 arith 运算直接写成对应的 llvm op）----

/// 展开时用的小工具（index 的转换也用）：在 `op` 之前建 llvm op，类型都是 `ty`
pub(super) struct Expand<'r, 'x, 'y> {
    rw: &'r mut RuleRewriter<'x, 'y>,
    op: OpId,
    ty: Ty,
    bool_ty: Ty,
}

impl Expand<'_, '_, '_> {
    pub(super) fn new<'r, 'x, 'y>(rw: &'r mut RuleRewriter<'x, 'y>, op: OpId, ty: Ty) -> Expand<'r, 'x, 'y> {
        let ctx = rw.ctx();
        let bool_ty = Shaped::with_elem(ty, Ty::I1, ctx);
        Expand { rw, op, ty, bool_ty }
    }

    /// `v` 当作 `ty` 类型用
    pub(super) fn arg(&mut self, v: ValueId) -> ValueId {
        Cast::to(self.rw, v, self.ty, self.op)
    }

    pub(super) fn constant(&mut self, v: i64) -> ValueId {
        let ctx = self.rw.ctx();
        LlvmConst::new(self.rw, self.op).int(ctx, self.ty, v)
    }

    pub(super) fn icmp(&mut self, predicate: llvm::ICmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::ICmpOp { lhs, rhs, predicate, res: self.bool_ty, ..Default::default() })
    }

    pub(super) fn and(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::AndOp { lhs, rhs, res: self.bool_ty, ..Default::default() })
    }

    pub(super) fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::AddOp { lhs, rhs, overflow_flags: IntegerOverflowFlags::none, res: self.ty, ..Default::default() })
    }

    pub(super) fn sub(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::SubOp { lhs, rhs, overflow_flags: IntegerOverflowFlags::none, res: self.ty, ..Default::default() })
    }

    pub(super) fn mul(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::MulOp { lhs, rhs, overflow_flags: IntegerOverflowFlags::none, res: self.ty, ..Default::default() })
    }

    pub(super) fn sdiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::SDivOp { lhs, rhs, is_exact: false, res: self.ty, ..Default::default() })
    }

    pub(super) fn udiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::UDivOp { lhs, rhs, is_exact: false, res: self.ty, ..Default::default() })
    }

    pub(super) fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::SelectOp { condition, true_value, false_value, fastmath_flags: None, res: self.ty, ..Default::default() })
    }

    /// 用 `v` 替换掉 `op`
    pub(super) fn done(self, v: ValueId) -> bool {
        Cast::replace(self.rw, self.op, &[v]);
        true
    }

    /// `cond ? t : f` 替换掉 `op`
    fn select_replace(mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> bool {
        let v = self.select(condition, true_value, false_value);
        self.done(v)
    }
}

/// arith.ceildivsi：`q = a / b`；`a != q * b` 且 a、b 同号时 `q + 1`
struct CeilDivSI(LlvmTypes);

impl<'a> Rule<'a> for CeilDivSI {
    type Root = arith::CeilDivSI;

    fn rewrite(&self, r: &arith::CeilDivSI, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use llvm::ICmpPredicate as P;
        let result = r.result;
        let Some((a, b, ty)) = binary(rw, &self.0, r.lhs, r.rhs, result, op) else { return false };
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

    fn rewrite(&self, r: &arith::CeilDivUI, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use llvm::ICmpPredicate as P;
        let result = r.result;
        let Some((a, b, ty)) = binary(rw, &self.0, r.lhs, r.rhs, result, op) else { return false };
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

    fn rewrite(&self, r: &arith::FloorDivSI, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if unroll(rw, &self.0, op) {
            return true;
        }
        use llvm::ICmpPredicate as P;
        let result = r.result;
        let Some((a, b, ty)) = binary(rw, &self.0, r.lhs, r.rhs, result, op) else { return false };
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
fn mul_extended(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, low: Ty, signed: bool, op: OpId) -> bool {
    let ctx = rw.ctx();
    let Some((a, b, ty)) = binary(rw, t, lhs, rhs, low, op) else { return false };
    let (wide, shift_attr) = match &ty {
        _ if let Some(s) = Shaped::of(ty, ctx) => {
            let Some(w) = ctx.bit_width(s.elem) else { return false };
            let wide = Shaped::with_elem(ty, ctx.int(w * 2), ctx);
            let splat = AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<{w}>")), ty: Some(wide) };
            (wide, ctx.attr(splat))
        }
        _ => {
            let Some(w) = ctx.bit_width(ty) else { return false };
            let wide = ctx.int(w * 2);
            (wide, ctx.attr(AttrData::int(w as i128, Some(wide))))
        }
    };
    let ext = |rw: &mut RuleRewriter<'_, '_>, v: ValueId| {
        if signed {
            Cast::make(rw, op, &llvm::SExtOp { arg: v, res: wide, ..Default::default() })
        } else {
            Cast::make(rw, op, &llvm::ZExtOp { arg: v, non_neg: false, res: wide, ..Default::default() })
        }
    };
    let (wa, wb) = (ext(rw, a), ext(rw, b));
    let prod = Cast::make(rw, op, &llvm::MulOp { lhs: wa, rhs: wb, overflow_flags: IntegerOverflowFlags::none, res: wide, ..Default::default() });
    let lo = Cast::make(rw, op, &llvm::TruncOp { arg: prod, overflow_flags: IntegerOverflowFlags::none, res: ty, ..Default::default() });
    let shift = Cast::make(rw, op, &llvm::ConstantOp { value: shift_attr, res: wide, ..Default::default() });
    let hi_wide = Cast::make(rw, op, &llvm::LShrOp { lhs: prod, rhs: shift, is_exact: false, res: wide, ..Default::default() });
    let hi = Cast::make(rw, op, &llvm::TruncOp { arg: hi_wide, overflow_flags: IntegerOverflowFlags::none, res: ty, ..Default::default() });
    Cast::replace(rw, op, &[lo, hi]);
    true
}

/// `!llvm.struct<(a, b, ..)>`
pub(super) fn llvm_struct(ctx: &Context, fields: &[Ty]) -> Ty {
    llvm::LlvmStruct { fields: Some(fields.to_vec()), ..Default::default() }.ty(ctx)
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

/// arith.truncf（带舍入模式）→ llvm.intr.experimental.constrained.fptrunc
struct ConstrainedTruncF(LlvmTypes);

impl<'a> Rule<'a> for ConstrainedTruncF {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        let Some(m) = r.roundingmode else { return false };
        let out = r.out;
        let Some((arg_0, _, res)) = unary(rw, &self.0, r.input, out, op) else { return false };
        let (roundingmode, fp_exception_behavior) = (llvm_rounding(m), llvm::FPExceptionBehavior::Ignore);
        Cast::replace_with(rw, op, &llvm::ConstrainedFPTruncIntr { arg_0, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// arith.convertf（只有 bf16 ↔ f16）→ 先 `llvm.fpext` 到 f32 再 `llvm.fptrunc`（同 MLIR `ConvertFOpLowering`）
struct ConvertF(LlvmTypes);

impl<'a> Rule<'a> for ConvertF {
    type Root = arith::ConvertF;

    fn rewrite(&self, r: &arith::ConvertF, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let out = r.out;
        let Some((arg, _, res)) = unary(rw, &self.0, r.input, out, op) else { return false };
        let f32_ty = match &res {
            _ if let Some(_s) = Shaped::of(res, ctx) => Shaped::with_elem(res, ctx.ty(TypeData::Float(mlircontext::FloatKind::F32)), ctx),
            _ => ctx.ty(TypeData::Float(mlircontext::FloatKind::F32)),
        };
        let ext = Cast::make(rw, op, &llvm::FPExtOp { arg, res: f32_ty, ..Default::default() });
        Cast::replace_with(rw, op, &llvm::FPTruncOp { arg: ext, res, ..Default::default() })
    }
}

/// arith.subui_extended → llvm.intr.usub.with.overflow + 两个 extractvalue（标量与一维向量）
struct SubUIExtended(LlvmTypes);

impl<'a> Rule<'a> for SubUIExtended {
    type Root = arith::SubUIExtended;

    fn rewrite(&self, r: &arith::SubUIExtended, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((operand0, operand1, diff)) = binary(rw, &self.0, r.lhs, r.rhs, r.diff, op) else { return false };
        let borrow = self.0.convert(ctx, r.borrow);
        let pair = llvm_struct(ctx, &[diff, borrow]);
        let s = Cast::make(rw, op, &llvm::USubWithOverflowOp { operand0, operand1, res: pair, ..Default::default() });
        let d = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(ctx, &[0]), res: diff, ..Default::default() });
        let b = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(ctx, &[1]), res: borrow, ..Default::default() });
        Cast::replace(rw, op, &[d, b]);
        true
    }
}
