//! `MathToLlvm`：math 方言 → llvm intrinsic（对应 MLIR 的 `-convert-math-to-llvm`）。
//!
//! 一对一：`absf` `absi` `ceil` `copysign` `cos` `sin` `ctlz` `cttz` `ctpop` `exp` `exp2` `floor` `fma` `log` `log10`
//! `log2` `powf` `fpowi` `round` `roundeven` `sqrt` `trunc` → 同义的 `llvm.intr.*`；
//! 展开：`expm1` = `exp(x) - 1`，`log1p` = `log(1 + x)`，`rsqrt` = `1 / sqrt(x)`，`isnan` / `isinf` / `isfinite` /
//! `isnormal` → `llvm.intr.is.fpclass`。
//! 标量与一维向量直接转。其余 math op（三角反函数、双曲、`erf`、`cbrt` 等）不在这里转，留给 [`super::MathToLibm`]，
//! 所以这一步不因剩下 math op 报错。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use mlircontext::{Attribute, OpId, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{llvm, math};
use mlirformat::{Exec, SsaCfg};

use super::{Cast, Lowering, LlvmTypes, rename_flags};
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
        let mut rules = RuleTable::new();
        register(&mut rules, types);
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

fn register(t: &mut RuleTable, ty: LlvmTypes) {
    t.add(AbsF(ty)).add(AbsI(ty)).add(Ceil(ty)).add(CopySign(ty)).add(Cos(ty)).add(Sin(ty));
    t.add(Ctlz(ty)).add(Cttz(ty)).add(CtPop(ty));
    t.add(Exp(ty)).add(Exp2(ty)).add(ExpM1(ty)).add(Floor(ty)).add(Fma(ty));
    t.add(Log(ty)).add(Log10(ty)).add(Log2(ty)).add(Log1p(ty));
    t.add(PowF(ty)).add(FPowI(ty)).add(Round(ty)).add(RoundEven(ty)).add(Sqrt(ty)).add(Rsqrt(ty)).add(Trunc(ty));
    t.add(IsNaN(ty)).add(IsInf(ty)).add(IsFinite(ty)).add(IsNormal(ty));
}

/// 标量或一维向量
fn direct(ty: &Type<'_>) -> bool {
    match ty {
        Type::Shaped(s) => s.kind == ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| d.len() == 1),
        _ => true,
    }
}

fn fm(a: &Option<Attribute<'_>>) -> Option<Attribute<'static>> {
    rename_flags(a, "llvm.fastmath")
}

fn i1(v: bool) -> Attribute<'static> {
    Attribute::Int { lit: Str::from(if v { "true" } else { "false" }), ty: Some(Type::I1) }
}

/// 操作数转好类型，连同结果类型；不能直接表示时为 `None`
fn args<const N: usize>(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, vs: [ValueId; N], result: &Type<'_>, op: OpId) -> Option<([ValueId; N], Type<'static>)> {
    if !direct(result) {
        return None;
    }
    Some((vs.map(|v| Cast::operand(rw, t, v, op)), t.convert(result)))
}

/// 与结果同形的浮点常量 `v`（标量或 splat 向量）
fn float_const(rw: &mut Rewriter<'_, '_>, ty: &Type<'static>, v: &str, op: OpId) -> ValueId {
    let value = match ty {
        Type::Shaped(_) => Attribute::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<{v}>")), ty: Some(ty.clone()) },
        _ => Attribute::Float { lit: Str::from(alloc::string::String::from(v)), ty: Some(ty.clone()) },
    };
    Cast::make(rw, op, &llvm::ConstantOp { value, res: ty.clone(), ..Default::default() })
}

