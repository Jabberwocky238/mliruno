//! `MathToLlvm`：math 方言 → llvm intrinsic（对应 MLIR 的 `-convert-math-to-llvm`）。
//!
//! 规则表与 MLIR `populateMathToLLVMConversionPatterns` 一致：
//! 一对一：`absf` `absi` `ceil` `copysign` `cos` `cosh` `acos` `sin` `sinh` `asin` `tan` `tanh` `atan` `atan2`
//! `ctlz` `cttz` `ctpop` `exp` `exp2` `floor` `fma` `log` `log10` `log2` `powf` `fpowi` `round` `roundeven` `sqrt`
//! `trunc` → 同义的 `llvm.intr.*`（带舍入模式的 `fma` → `llvm.intr.experimental.constrained.fma`，异常行为 `ignore`）；
//! 展开：`expm1` = `exp(x) - 1`，`rsqrt` = `1 / sqrt(x)`，`log1p` = `log(1 + x)`（只在 `approximate-log1p`，缺省开），
//! `sincos` → `llvm.intr.sincos` + 两个 `extractvalue`，`isnan` / `isfinite` → `llvm.intr.is.fpclass`
//! （`fcNan` / `fcFinite`）。
//! 标量与一维向量直接转。其余 math op（`erf`、`cbrt`、`isinf` 等）不在这里转，留给 [`super::MathToLibm`] 等，
//! 所以这一步不因剩下 math op 报错（同 MLIR：math 方言不是非法方言）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use functable::Executor;
use mlircontext::{Attr, AttrData, Op, OpId, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::{llvm, math};
use mlircontext::StaticSingleAssignment;

use crate::behaviors::op_rule;
use super::{Cast, LlvmConst, Lowering, LlvmTypes, llvm_fastmath, unroll};
use crate::{Pass, PassCx, PassError, RuleRewriter, Rule, RuleTable};

/// math → llvm
pub struct MathToLlvm {
    lowering: Lowering,
}

impl Default for MathToLlvm {
    fn default() -> Self {
        Self::new(LlvmTypes::default())
    }
}

impl MathToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self::with_options(types, true)
    }

    /// `approximate_log1p`：同 MLIR 的 `approximate-log1p` 选项，开时 `log1p` 展开成 `log(1 + x)`
    pub fn with_options(types: LlvmTypes, approximate_log1p: bool) -> Self {
        let mut rules = RuleTable::new();
        register(&mut rules, types);
        if approximate_log1p {
            rules.add(Log1p(types));
        }
        Self { lowering: Lowering::new(rules, &[]) }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl<E: Executor + Sync> Pass<E> for MathToLlvm {
    fn name(&self) -> &str {
        "convert-math-to-llvm"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.lowering.run((exec, cx), Pass::<E>::name(self), ssa, op)
    }
}

fn register(t: &mut RuleTable, ty: LlvmTypes) {
    t.add(op_rule(move |r: &math::IsNaNOp, op, rw| fpclass(rw, &ty, r.operand, r.result, 0x3, op)));
    t.add(op_rule(move |r: &math::IsFiniteOp, op, rw| fpclass(rw, &ty, r.operand, r.result, 0x1f8, op)));
    t.add(op_rule(move |r: &math::AbsF, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::FAbsOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::AbsIOp, op, rw| {
        let ctx = rw.ctx();
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::AbsOp { in_, is_int_min_poison: i1(ctx, false), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CeilOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::FCeilOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CopySignOp, op, rw| {
        one_to_one(rw, &ty, op, [r.lhs, r.rhs], r.result, |[a, b], res| llvm::CopySignOp { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CosOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::CosOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CoshOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::CoshOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::AcosOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::ACosOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CountLeadingZerosOp, op, rw| {
        let ctx = rw.ctx();
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::CountLeadingZerosOp { in_, is_zero_poison: i1(ctx, false), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CountTrailingZerosOp, op, rw| {
        let ctx = rw.ctx();
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::CountTrailingZerosOp { in_, is_zero_poison: i1(ctx, false), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::CtPopOp, op, rw| one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::CtPopOp { in_, res, ..Default::default() })));
    t.add(op_rule(move |r: &math::Exp2Op, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::Exp2Op { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(ExpM1(ty));
    t.add(op_rule(move |r: &math::ExpOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::ExpOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::FPowIOp, op, rw| {
        one_to_one(rw, &ty, op, [r.lhs, r.rhs], r.result, |[val, power], res| llvm::PowIOp { val, power, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::FloorOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::FFloorOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(Fma(ty)).add(ConstrainedFma(ty));
    t.add(op_rule(move |r: &math::Log10Op, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::Log10Op { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::Log2Op, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::Log2Op { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::LogOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::LogOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::PowFOp, op, rw| {
        one_to_one(rw, &ty, op, [r.lhs, r.rhs], r.result, |[a, b], res| llvm::PowOp { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::RoundEvenOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::RoundEvenOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::RoundOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::RoundOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(Rsqrt(ty));
    t.add(Sincos(ty));
    t.add(op_rule(move |r: &math::SinOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::SinOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::SinhOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::SinhOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::AsinOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::ASinOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::SqrtOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::SqrtOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::TruncOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::FTruncOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::TanOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::TanOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::TanhOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::TanhOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::AtanOp, op, rw| {
        one_to_one(rw, &ty, op, [r.operand], r.result, |[in_], res| llvm::ATanOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
    t.add(op_rule(move |r: &math::Atan2Op, op, rw| {
        one_to_one(rw, &ty, op, [r.lhs, r.rhs], r.result, |[a, b], res| llvm::ATan2Op { a, b, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }));
}

/// 标量、0 维（转成 `vector<1xT>`）或一维向量
fn direct(ctx: &Context, ty: Ty) -> bool {
    match ty {
        _ if let Some(_s) = Shaped::of(ty, ctx) => Shaped::vector(ty, ctx).is_some_and(|v| v.rank().is_some_and(|n| n <= 1)),
        _ => true,
    }
}

fn i1(ctx: &Context, v: bool) -> Attr {
    ctx.attr(AttrData::Bool(v))
}

/// 操作数转好类型，连同结果类型；不能直接表示时为 `None`
fn args<const N: usize>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, vs: [ValueId; N], result: Ty, op: OpId) -> Option<([ValueId; N], Ty)> {
    let ctx = rw.ctx();
    if !direct(ctx, result) {
        return None;
    }
    Some((vs.map(|v| Cast::operand(rw, t, v, op)), t.convert(ctx, result)))
}

/// 一对一的运算：元素类型 LLVM 没有的不转，多维向量先按行展开（[`unroll`]），操作数转好类型后换成 `make` 给的 llvm op
fn one_to_one<const N: usize, T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, vs: [ValueId; N], result: Ty, make: impl FnOnce([ValueId; N], Ty) -> T) -> bool {
    if LlvmTypes::unsupported_fp(rw, op) {
        return false;
    }
    if unroll(rw, t, op) {
        return true;
    }
    let Some((xs, res)) = args(rw, t, vs, result, op) else { return false };
    Cast::replace_with(rw, op, &make(xs, res))
}

/// expm1(x) = exp(x) - 1
struct ExpM1(LlvmTypes);
impl<'a> Rule<'a> for ExpM1 {
    type Root = math::ExpM1Op;
    fn rewrite(&self, r: &math::ExpM1Op, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = r.result;
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], result, op) else { return false };
        // 先建常量再算（同 MLIR `ExpM1OpLowering` 的建立顺序）
        let one = LlvmConst::new(rw, op).float(ctx, res, "1.000000e+00");
        let e = Cast::make(rw, op, &llvm::ExpOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() });
        Cast::replace_with(rw, op, &llvm::FSubOp { lhs: e, rhs: one, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }
}

/// math.fma → llvm.intr.fma（只转缺省舍入）
struct Fma(LlvmTypes);
impl<'a> Rule<'a> for Fma {
    type Root = math::FmaOp;
    fn rewrite(&self, r: &math::FmaOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        if r.roundingmode.is_some() {
            return false;
        }
        let result = r.result;
        let Some(([a, b, c], res)) = args(rw, &self.0, [r.a, r.b, r.c], result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FMAOp { a, b, c, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }
}

/// log1p(x) = log(1 + x)
struct Log1p(LlvmTypes);
impl<'a> Rule<'a> for Log1p {
    type Root = math::Log1pOp;
    fn rewrite(&self, r: &math::Log1pOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = r.result;
        let Some(([x], res)) = args(rw, &self.0, [r.operand], result, op) else { return false };
        let one = LlvmConst::new(rw, op).float(ctx, res, "1.000000e+00");
        let s = Cast::make(rw, op, &llvm::FAddOp { lhs: one, rhs: x, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() });
        Cast::replace_with(rw, op, &llvm::LogOp { in_: s, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }
}

/// rsqrt(x) = 1 / sqrt(x)
struct Rsqrt(LlvmTypes);
impl<'a> Rule<'a> for Rsqrt {
    type Root = math::RsqrtOp;
    fn rewrite(&self, r: &math::RsqrtOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = r.result;
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], result, op) else { return false };
        // 先建常量再算（同 MLIR `RsqrtOpLowering` 的建立顺序）
        let one = LlvmConst::new(rw, op).float(ctx, res, "1.000000e+00");
        let s = Cast::make(rw, op, &llvm::SqrtOp { in_, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() });
        Cast::replace_with(rw, op, &llvm::FDivOp { lhs: one, rhs: s, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() })
    }
}

/// MLIR `llvm::FPClassTest`：`fcNan` = 0x3，`fcFinite` = 0x1f8
///
/// `llvm.intr.is.fpclass` 的类别位：signaling NaN 1、quiet NaN 2、−inf 4、−normal 8、−subnormal 16、−0 32、
/// +0 64、+subnormal 128、+normal 256、+inf 512
fn fpclass(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, x: ValueId, result: Ty, bits: u32, op: OpId) -> bool {
    let ctx = rw.ctx();
    one_to_one(rw, t, op, [x], result, |[in_], res| llvm::IsFPClass { in_, bit: ctx.attr(AttrData::int(bits as i128, Some(Ty::I32))), res, ..Default::default() })
}

/// 带舍入模式的 math.fma → llvm.intr.experimental.constrained.fma（不带 fastmath，异常行为 `ignore`）
struct ConstrainedFma(LlvmTypes);
impl<'a> Rule<'a> for ConstrainedFma {
    type Root = math::FmaOp;
    fn rewrite(&self, r: &math::FmaOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let Some(mode) = r.roundingmode else { return false };
        let result = r.result;
        let Some(([arg_0, arg_1, arg_2], res)) = args(rw, &self.0, [r.a, r.b, r.c], result, op) else { return false };
        let roundingmode = super::arith_to_llvm::llvm_rounding(mode);
        let fp_exception_behavior = llvm::FPExceptionBehavior::Ignore;
        Cast::replace_with(rw, op, &llvm::ConstrainedFMAIntr { arg_0, arg_1, arg_2, roundingmode, fp_exception_behavior, res, ..Default::default() })
    }
}

/// math.sincos → llvm.intr.sincos（结果 `struct<(T, T)>`）+ 两个 extractvalue
struct Sincos(LlvmTypes);
impl<'a> Rule<'a> for Sincos {
    type Root = math::SincosOp;
    fn rewrite(&self, r: &math::SincosOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let sin_ty = r.sin;
        let Some(([val], ty)) = args(rw, &self.0, [r.operand], sin_ty, op) else { return false };
        let res = super::arith_to_llvm::llvm_struct(ctx, &[ty, ty]);
        let s = Cast::make(rw, op, &llvm::SincosOp { val, fastmath_flags: llvm_fastmath(r.fastmath), res, ..Default::default() });
        let sin = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: super::positions(ctx, &[0]), res: ty, ..Default::default() });
        let cos = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: super::positions(ctx, &[1]), res: ty, ..Default::default() });
        Cast::replace(rw, op, &[sin, cos]);
        true
    }
}
