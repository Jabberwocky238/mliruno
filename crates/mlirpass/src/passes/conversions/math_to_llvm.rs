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

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{llvm, math};
use StaticSingleAssignment;

use super::{Cast, LlvmConst, Lowering, LlvmTypes, rename_flags, unroll};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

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

impl Pass for MathToLlvm {
    fn name(&self) -> &str {
        "convert-math-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

fn register(t: &mut RuleTable, ty: LlvmTypes) {
    t.add(IsNaN(ty)).add(IsFinite(ty));
    t.add(AbsF(ty)).add(AbsI(ty)).add(Ceil(ty)).add(CopySign(ty)).add(Cos(ty)).add(Cosh(ty)).add(Acos(ty));
    t.add(Ctlz(ty)).add(Cttz(ty)).add(CtPop(ty));
    t.add(Exp2(ty)).add(ExpM1(ty)).add(Exp(ty)).add(FPowI(ty)).add(Floor(ty)).add(Fma(ty)).add(ConstrainedFma(ty));
    t.add(Log10(ty)).add(Log2(ty)).add(Log(ty)).add(PowF(ty)).add(RoundEven(ty)).add(Round(ty)).add(Rsqrt(ty));
    t.add(Sincos(ty)).add(Sin(ty)).add(Sinh(ty)).add(Asin(ty)).add(Sqrt(ty)).add(Trunc(ty));
    t.add(Tan(ty)).add(Tanh(ty)).add(Atan(ty)).add(Atan2(ty));
}

/// 标量、0 维（转成 `vector<1xT>`）或一维向量
fn direct(ty: Ty) -> bool {
    match ty {
        TypeData::Shaped(_) => Shaped::vector(ty).is_ok_and(|v| v.rank().is_some_and(|n| n <= 1)),
        _ => true,
    }
}

fn fm(a: &Option<Attr>) -> Option<Attr> {
    rename_flags(a, "llvm.fastmath")
}

fn i1(v: bool) -> Attr {
    AttrData::Bool(v)
}

/// 操作数转好类型，连同结果类型；不能直接表示时为 `None`
fn args<const N: usize>(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, vs: [ValueId; N], result: Ty, op: OpId) -> Option<([ValueId; N], Ty)> {
    if !direct(result) {
        return None;
    }
    Some((vs.map(|v| Cast::operand(rw, t, v, op)), t.convert(result)))
}

struct AbsF(LlvmTypes);
impl<'a> Rule<'a> for AbsF {
    type Root = math::AbsF;
    fn rewrite(&self, r: &math::AbsF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FAbsOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct AbsI(LlvmTypes);
impl<'a> Rule<'a> for AbsI {
    type Root = math::AbsIOp;
    fn rewrite(&self, r: &math::AbsIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::AbsOp { in_, is_int_min_poison: i1(false), res: h_res, ..Default::default() })
    }
}

struct Ceil(LlvmTypes);
impl<'a> Rule<'a> for Ceil {
    type Root = math::CeilOp;
    fn rewrite(&self, r: &math::CeilOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FCeilOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct CopySign(LlvmTypes);
impl<'a> Rule<'a> for CopySign {
    type Root = math::CopySignOp;
    fn rewrite(&self, r: &math::CopySignOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([a, b], res)) = args(rw, &self.0, [r.lhs, r.rhs], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::CopySignOp { a, b, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Cos(LlvmTypes);
impl<'a> Rule<'a> for Cos {
    type Root = math::CosOp;
    fn rewrite(&self, r: &math::CosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::CosOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Sin(LlvmTypes);
impl<'a> Rule<'a> for Sin {
    type Root = math::SinOp;
    fn rewrite(&self, r: &math::SinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SinOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Ctlz(LlvmTypes);
impl<'a> Rule<'a> for Ctlz {
    type Root = math::CountLeadingZerosOp;
    fn rewrite(&self, r: &math::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::CountLeadingZerosOp { in_, is_zero_poison: i1(false), res: h_res, ..Default::default() })
    }
}

struct Cttz(LlvmTypes);
impl<'a> Rule<'a> for Cttz {
    type Root = math::CountTrailingZerosOp;
    fn rewrite(&self, r: &math::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::CountTrailingZerosOp { in_, is_zero_poison: i1(false), res: h_res, ..Default::default() })
    }
}

struct CtPop(LlvmTypes);
impl<'a> Rule<'a> for CtPop {
    type Root = math::CtPopOp;
    fn rewrite(&self, r: &math::CtPopOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::CtPopOp { in_, res: h_res, ..Default::default() })
    }
}

struct Exp(LlvmTypes);
impl<'a> Rule<'a> for Exp {
    type Root = math::ExpOp;
    fn rewrite(&self, r: &math::ExpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ExpOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Exp2(LlvmTypes);
impl<'a> Rule<'a> for Exp2 {
    type Root = math::Exp2Op;
    fn rewrite(&self, r: &math::Exp2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::Exp2Op { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// expm1(x) = exp(x) - 1
struct ExpM1(LlvmTypes);
impl<'a> Rule<'a> for ExpM1 {
    type Root = math::ExpM1Op;
    fn rewrite(&self, r: &math::ExpM1Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        // 先建常量再算（同 MLIR `ExpM1OpLowering` 的建立顺序）
        let one = LlvmConst::new(rw, op).float(&res, "1.000000e+00");
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        let e = Cast::make(rw, op, &llvm::ExpOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FSubOp { lhs: e, rhs: one, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Floor(LlvmTypes);
impl<'a> Rule<'a> for Floor {
    type Root = math::FloorOp;
    fn rewrite(&self, r: &math::FloorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FFloorOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// math.fma → llvm.intr.fma（只转缺省舍入）
struct Fma(LlvmTypes);
impl<'a> Rule<'a> for Fma {
    type Root = math::FmaOp;
    fn rewrite(&self, r: &math::FmaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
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
        let Some(([a, b, c], res)) = args(rw, &self.0, [r.a, r.b, r.c], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FMAOp { a, b, c, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Log(LlvmTypes);
impl<'a> Rule<'a> for Log {
    type Root = math::LogOp;
    fn rewrite(&self, r: &math::LogOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::LogOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Log10(LlvmTypes);
impl<'a> Rule<'a> for Log10 {
    type Root = math::Log10Op;
    fn rewrite(&self, r: &math::Log10Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::Log10Op { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Log2(LlvmTypes);
impl<'a> Rule<'a> for Log2 {
    type Root = math::Log2Op;
    fn rewrite(&self, r: &math::Log2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::Log2Op { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// log1p(x) = log(1 + x)
struct Log1p(LlvmTypes);
impl<'a> Rule<'a> for Log1p {
    type Root = math::Log1pOp;
    fn rewrite(&self, r: &math::Log1pOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([x], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let one = LlvmConst::new(rw, op).float(&res, "1.000000e+00");
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        let s = Cast::make(rw, op, &llvm::FAddOp { lhs: one, rhs: x, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::LogOp { in_: s, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct PowF(LlvmTypes);
impl<'a> Rule<'a> for PowF {
    type Root = math::PowFOp;
    fn rewrite(&self, r: &math::PowFOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([a, b], res)) = args(rw, &self.0, [r.lhs, r.rhs], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::PowOp { a, b, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct FPowI(LlvmTypes);
impl<'a> Rule<'a> for FPowI {
    type Root = math::FPowIOp;
    fn rewrite(&self, r: &math::FPowIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([val, power], res)) = args(rw, &self.0, [r.lhs, r.rhs], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::PowIOp { val, power, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Round(LlvmTypes);
impl<'a> Rule<'a> for Round {
    type Root = math::RoundOp;
    fn rewrite(&self, r: &math::RoundOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::RoundOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct RoundEven(LlvmTypes);
impl<'a> Rule<'a> for RoundEven {
    type Root = math::RoundEvenOp;
    fn rewrite(&self, r: &math::RoundEvenOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::RoundEvenOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Sqrt(LlvmTypes);
impl<'a> Rule<'a> for Sqrt {
    type Root = math::SqrtOp;
    fn rewrite(&self, r: &math::SqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SqrtOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// rsqrt(x) = 1 / sqrt(x)
struct Rsqrt(LlvmTypes);
impl<'a> Rule<'a> for Rsqrt {
    type Root = math::RsqrtOp;
    fn rewrite(&self, r: &math::RsqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        // 先建常量再算（同 MLIR `RsqrtOpLowering` 的建立顺序）
        let one = LlvmConst::new(rw, op).float(&res, "1.000000e+00");
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        let s = Cast::make(rw, op, &llvm::SqrtOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FDivOp { lhs: one, rhs: s, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Trunc(LlvmTypes);
impl<'a> Rule<'a> for Trunc {
    type Root = math::TruncOp;
    fn rewrite(&self, r: &math::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::FTruncOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// MLIR `llvm::FPClassTest`：`fcNan` = 0x3，`fcFinite` = 0x1f8
///
/// `llvm.intr.is.fpclass` 的类别位：signaling NaN 1、quiet NaN 2、−inf 4、−normal 8、−subnormal 16、−0 32、
/// +0 64、+subnormal 128、+normal 256、+inf 512
fn fpclass(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, x: ValueId, result: Ty, bits: u32, op: OpId) -> bool {
    let Some(([in_], res)) = args(rw, t, [x], result, op) else { return false };
    let bit = Attribute::of_int(bits as i128, Ty::I32);
    let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
    Cast::replace_with(rw, op, &llvm::IsFPClass { in_, bit, res: h_res, ..Default::default() })
}

struct IsNaN(LlvmTypes);
impl<'a> Rule<'a> for IsNaN {
    type Root = math::IsNaNOp;
    fn rewrite(&self, r: &math::IsNaNOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        fpclass(rw, &self.0, r.operand, &result, 0x3, op)
    }
}


struct IsFinite(LlvmTypes);
impl<'a> Rule<'a> for IsFinite {
    type Root = math::IsFiniteOp;
    fn rewrite(&self, r: &math::IsFiniteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        fpclass(rw, &self.0, r.operand, &result, 0x1f8, op)
    }
}

struct Cosh(LlvmTypes);
impl<'a> Rule<'a> for Cosh {
    type Root = math::CoshOp;
    fn rewrite(&self, r: &math::CoshOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::CoshOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Acos(LlvmTypes);
impl<'a> Rule<'a> for Acos {
    type Root = math::AcosOp;
    fn rewrite(&self, r: &math::AcosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ACosOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Sinh(LlvmTypes);
impl<'a> Rule<'a> for Sinh {
    type Root = math::SinhOp;
    fn rewrite(&self, r: &math::SinhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SinhOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Asin(LlvmTypes);
impl<'a> Rule<'a> for Asin {
    type Root = math::AsinOp;
    fn rewrite(&self, r: &math::AsinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ASinOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Tan(LlvmTypes);
impl<'a> Rule<'a> for Tan {
    type Root = math::TanOp;
    fn rewrite(&self, r: &math::TanOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::TanOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Tanh(LlvmTypes);
impl<'a> Rule<'a> for Tanh {
    type Root = math::TanhOp;
    fn rewrite(&self, r: &math::TanhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::TanhOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Atan(LlvmTypes);
impl<'a> Rule<'a> for Atan {
    type Root = math::AtanOp;
    fn rewrite(&self, r: &math::AtanOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ATanOp { in_, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

struct Atan2(LlvmTypes);
impl<'a> Rule<'a> for Atan2 {
    type Root = math::Atan2Op;
    fn rewrite(&self, r: &math::Atan2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([a, b], res)) = args(rw, &self.0, [r.lhs, r.rhs], &result, op) else { return false };
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ATan2Op { a, b, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() })
    }
}

/// 带舍入模式的 math.fma → llvm.intr.experimental.constrained.fma（不带 fastmath，异常行为 `ignore`）
struct ConstrainedFma(LlvmTypes);
impl<'a> Rule<'a> for ConstrainedFma {
    type Root = math::FmaOp;
    fn rewrite(&self, r: &math::FmaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let Some(mode) = r.roundingmode else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(([arg_0, arg_1, arg_2], res)) = args(rw, &self.0, [r.a, r.b, r.c], &result, op) else { return false };
        let roundingmode = super::arith_to_llvm::llvm_rounding(mode);
        let fp_exception_behavior = llvm::FPExceptionBehavior::Ignore;
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ConstrainedFMAIntr { arg_0, arg_1, arg_2, roundingmode, fp_exception_behavior, res: h_res, ..Default::default() })
    }
}

/// math.sincos → llvm.intr.sincos（结果 `struct<(T, T)>`）+ 两个 extractvalue
struct Sincos(LlvmTypes);
impl<'a> Rule<'a> for Sincos {
    type Root = math::SincosOp;
    fn rewrite(&self, r: &math::SincosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if LlvmTypes::unsupported_fp(rw, op) {
            return false;
        }
        if unroll(rw, &self.0, op) {
            return true;
        }
        let sin_ty = rw.ssa().cfg().interners().legacy_type(r.sin).clone();
        let Some(([val], ty)) = args(rw, &self.0, [r.operand], &sin_ty, op) else { return false };
        let res = super::arith_to_llvm::llvm_struct(&[ty.clone(), ty.clone()]);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        let s = Cast::make(rw, op, &llvm::SincosOp { val, fastmath_flags: fm(&r.fastmath), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&ty);
        let sin = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: super::positions(&[0]), res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&ty);
        let cos = Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: super::positions(&[1]), res: h_res, ..Default::default() });
        Cast::replace(rw, op, &[sin, cos]);
        true
    }
}