struct AbsF(LlvmTypes);
impl<'a> Rule<'a> for AbsF {
    type Root = math::AbsF;
    fn rewrite(&self, r: &math::AbsF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FAbsOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct AbsI(LlvmTypes);
impl<'a> Rule<'a> for AbsI {
    type Root = math::AbsIOp;
    fn rewrite(&self, r: &math::AbsIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::AbsOp { in_, is_int_min_poison: i1(false), res, ..Default::default() })
    }
}

struct Ceil(LlvmTypes);
impl<'a> Rule<'a> for Ceil {
    type Root = math::CeilOp;
    fn rewrite(&self, r: &math::CeilOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FCeilOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct CopySign(LlvmTypes);
impl<'a> Rule<'a> for CopySign {
    type Root = math::CopySignOp;
    fn rewrite(&self, r: &math::CopySignOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([a, b], res)) = args(rw, &self.0, [r.lhs, r.rhs], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::CopySignOp { a, b, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Cos(LlvmTypes);
impl<'a> Rule<'a> for Cos {
    type Root = math::CosOp;
    fn rewrite(&self, r: &math::CosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::CosOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Sin(LlvmTypes);
impl<'a> Rule<'a> for Sin {
    type Root = math::SinOp;
    fn rewrite(&self, r: &math::SinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SinOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Ctlz(LlvmTypes);
impl<'a> Rule<'a> for Ctlz {
    type Root = math::CountLeadingZerosOp;
    fn rewrite(&self, r: &math::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::CountLeadingZerosOp { in_, is_zero_poison: i1(false), res, ..Default::default() })
    }
}

struct Cttz(LlvmTypes);
impl<'a> Rule<'a> for Cttz {
    type Root = math::CountTrailingZerosOp;
    fn rewrite(&self, r: &math::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::CountTrailingZerosOp { in_, is_zero_poison: i1(false), res, ..Default::default() })
    }
}

struct CtPop(LlvmTypes);
impl<'a> Rule<'a> for CtPop {
    type Root = math::CtPopOp;
    fn rewrite(&self, r: &math::CtPopOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::CtPopOp { in_, res, ..Default::default() })
    }
}

struct Exp(LlvmTypes);
impl<'a> Rule<'a> for Exp {
    type Root = math::ExpOp;
    fn rewrite(&self, r: &math::ExpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::ExpOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Exp2(LlvmTypes);
impl<'a> Rule<'a> for Exp2 {
    type Root = math::Exp2Op;
    fn rewrite(&self, r: &math::Exp2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::Exp2Op { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

/// expm1(x) = exp(x) - 1
struct ExpM1(LlvmTypes);
impl<'a> Rule<'a> for ExpM1 {
    type Root = math::ExpM1Op;
    fn rewrite(&self, r: &math::ExpM1Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        let e = Cast::make(rw, op, &llvm::ExpOp { in_, fastmath_flags: fm(&r.fastmath), res: res.clone(), ..Default::default() });
        let one = float_const(rw, &res, "1.0", op);
        Cast::replace_with(rw, op, &llvm::FSubOp { lhs: e, rhs: one, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Floor(LlvmTypes);
impl<'a> Rule<'a> for Floor {
    type Root = math::FloorOp;
    fn rewrite(&self, r: &math::FloorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FFloorOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

/// math.fma → llvm.intr.fma（只转缺省舍入）
struct Fma(LlvmTypes);
impl<'a> Rule<'a> for Fma {
    type Root = math::FmaOp;
    fn rewrite(&self, r: &math::FmaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let Some(([a, b, c], res)) = args(rw, &self.0, [r.a, r.b, r.c], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FMAOp { a, b, c, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Log(LlvmTypes);
impl<'a> Rule<'a> for Log {
    type Root = math::LogOp;
    fn rewrite(&self, r: &math::LogOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::LogOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Log10(LlvmTypes);
impl<'a> Rule<'a> for Log10 {
    type Root = math::Log10Op;
    fn rewrite(&self, r: &math::Log10Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::Log10Op { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Log2(LlvmTypes);
impl<'a> Rule<'a> for Log2 {
    type Root = math::Log2Op;
    fn rewrite(&self, r: &math::Log2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::Log2Op { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

/// log1p(x) = log(1 + x)
struct Log1p(LlvmTypes);
impl<'a> Rule<'a> for Log1p {
    type Root = math::Log1pOp;
    fn rewrite(&self, r: &math::Log1pOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([x], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        let one = float_const(rw, &res, "1.0", op);
        let s = Cast::make(rw, op, &llvm::FAddOp { lhs: one, rhs: x, fastmath_flags: fm(&r.fastmath), res: res.clone(), ..Default::default() });
        Cast::replace_with(rw, op, &llvm::LogOp { in_: s, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct PowF(LlvmTypes);
impl<'a> Rule<'a> for PowF {
    type Root = math::PowFOp;
    fn rewrite(&self, r: &math::PowFOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([a, b], res)) = args(rw, &self.0, [r.lhs, r.rhs], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::PowOp { a, b, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct FPowI(LlvmTypes);
impl<'a> Rule<'a> for FPowI {
    type Root = math::FPowIOp;
    fn rewrite(&self, r: &math::FPowIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([val, power], res)) = args(rw, &self.0, [r.lhs, r.rhs], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::PowIOp { val, power, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Round(LlvmTypes);
impl<'a> Rule<'a> for Round {
    type Root = math::RoundOp;
    fn rewrite(&self, r: &math::RoundOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::RoundOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct RoundEven(LlvmTypes);
impl<'a> Rule<'a> for RoundEven {
    type Root = math::RoundEvenOp;
    fn rewrite(&self, r: &math::RoundEvenOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::RoundEvenOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Sqrt(LlvmTypes);
impl<'a> Rule<'a> for Sqrt {
    type Root = math::SqrtOp;
    fn rewrite(&self, r: &math::SqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::SqrtOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

/// rsqrt(x) = 1 / sqrt(x)
struct Rsqrt(LlvmTypes);
impl<'a> Rule<'a> for Rsqrt {
    type Root = math::RsqrtOp;
    fn rewrite(&self, r: &math::RsqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        let s = Cast::make(rw, op, &llvm::SqrtOp { in_, fastmath_flags: fm(&r.fastmath), res: res.clone(), ..Default::default() });
        let one = float_const(rw, &res, "1.0", op);
        Cast::replace_with(rw, op, &llvm::FDivOp { lhs: one, rhs: s, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

struct Trunc(LlvmTypes);
impl<'a> Rule<'a> for Trunc {
    type Root = math::TruncOp;
    fn rewrite(&self, r: &math::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(([in_], res)) = args(rw, &self.0, [r.operand], &r.result, op) else { return false };
        Cast::replace_with(rw, op, &llvm::FTruncOp { in_, fastmath_flags: fm(&r.fastmath), res, ..Default::default() })
    }
}

/// `llvm.intr.is.fpclass` 的类别位：signaling NaN 1、quiet NaN 2、−inf 4、−normal 8、−subnormal 16、−0 32、
/// +0 64、+subnormal 128、+normal 256、+inf 512
fn fpclass(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, x: ValueId, result: &Type<'_>, bits: u32, op: OpId) -> bool {
    let Some(([in_], res)) = args(rw, t, [x], result, op) else { return false };
    let bit = Attribute::Int { lit: Str::from(alloc::format!("{bits}")), ty: Some(Type::int(32)) };
    Cast::replace_with(rw, op, &llvm::IsFPClass { in_, bit, res, ..Default::default() })
}

struct IsNaN(LlvmTypes);
impl<'a> Rule<'a> for IsNaN {
    type Root = math::IsNaNOp;
    fn rewrite(&self, r: &math::IsNaNOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fpclass(rw, &self.0, r.operand, &r.result, 0x3, op)
    }
}

struct IsInf(LlvmTypes);
impl<'a> Rule<'a> for IsInf {
    type Root = math::IsInfOp;
    fn rewrite(&self, r: &math::IsInfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fpclass(rw, &self.0, r.operand, &r.result, 0x204, op)
    }
}

struct IsFinite(LlvmTypes);
impl<'a> Rule<'a> for IsFinite {
    type Root = math::IsFiniteOp;
    fn rewrite(&self, r: &math::IsFiniteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fpclass(rw, &self.0, r.operand, &r.result, 0x1f8, op)
    }
}

struct IsNormal(LlvmTypes);
impl<'a> Rule<'a> for IsNormal {
    type Root = math::IsNormalOp;
    fn rewrite(&self, r: &math::IsNormalOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fpclass(rw, &self.0, r.operand, &r.result, 0x108, op)
    }
}
