//! `convert-math-to-spirv` (upstream `MathToSPIRV.cpp`): math's ops as the GL or OpenCL extended
//! ops as the target is a shader's or a kernel's (upstream picks the one its conversion target
//! allows), the ones neither has (copysign, ctlz / cttz, expm1, log1p, log10, powf, fpowi, round,
//! sincos) composed of SPIR-V ops; types by the SPIR-V type converter of the op's target
//! environment

use alloc::vec::Vec;
use mlircontext::{ApFloat, ApInt, Attribute, Const, Contains, Error, OpId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::{builtin, math, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvDefaults, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, constant_value, Pattern, Rewriter, Rewrites, Selection};

/// The ops the patterns look at or make
pub(crate) trait MathSpirvRegistry<'a>:
    mlirformat::Registry<'a> + Rewrites<'a> + mlirformat::Embed<math::MathDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<math::CopySignOp<'a>> + Contains<math::AbsIOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::AcosOp<'a>> + Contains<math::AcoshOp<'a>> + Contains<math::AsinhOp<'a>> + Contains<math::AsinOp<'a>> + Contains<math::AtanOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::CbrtOp<'a>> + Contains<math::AtanhOp<'a>> + Contains<math::CeilOp<'a>> + Contains<math::ClampFOp<'a>> + Contains<math::CoshOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::CountLeadingZerosOp<'a>> + Contains<math::CtPopOp<'a>> + Contains<math::ErfOp<'a>> + Contains<math::ErfcOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::CountTrailingZerosOp<'a>> + Contains<math::ExpM1Op<'a>> + Contains<math::FloorOp<'a>> + Contains<math::FmaOp<'a>> + Contains<math::IsFiniteOp<'a>> + Contains<math::IsInfOp<'a>> + Contains<math::IsNormalOp<'a>> + Contains<math::LogOp<'a>> + Contains<math::Log10Op<'a>> + Contains<math::Exp2Op<'a>> + Contains<math::Log2Op<'a>> + Contains<math::PowFOp<'a>> + Contains<math::FPowIOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::IsNaNOp<'a>> + Contains<math::SinhOp<'a>> + Contains<math::RsqrtOp<'a>> + Contains<math::TanOp<'a>> + Contains<math::Log1pOp<'a>> + Contains<math::TruncOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::RoundOp<'a>> + Contains<math::SincosOp<'a>> + Contains<math::TanhOp<'a>>
    + Contains<spirv::GLFAbsOp<'a>> + Contains<spirv::CLFAbsOp<'a>> + Contains<spirv::GLSAbsOp<'a>> + Contains<spirv::CLSAbsOp<'a>> + Contains<spirv::GLAtanOp<'a>> + Contains<spirv::CLAtanOp<'a>> + Contains<spirv::GLAtan2Op<'a>> + Contains<spirv::CLAtan2Op<'a>> + Contains<spirv::CLCbrtOp<'a>> + Contains<spirv::GLCeilOp<'a>> + Contains<spirv::CLCeilOp<'a>> + Contains<spirv::GLFClampOp<'a>> + Contains<spirv::GLCosOp<'a>> + Contains<spirv::CLCosOp<'a>> + Contains<spirv::CLErfOp<'a>> + Contains<spirv::CLErfcOp<'a>> + Contains<spirv::GLExpOp<'a>> + Contains<spirv::CLExpOp<'a>> + Contains<spirv::GLExp2Op<'a>> + Contains<spirv::CLExp2Op<'a>> + Contains<spirv::GLFloorOp<'a>> + Contains<spirv::CLFloorOp<'a>> + Contains<spirv::GLFmaOp<'a>> + Contains<spirv::CLFmaOp<'a>> + Contains<spirv::GLLogOp<'a>> + Contains<spirv::CLLogOp<'a>> + Contains<spirv::GLLog2Op<'a>> + Contains<spirv::CLLog2Op<'a>> + Contains<spirv::GLRoundEvenOp<'a>> + Contains<spirv::CLRintOp<'a>> + Contains<spirv::GLInverseSqrtOp<'a>> + Contains<spirv::CLRsqrtOp<'a>> + Contains<spirv::GLSinOp<'a>> + Contains<spirv::CLSinOp<'a>> + Contains<spirv::GLSqrtOp<'a>> + Contains<spirv::CLSqrtOp<'a>> + Contains<spirv::GLTanhOp<'a>> + Contains<spirv::CLTanhOp<'a>> + Contains<spirv::GLTanOp<'a>> + Contains<spirv::CLTanOp<'a>> + Contains<spirv::GLTruncOp<'a>> + Contains<spirv::CLTruncOp<'a>> + Contains<spirv::GLAsinOp<'a>> + Contains<spirv::CLAsinOp<'a>> + Contains<spirv::GLAcosOp<'a>> + Contains<spirv::CLAcosOp<'a>> + Contains<spirv::GLSinhOp<'a>> + Contains<spirv::CLSinhOp<'a>> + Contains<spirv::GLCoshOp<'a>> + Contains<spirv::CLCoshOp<'a>> + Contains<spirv::GLAsinhOp<'a>> + Contains<spirv::CLAsinhOp<'a>> + Contains<spirv::GLAcoshOp<'a>> + Contains<spirv::CLAcoshOp<'a>> + Contains<spirv::GLAtanhOp<'a>> + Contains<spirv::CLAtanhOp<'a>> + Contains<spirv::BitCountOp<'a>> + Contains<spirv::IsInfOp<'a>> + Contains<spirv::IsNanOp<'a>> + Contains<spirv::IsFiniteOp<'a>> + Contains<spirv::IsNormalOp<'a>> + Contains<spirv::CLClzOp<'a>> + Contains<spirv::CLLog10Op<'a>> + Contains<spirv::CLPowOp<'a>> + Contains<spirv::CLPownOp<'a>> + Contains<spirv::CLRoundOp<'a>> + Contains<spirv::GLFindUMsbOp<'a>> + Contains<spirv::GLFindILsbOp<'a>> + Contains<spirv::GLPowOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::ULessThanEqualOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::FOrdLessThanOp<'a>> + Contains<spirv::FOrdGreaterThanEqualOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::ConvertSToFOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::SelectOp<'a>>
{
}

impl<'a, O> MathSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Rewrites<'a> + mlirformat::Embed<math::MathDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<math::CopySignOp<'a>> + Contains<math::AbsIOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::AcosOp<'a>> + Contains<math::AcoshOp<'a>> + Contains<math::AsinhOp<'a>> + Contains<math::AsinOp<'a>> + Contains<math::AtanOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::CbrtOp<'a>> + Contains<math::AtanhOp<'a>> + Contains<math::CeilOp<'a>> + Contains<math::ClampFOp<'a>> + Contains<math::CoshOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::CountLeadingZerosOp<'a>> + Contains<math::CtPopOp<'a>> + Contains<math::ErfOp<'a>> + Contains<math::ErfcOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::CountTrailingZerosOp<'a>> + Contains<math::ExpM1Op<'a>> + Contains<math::FloorOp<'a>> + Contains<math::FmaOp<'a>> + Contains<math::IsFiniteOp<'a>> + Contains<math::IsInfOp<'a>> + Contains<math::IsNormalOp<'a>> + Contains<math::LogOp<'a>> + Contains<math::Log10Op<'a>> + Contains<math::Exp2Op<'a>> + Contains<math::Log2Op<'a>> + Contains<math::PowFOp<'a>> + Contains<math::FPowIOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::IsNaNOp<'a>> + Contains<math::SinhOp<'a>> + Contains<math::RsqrtOp<'a>> + Contains<math::TanOp<'a>> + Contains<math::Log1pOp<'a>> + Contains<math::TruncOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::RoundOp<'a>> + Contains<math::SincosOp<'a>> + Contains<math::TanhOp<'a>>
        + Contains<spirv::GLFAbsOp<'a>> + Contains<spirv::CLFAbsOp<'a>> + Contains<spirv::GLSAbsOp<'a>> + Contains<spirv::CLSAbsOp<'a>> + Contains<spirv::GLAtanOp<'a>> + Contains<spirv::CLAtanOp<'a>> + Contains<spirv::GLAtan2Op<'a>> + Contains<spirv::CLAtan2Op<'a>> + Contains<spirv::CLCbrtOp<'a>> + Contains<spirv::GLCeilOp<'a>> + Contains<spirv::CLCeilOp<'a>> + Contains<spirv::GLFClampOp<'a>> + Contains<spirv::GLCosOp<'a>> + Contains<spirv::CLCosOp<'a>> + Contains<spirv::CLErfOp<'a>> + Contains<spirv::CLErfcOp<'a>> + Contains<spirv::GLExpOp<'a>> + Contains<spirv::CLExpOp<'a>> + Contains<spirv::GLExp2Op<'a>> + Contains<spirv::CLExp2Op<'a>> + Contains<spirv::GLFloorOp<'a>> + Contains<spirv::CLFloorOp<'a>> + Contains<spirv::GLFmaOp<'a>> + Contains<spirv::CLFmaOp<'a>> + Contains<spirv::GLLogOp<'a>> + Contains<spirv::CLLogOp<'a>> + Contains<spirv::GLLog2Op<'a>> + Contains<spirv::CLLog2Op<'a>> + Contains<spirv::GLRoundEvenOp<'a>> + Contains<spirv::CLRintOp<'a>> + Contains<spirv::GLInverseSqrtOp<'a>> + Contains<spirv::CLRsqrtOp<'a>> + Contains<spirv::GLSinOp<'a>> + Contains<spirv::CLSinOp<'a>> + Contains<spirv::GLSqrtOp<'a>> + Contains<spirv::CLSqrtOp<'a>> + Contains<spirv::GLTanhOp<'a>> + Contains<spirv::CLTanhOp<'a>> + Contains<spirv::GLTanOp<'a>> + Contains<spirv::CLTanOp<'a>> + Contains<spirv::GLTruncOp<'a>> + Contains<spirv::CLTruncOp<'a>> + Contains<spirv::GLAsinOp<'a>> + Contains<spirv::CLAsinOp<'a>> + Contains<spirv::GLAcosOp<'a>> + Contains<spirv::CLAcosOp<'a>> + Contains<spirv::GLSinhOp<'a>> + Contains<spirv::CLSinhOp<'a>> + Contains<spirv::GLCoshOp<'a>> + Contains<spirv::CLCoshOp<'a>> + Contains<spirv::GLAsinhOp<'a>> + Contains<spirv::CLAsinhOp<'a>> + Contains<spirv::GLAcoshOp<'a>> + Contains<spirv::CLAcoshOp<'a>> + Contains<spirv::GLAtanhOp<'a>> + Contains<spirv::CLAtanhOp<'a>> + Contains<spirv::BitCountOp<'a>> + Contains<spirv::IsInfOp<'a>> + Contains<spirv::IsNanOp<'a>> + Contains<spirv::IsFiniteOp<'a>> + Contains<spirv::IsNormalOp<'a>> + Contains<spirv::CLClzOp<'a>> + Contains<spirv::CLLog10Op<'a>> + Contains<spirv::CLPowOp<'a>> + Contains<spirv::CLPownOp<'a>> + Contains<spirv::CLRoundOp<'a>> + Contains<spirv::GLFindUMsbOp<'a>> + Contains<spirv::GLFindILsbOp<'a>> + Contains<spirv::GLPowOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::ULessThanEqualOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::FOrdLessThanOp<'a>> + Contains<spirv::FOrdGreaterThanEqualOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::ConvertSToFOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::SelectOp<'a>>
{
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: MathSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn constant(&mut self, value: Attribute<'a>, constant: Type<'a>) -> ValueId {
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None))
    }

    /// The constant `v` of `t` (a vector's splat): an integer's bits, a float's value
    fn number(&mut self, t: &Type<'a>, v: f64) -> Option<ValueId> {
        let s = match t.element_type() {
            Type::Integer { width: 1, .. } => Scalar::Int(ApInt::new(1, i128::from(v != 0.0))),
            Type::Integer { width, .. } => Scalar::Int(ApInt::new(*width, v as i128)),
            Type::Float(k) => Scalar::Float(ApFloat::from_f64(*k, v)?),
            _ => return None,
        };
        let a: Attribute<'a> = match t {
            Type::Shaped(_) => Const::splat(s, t.clone()).into(),
            _ => Const::scalar(s, t.clone()).into(),
        };
        Some(self.constant(a, t.clone()))
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(condition), self.ty(true_value));
        self.rw.put(spirv::SelectOp::default(), spirv::SelectOp::state(spirv::SelectOpParts { condition, true_value, false_value, condition_ty, result }, Vec::new(), None))
    }

    /// `to` of `ops`, of their first one's type
    fn same(&mut self, to: Sp, ops: &[ValueId]) -> ValueId {
        let t = self.ty(ops[0]);
        self.sp(to, ops, t)
    }

    /// A comparison `to` of `ops`
    fn cmp(&mut self, to: Sp, ops: &[ValueId]) -> ValueId {
        let t = self.ty(ops[0]).i1_like();
        self.sp(to, ops, t)
    }
}
/// A SPIR-V op the lowerings make of operands and a result type
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sp {
    GLFAbs,
    CLFAbs,
    GLSAbs,
    CLSAbs,
    GLAtan,
    CLAtan,
    GLAtan2,
    CLAtan2,
    CLCbrt,
    GLCeil,
    CLCeil,
    GLFClamp,
    GLCos,
    CLCos,
    CLErf,
    CLErfc,
    GLExp,
    CLExp,
    GLExp2,
    CLExp2,
    GLFloor,
    CLFloor,
    GLFma,
    CLFma,
    GLLog,
    CLLog,
    GLLog2,
    CLLog2,
    GLRoundEven,
    CLRint,
    GLInverseSqrt,
    CLRsqrt,
    GLSin,
    CLSin,
    GLSqrt,
    CLSqrt,
    GLTanh,
    CLTanh,
    GLTan,
    CLTan,
    GLTrunc,
    CLTrunc,
    GLAsin,
    CLAsin,
    GLAcos,
    CLAcos,
    GLSinh,
    CLSinh,
    GLCosh,
    CLCosh,
    GLAsinh,
    CLAsinh,
    GLAcosh,
    CLAcosh,
    GLAtanh,
    CLAtanh,
    BitCount,
    IsInf,
    IsNan,
    IsFinite,
    IsNormal,
    CLClz,
    CLLog10,
    CLPow,
    CLPown,
    CLRound,
    GLFindUMsb,
    GLFindILsb,
    GLPow,
    ISub,
    ULessThanEqual,
    IEqual,
    FSub,
    FAdd,
    FMul,
    FNegate,
    FOrdLessThan,
    FOrdGreaterThanEqual,
    LogicalAnd,
    BitwiseAnd,
    BitwiseOr,
    Bitcast,
    ConvertSToF,
    CompositeConstruct,
}

impl<'a, O: MathSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    /// `to` of `ops`, of type `result`
    fn sp(&mut self, to: Sp, ops: &[ValueId], result: Type<'a>) -> ValueId {
        let rw = &mut *self.rw;
        let ty = |rw: &Rewriter<'_, 'a, O>, v: ValueId| rw.ssa().value_type(v).clone();
        match to {
            Sp::GLFAbs => {
                let parts = spirv::GLFAbsOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLFAbsOp::default(), spirv::GLFAbsOp::state(parts, Vec::new(), None))
            }
            Sp::CLFAbs => {
                let parts = spirv::CLFAbsOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLFAbsOp::default(), spirv::CLFAbsOp::state(parts, Vec::new(), None))
            }
            Sp::GLSAbs => {
                let parts = spirv::GLSAbsOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLSAbsOp::default(), spirv::GLSAbsOp::state(parts, Vec::new(), None))
            }
            Sp::CLSAbs => {
                let parts = spirv::CLSAbsOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLSAbsOp::default(), spirv::CLSAbsOp::state(parts, Vec::new(), None))
            }
            Sp::GLAtan => {
                let parts = spirv::GLAtanOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLAtanOp::default(), spirv::GLAtanOp::state(parts, Vec::new(), None))
            }
            Sp::CLAtan => {
                let parts = spirv::CLAtanOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLAtanOp::default(), spirv::CLAtanOp::state(parts, Vec::new(), None))
            }
            Sp::GLAtan2 => {
                let parts = spirv::GLAtan2OpParts { lhs: ops[0], rhs: ops[1], result: result.clone() };
                rw.put(spirv::GLAtan2Op::default(), spirv::GLAtan2Op::state(parts, Vec::new(), None))
            }
            Sp::CLAtan2 => {
                let parts = spirv::CLAtan2OpParts { lhs: ops[0], rhs: ops[1], result: result.clone() };
                rw.put(spirv::CLAtan2Op::default(), spirv::CLAtan2Op::state(parts, Vec::new(), None))
            }
            Sp::CLCbrt => {
                let parts = spirv::CLCbrtOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLCbrtOp::default(), spirv::CLCbrtOp::state(parts, Vec::new(), None))
            }
            Sp::GLCeil => {
                let parts = spirv::GLCeilOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLCeilOp::default(), spirv::GLCeilOp::state(parts, Vec::new(), None))
            }
            Sp::CLCeil => {
                let parts = spirv::CLCeilOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLCeilOp::default(), spirv::CLCeilOp::state(parts, Vec::new(), None))
            }
            Sp::GLFClamp => {
                let parts = spirv::GLFClampOpParts { x: ops[0], y: ops[1], z: ops[2], result: result.clone() };
                rw.put(spirv::GLFClampOp::default(), spirv::GLFClampOp::state(parts, Vec::new(), None))
            }
            Sp::GLCos => {
                let parts = spirv::GLCosOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLCosOp::default(), spirv::GLCosOp::state(parts, Vec::new(), None))
            }
            Sp::CLCos => {
                let parts = spirv::CLCosOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLCosOp::default(), spirv::CLCosOp::state(parts, Vec::new(), None))
            }
            Sp::CLErf => {
                let parts = spirv::CLErfOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLErfOp::default(), spirv::CLErfOp::state(parts, Vec::new(), None))
            }
            Sp::CLErfc => {
                let parts = spirv::CLErfcOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLErfcOp::default(), spirv::CLErfcOp::state(parts, Vec::new(), None))
            }
            Sp::GLExp => {
                let parts = spirv::GLExpOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLExpOp::default(), spirv::GLExpOp::state(parts, Vec::new(), None))
            }
            Sp::CLExp => {
                let parts = spirv::CLExpOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLExpOp::default(), spirv::CLExpOp::state(parts, Vec::new(), None))
            }
            Sp::GLExp2 => {
                let parts = spirv::GLExp2OpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLExp2Op::default(), spirv::GLExp2Op::state(parts, Vec::new(), None))
            }
            Sp::CLExp2 => {
                let parts = spirv::CLExp2OpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLExp2Op::default(), spirv::CLExp2Op::state(parts, Vec::new(), None))
            }
            Sp::GLFloor => {
                let parts = spirv::GLFloorOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLFloorOp::default(), spirv::GLFloorOp::state(parts, Vec::new(), None))
            }
            Sp::CLFloor => {
                let parts = spirv::CLFloorOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLFloorOp::default(), spirv::CLFloorOp::state(parts, Vec::new(), None))
            }
            Sp::GLFma => {
                let parts = spirv::GLFmaOpParts { x: ops[0], y: ops[1], z: ops[2], result: result.clone() };
                rw.put(spirv::GLFmaOp::default(), spirv::GLFmaOp::state(parts, Vec::new(), None))
            }
            Sp::CLFma => {
                let parts = spirv::CLFmaOpParts { x: ops[0], y: ops[1], z: ops[2], result: result.clone() };
                rw.put(spirv::CLFmaOp::default(), spirv::CLFmaOp::state(parts, Vec::new(), None))
            }
            Sp::GLLog => {
                let parts = spirv::GLLogOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLLogOp::default(), spirv::GLLogOp::state(parts, Vec::new(), None))
            }
            Sp::CLLog => {
                let parts = spirv::CLLogOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLLogOp::default(), spirv::CLLogOp::state(parts, Vec::new(), None))
            }
            Sp::GLLog2 => {
                let parts = spirv::GLLog2OpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLLog2Op::default(), spirv::GLLog2Op::state(parts, Vec::new(), None))
            }
            Sp::CLLog2 => {
                let parts = spirv::CLLog2OpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLLog2Op::default(), spirv::CLLog2Op::state(parts, Vec::new(), None))
            }
            Sp::GLRoundEven => {
                let parts = spirv::GLRoundEvenOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLRoundEvenOp::default(), spirv::GLRoundEvenOp::state(parts, Vec::new(), None))
            }
            Sp::CLRint => {
                let parts = spirv::CLRintOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLRintOp::default(), spirv::CLRintOp::state(parts, Vec::new(), None))
            }
            Sp::GLInverseSqrt => {
                let parts = spirv::GLInverseSqrtOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLInverseSqrtOp::default(), spirv::GLInverseSqrtOp::state(parts, Vec::new(), None))
            }
            Sp::CLRsqrt => {
                let parts = spirv::CLRsqrtOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLRsqrtOp::default(), spirv::CLRsqrtOp::state(parts, Vec::new(), None))
            }
            Sp::GLSin => {
                let parts = spirv::GLSinOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLSinOp::default(), spirv::GLSinOp::state(parts, Vec::new(), None))
            }
            Sp::CLSin => {
                let parts = spirv::CLSinOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLSinOp::default(), spirv::CLSinOp::state(parts, Vec::new(), None))
            }
            Sp::GLSqrt => {
                let parts = spirv::GLSqrtOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLSqrtOp::default(), spirv::GLSqrtOp::state(parts, Vec::new(), None))
            }
            Sp::CLSqrt => {
                let parts = spirv::CLSqrtOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLSqrtOp::default(), spirv::CLSqrtOp::state(parts, Vec::new(), None))
            }
            Sp::GLTanh => {
                let parts = spirv::GLTanhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLTanhOp::default(), spirv::GLTanhOp::state(parts, Vec::new(), None))
            }
            Sp::CLTanh => {
                let parts = spirv::CLTanhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLTanhOp::default(), spirv::CLTanhOp::state(parts, Vec::new(), None))
            }
            Sp::GLTan => {
                let parts = spirv::GLTanOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLTanOp::default(), spirv::GLTanOp::state(parts, Vec::new(), None))
            }
            Sp::CLTan => {
                let parts = spirv::CLTanOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLTanOp::default(), spirv::CLTanOp::state(parts, Vec::new(), None))
            }
            Sp::GLTrunc => {
                let parts = spirv::GLTruncOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLTruncOp::default(), spirv::GLTruncOp::state(parts, Vec::new(), None))
            }
            Sp::CLTrunc => {
                let parts = spirv::CLTruncOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLTruncOp::default(), spirv::CLTruncOp::state(parts, Vec::new(), None))
            }
            Sp::GLAsin => {
                let parts = spirv::GLAsinOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLAsinOp::default(), spirv::GLAsinOp::state(parts, Vec::new(), None))
            }
            Sp::CLAsin => {
                let parts = spirv::CLAsinOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLAsinOp::default(), spirv::CLAsinOp::state(parts, Vec::new(), None))
            }
            Sp::GLAcos => {
                let parts = spirv::GLAcosOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLAcosOp::default(), spirv::GLAcosOp::state(parts, Vec::new(), None))
            }
            Sp::CLAcos => {
                let parts = spirv::CLAcosOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLAcosOp::default(), spirv::CLAcosOp::state(parts, Vec::new(), None))
            }
            Sp::GLSinh => {
                let parts = spirv::GLSinhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLSinhOp::default(), spirv::GLSinhOp::state(parts, Vec::new(), None))
            }
            Sp::CLSinh => {
                let parts = spirv::CLSinhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLSinhOp::default(), spirv::CLSinhOp::state(parts, Vec::new(), None))
            }
            Sp::GLCosh => {
                let parts = spirv::GLCoshOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLCoshOp::default(), spirv::GLCoshOp::state(parts, Vec::new(), None))
            }
            Sp::CLCosh => {
                let parts = spirv::CLCoshOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLCoshOp::default(), spirv::CLCoshOp::state(parts, Vec::new(), None))
            }
            Sp::GLAsinh => {
                let parts = spirv::GLAsinhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLAsinhOp::default(), spirv::GLAsinhOp::state(parts, Vec::new(), None))
            }
            Sp::CLAsinh => {
                let parts = spirv::CLAsinhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLAsinhOp::default(), spirv::CLAsinhOp::state(parts, Vec::new(), None))
            }
            Sp::GLAcosh => {
                let parts = spirv::GLAcoshOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLAcoshOp::default(), spirv::GLAcoshOp::state(parts, Vec::new(), None))
            }
            Sp::CLAcosh => {
                let parts = spirv::CLAcoshOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLAcoshOp::default(), spirv::CLAcoshOp::state(parts, Vec::new(), None))
            }
            Sp::GLAtanh => {
                let parts = spirv::GLAtanhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLAtanhOp::default(), spirv::GLAtanhOp::state(parts, Vec::new(), None))
            }
            Sp::CLAtanh => {
                let parts = spirv::CLAtanhOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLAtanhOp::default(), spirv::CLAtanhOp::state(parts, Vec::new(), None))
            }
            Sp::BitCount => {
                let parts = spirv::BitCountOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::BitCountOp::default(), spirv::BitCountOp::state(parts, Vec::new(), None))
            }
            Sp::IsInf => {
                let parts = spirv::IsInfOpParts { operand: ops[0], operand_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::IsInfOp::default(), spirv::IsInfOp::state(parts, Vec::new(), None))
            }
            Sp::IsNan => {
                let parts = spirv::IsNanOpParts { operand: ops[0], operand_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::IsNanOp::default(), spirv::IsNanOp::state(parts, Vec::new(), None))
            }
            Sp::IsFinite => {
                let parts = spirv::IsFiniteOpParts { operand: ops[0], operand_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::IsFiniteOp::default(), spirv::IsFiniteOp::state(parts, Vec::new(), None))
            }
            Sp::IsNormal => {
                let parts = spirv::IsNormalOpParts { operand: ops[0], operand_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::IsNormalOp::default(), spirv::IsNormalOp::state(parts, Vec::new(), None))
            }
            Sp::CLClz => {
                let parts = spirv::CLClzOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLClzOp::default(), spirv::CLClzOp::state(parts, Vec::new(), None))
            }
            Sp::CLLog10 => {
                let parts = spirv::CLLog10OpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLLog10Op::default(), spirv::CLLog10Op::state(parts, Vec::new(), None))
            }
            Sp::CLPow => {
                let parts = spirv::CLPowOpParts { lhs: ops[0], rhs: ops[1], result: result.clone() };
                rw.put(spirv::CLPowOp::default(), spirv::CLPowOp::state(parts, Vec::new(), None))
            }
            Sp::CLPown => {
                let parts = spirv::CLPownOpParts { x: ops[0], y: ops[1], y_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::CLPownOp::default(), spirv::CLPownOp::state(parts, Vec::new(), None))
            }
            Sp::CLRound => {
                let parts = spirv::CLRoundOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::CLRoundOp::default(), spirv::CLRoundOp::state(parts, Vec::new(), None))
            }
            Sp::GLFindUMsb => {
                let parts = spirv::GLFindUMsbOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLFindUMsbOp::default(), spirv::GLFindUMsbOp::state(parts, Vec::new(), None))
            }
            Sp::GLFindILsb => {
                let parts = spirv::GLFindILsbOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::GLFindILsbOp::default(), spirv::GLFindILsbOp::state(parts, Vec::new(), None))
            }
            Sp::GLPow => {
                let parts = spirv::GLPowOpParts { lhs: ops[0], rhs: ops[1], result: result.clone() };
                rw.put(spirv::GLPowOp::default(), spirv::GLPowOp::state(parts, Vec::new(), None))
            }
            Sp::ISub => {
                let parts = spirv::ISubOpParts { operand1: ops[0], operand2: ops[1], result: result.clone() };
                rw.put(spirv::ISubOp::default(), spirv::ISubOp::state(parts, Vec::new(), None))
            }
            Sp::ULessThanEqual => {
                let parts = spirv::ULessThanEqualOpParts { operand1: ops[0], operand2: ops[1], operand1_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::ULessThanEqualOp::default(), spirv::ULessThanEqualOp::state(parts, Vec::new(), None))
            }
            Sp::IEqual => {
                let parts = spirv::IEqualOpParts { operand1: ops[0], operand2: ops[1], operand1_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::IEqualOp::default(), spirv::IEqualOp::state(parts, Vec::new(), None))
            }
            Sp::FSub => {
                let parts = spirv::FSubOpParts { operand1: ops[0], operand2: ops[1], result: result.clone() };
                rw.put(spirv::FSubOp::default(), spirv::FSubOp::state(parts, Vec::new(), None))
            }
            Sp::FAdd => {
                let parts = spirv::FAddOpParts { operand1: ops[0], operand2: ops[1], result: result.clone() };
                rw.put(spirv::FAddOp::default(), spirv::FAddOp::state(parts, Vec::new(), None))
            }
            Sp::FMul => {
                let parts = spirv::FMulOpParts { operand1: ops[0], operand2: ops[1], result: result.clone() };
                rw.put(spirv::FMulOp::default(), spirv::FMulOp::state(parts, Vec::new(), None))
            }
            Sp::FNegate => {
                let parts = spirv::FNegateOpParts { operand: ops[0], result: result.clone() };
                rw.put(spirv::FNegateOp::default(), spirv::FNegateOp::state(parts, Vec::new(), None))
            }
            Sp::FOrdLessThan => {
                let parts = spirv::FOrdLessThanOpParts { operand1: ops[0], operand2: ops[1], operand1_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::FOrdLessThanOp::default(), spirv::FOrdLessThanOp::state(parts, Vec::new(), None))
            }
            Sp::FOrdGreaterThanEqual => {
                let parts = spirv::FOrdGreaterThanEqualOpParts { operand1: ops[0], operand2: ops[1], operand1_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::FOrdGreaterThanEqualOp::default(), spirv::FOrdGreaterThanEqualOp::state(parts, Vec::new(), None))
            }
            Sp::LogicalAnd => {
                let parts = spirv::LogicalAndOpParts { operand1: ops[0], operand2: ops[1], operand1_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::LogicalAndOp::default(), spirv::LogicalAndOp::state(parts, Vec::new(), None))
            }
            Sp::BitwiseAnd => {
                let parts = spirv::BitwiseAndOpParts { operand1: ops[0], operand2: ops[1], result: result.clone() };
                rw.put(spirv::BitwiseAndOp::default(), spirv::BitwiseAndOp::state(parts, Vec::new(), None))
            }
            Sp::BitwiseOr => {
                let parts = spirv::BitwiseOrOpParts { operand1: ops[0], operand2: ops[1], result: result.clone() };
                rw.put(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(parts, Vec::new(), None))
            }
            Sp::Bitcast => {
                let parts = spirv::BitcastOpParts { operand: ops[0], operand_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::BitcastOp::default(), spirv::BitcastOp::state(parts, Vec::new(), None))
            }
            Sp::ConvertSToF => {
                let parts = spirv::ConvertSToFOpParts { operand: ops[0], operand_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::ConvertSToFOp::default(), spirv::ConvertSToFOp::state(parts, Vec::new(), None))
            }
            Sp::CompositeConstruct => {
                let parts = spirv::CompositeConstructOpParts { constituents: ops.to_vec(), constituents_ty: ops.iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(parts, Vec::new(), None))
            }
        }
    }
}

/// The GL and OpenCL ops of math's elementwise ops (upstream's CheckedElementwiseOpPattern lists)
fn elementwise<'a, O: MathSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<(Option<Sp>, Option<Sp>)> {
    if ssa.is::<math::AbsF<'a>>(op) {
        Some((Some(Sp::GLFAbs), Some(Sp::CLFAbs)))
    } else if ssa.is::<math::AbsIOp<'a>>(op) {
        Some((Some(Sp::GLSAbs), Some(Sp::CLSAbs)))
    } else if ssa.is::<math::AtanOp<'a>>(op) {
        Some((Some(Sp::GLAtan), Some(Sp::CLAtan)))
    } else if ssa.is::<math::Atan2Op<'a>>(op) {
        Some((Some(Sp::GLAtan2), Some(Sp::CLAtan2)))
    } else if ssa.is::<math::CbrtOp<'a>>(op) {
        Some((None, Some(Sp::CLCbrt)))
    } else if ssa.is::<math::CeilOp<'a>>(op) {
        Some((Some(Sp::GLCeil), Some(Sp::CLCeil)))
    } else if ssa.is::<math::ClampFOp<'a>>(op) {
        Some((Some(Sp::GLFClamp), None))
    } else if ssa.is::<math::CosOp<'a>>(op) {
        Some((Some(Sp::GLCos), Some(Sp::CLCos)))
    } else if ssa.is::<math::ErfOp<'a>>(op) {
        Some((None, Some(Sp::CLErf)))
    } else if ssa.is::<math::ErfcOp<'a>>(op) {
        Some((None, Some(Sp::CLErfc)))
    } else if ssa.is::<math::ExpOp<'a>>(op) {
        Some((Some(Sp::GLExp), Some(Sp::CLExp)))
    } else if ssa.is::<math::Exp2Op<'a>>(op) {
        Some((Some(Sp::GLExp2), Some(Sp::CLExp2)))
    } else if ssa.is::<math::FloorOp<'a>>(op) {
        Some((Some(Sp::GLFloor), Some(Sp::CLFloor)))
    } else if ssa.is::<math::FmaOp<'a>>(op) {
        Some((Some(Sp::GLFma), Some(Sp::CLFma)))
    } else if ssa.is::<math::LogOp<'a>>(op) {
        Some((Some(Sp::GLLog), Some(Sp::CLLog)))
    } else if ssa.is::<math::Log2Op<'a>>(op) {
        Some((Some(Sp::GLLog2), Some(Sp::CLLog2)))
    } else if ssa.is::<math::RoundEvenOp<'a>>(op) {
        Some((Some(Sp::GLRoundEven), Some(Sp::CLRint)))
    } else if ssa.is::<math::RsqrtOp<'a>>(op) {
        Some((Some(Sp::GLInverseSqrt), Some(Sp::CLRsqrt)))
    } else if ssa.is::<math::SinOp<'a>>(op) {
        Some((Some(Sp::GLSin), Some(Sp::CLSin)))
    } else if ssa.is::<math::SqrtOp<'a>>(op) {
        Some((Some(Sp::GLSqrt), Some(Sp::CLSqrt)))
    } else if ssa.is::<math::TanhOp<'a>>(op) {
        Some((Some(Sp::GLTanh), Some(Sp::CLTanh)))
    } else if ssa.is::<math::TanOp<'a>>(op) {
        Some((Some(Sp::GLTan), Some(Sp::CLTan)))
    } else if ssa.is::<math::TruncOp<'a>>(op) {
        Some((Some(Sp::GLTrunc), Some(Sp::CLTrunc)))
    } else if ssa.is::<math::AsinOp<'a>>(op) {
        Some((Some(Sp::GLAsin), Some(Sp::CLAsin)))
    } else if ssa.is::<math::AcosOp<'a>>(op) {
        Some((Some(Sp::GLAcos), Some(Sp::CLAcos)))
    } else if ssa.is::<math::SinhOp<'a>>(op) {
        Some((Some(Sp::GLSinh), Some(Sp::CLSinh)))
    } else if ssa.is::<math::CoshOp<'a>>(op) {
        Some((Some(Sp::GLCosh), Some(Sp::CLCosh)))
    } else if ssa.is::<math::AsinhOp<'a>>(op) {
        Some((Some(Sp::GLAsinh), Some(Sp::CLAsinh)))
    } else if ssa.is::<math::AcoshOp<'a>>(op) {
        Some((Some(Sp::GLAcosh), Some(Sp::CLAcosh)))
    } else if ssa.is::<math::AtanhOp<'a>>(op) {
        Some((Some(Sp::GLAtanh), Some(Sp::CLAtanh)))
    } else if ssa.is::<math::CtPopOp<'a>>(op) {
        Some((Some(Sp::BitCount), Some(Sp::BitCount)))
    } else if ssa.is::<math::IsInfOp<'a>>(op) {
        Some((Some(Sp::IsInf), Some(Sp::IsInf)))
    } else if ssa.is::<math::IsNaNOp<'a>>(op) {
        Some((Some(Sp::IsNan), Some(Sp::IsNan)))
    } else if ssa.is::<math::IsFiniteOp<'a>>(op) {
        Some((Some(Sp::IsFinite), Some(Sp::IsFinite)))
    } else if ssa.is::<math::IsNormalOp<'a>>(op) {
        Some((Some(Sp::IsNormal), Some(Sp::IsNormal)))
    } else {
        None
    }
}

/// upstream's `isSupportedSourceType`: an integer, index or float, or a 1-D fixed vector of them
fn supported(t: &Type<'_>) -> bool {
    match t {
        Type::Integer { .. } | Type::Index | Type::Float(_) => true,
        Type::Shaped(s) if s.kind == ShapedKind::Vector => matches!(*s.elem, Type::Integer { .. } | Type::Index | Type::Float(_)) && matches!(s.shape.as_deref(), Some([mlircontext::Dim::Static(_)])),
        _ => false,
    }
}

/// The odd-ness of each element of a constant `powf` exponent made only of integers (empty: not
/// such a constant)
fn odd_mask(a: &Attribute<'_>) -> Vec<bool> {
    let Ok(c) = Const::try_from(a) else { return Vec::new() };
    let n = if c.is_splat() { 1 } else { c.ty.element_count().unwrap_or(0) };
    let mut mask = Vec::new();
    for i in 0..n {
        let Some(f) = c.at(i).float() else { return Vec::new() };
        let x = f.to_f64();
        if x.fract() != 0.0 || !x.is_finite() {
            return Vec::new();
        }
        mask.push((x as i64) & 1 == 1);
    }
    mask
}

/// Lowers math op `op` on the type converter `tc`
fn lower<'a, O: MathSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let results: Vec<ValueId> = ssa.results(op).to_vec();
    if !operands.iter().chain(&results).all(|v| supported(ssa.value_type(*v))) {
        return false;
    }
    let gl = tc.env.allows_cap("Shader");
    let kernel = tc.env.allows_cap("Kernel");
    let rt = ssa.value_type(results[0]).clone();
    let Some(dst) = tc.convert(&rt) else { return false };
    let kind = elementwise(ssa, op);
    let is = |ssa: &SSA<'a, O>| (ssa.is::<math::CopySignOp<'a>>(op), ssa.is::<math::CountLeadingZerosOp<'a>>(op), ssa.is::<math::CountTrailingZerosOp<'a>>(op), ssa.is::<math::ExpM1Op<'a>>(op), ssa.is::<math::Log1pOp<'a>>(op), ssa.is::<math::Log10Op<'a>>(op), ssa.is::<math::PowFOp<'a>>(op), ssa.is::<math::FPowIOp<'a>>(op), ssa.is::<math::RoundOp<'a>>(op), ssa.is::<math::SincosOp<'a>>(op));
    let (copysign, ctlz, cttz, expm1, log1p, log10, powf, fpowi, round, sincos) = is(ssa);
    rw.set_before(op);
    let mut ops = Vec::new();
    for v in &operands {
        let Some(to) = tc.convert(rw.ssa().value_type(*v)) else { return false };
        ops.push(rw.materialize(*v, to));
    }
    // the constant powf exponent, as m_Constant sees it
    let exponent = if powf {
        let def = rw.ssa().defining_op(ops[1]);
        def.and_then(|d| rw.modify(op, |s| constant_value(s, d)))
    } else {
        None
    };
    let mut s = S { rw };
    let v = if let Some((g, c)) = kind {
        // the GL op on a shader, the OpenCL one on a kernel
        let Some(to) = (if gl { g } else if kernel { c } else { None }) else { return false };
        s.sp(to, &ops, dst)
    } else if copysign {
        let fw = rt.element_type().bit_width().unwrap_or(32);
        let it = Type::int(fw);
        let sign_bit = 1i128 << (fw - 1);
        let sm = Attribute::integer(sign_bit, it.clone());
        let vm = Attribute::integer(sign_bit - 1, it.clone());
        let mut sign = s.constant(sm, it.clone());
        let mut value_mask = s.constant(vm, it.clone());
        let mut int_ty = it;
        if let Type::Shaped(_) = &dst {
            let n = dst.element_count().unwrap_or(1);
            int_ty = Type::vector(&[n as i64], &[false], int_ty.clone());
            sign = s.sp(Sp::CompositeConstruct, &alloc::vec![sign; n], int_ty.clone());
            value_mask = s.sp(Sp::CompositeConstruct, &alloc::vec![value_mask; n], int_ty.clone());
        }
        let l = s.sp(Sp::Bitcast, &ops[0..1], int_ty.clone());
        let r = s.sp(Sp::Bitcast, &ops[1..2], int_ty.clone());
        let value = s.sp(Sp::BitwiseAnd, &[l, value_mask], int_ty.clone());
        let sgn = s.sp(Sp::BitwiseAnd, &[r, sign], int_ty.clone());
        let res = s.sp(Sp::BitwiseOr, &[value, sgn], int_ty);
        s.sp(Sp::Bitcast, &[res], dst)
    } else if ctlz {
        if dst.element_type().bit_width() != Some(32) {
            return false;
        }
        if gl {
            let (Some(v1), Some(v31), Some(v32)) = (s.number(&dst, 1.0), s.number(&dst, 31.0), s.number(&dst, 32.0)) else { return false };
            let msb = s.same(Sp::GLFindUMsb, &ops[0..1]);
            let sub_msb = s.same(Sp::ISub, &[v31, msb]);
            let sub_input = s.same(Sp::ISub, &[v32, ops[0]]);
            let c = s.cmp(Sp::ULessThanEqual, &[ops[0], v1]);
            s.select(c, sub_input, sub_msb)
        } else if kernel {
            s.sp(Sp::CLClz, &ops, dst)
        } else {
            return false;
        }
    } else if cttz {
        if dst.element_type().bit_width() != Some(32) {
            return false;
        }
        let (Some(v0), Some(vw)) = (s.number(&dst, 0.0), s.number(&dst, 32.0)) else { return false };
        let lsb = s.same(Sp::GLFindILsb, &ops[0..1]);
        let z = s.cmp(Sp::IEqual, &[ops[0], v0]);
        s.select(z, vw, lsb)
    } else if expm1 {
        let to = if gl { Sp::GLExp } else if kernel { Sp::CLExp } else { return false };
        let e = s.sp(to, &ops, dst.clone());
        let Some(one) = s.number(&dst, 1.0) else { return false };
        s.same(Sp::FSub, &[e, one])
    } else if log1p {
        let to = if gl { Sp::GLLog } else if kernel { Sp::CLLog } else { return false };
        let Some(one) = s.number(&dst, 1.0) else { return false };
        let p = s.same(Sp::FAdd, &[one, ops[0]]);
        s.sp(to, &[p], dst)
    } else if log10 {
        if gl {
            let Some(c) = s.number(&dst, 0.434_294_481_903_251_827_651_128_918_916_605_082_294_397_005_803_666_566_114_453_783_2) else { return false };
            let l = s.same(Sp::GLLog, &ops[0..1]);
            s.sp(Sp::FMul, &[l, c], dst)
        } else if kernel {
            s.sp(Sp::CLLog10, &ops, dst)
        } else {
            return false;
        }
    } else if powf {
        if !gl {
            if !kernel {
                return false;
            }
            s.sp(Sp::CLPow, &ops, dst)
        } else {
            let mask = exponent.as_ref().map(odd_mask).unwrap_or_default();
            if mask.is_empty() {
                let l = s.same(Sp::GLLog, &ops[0..1]);
                let m = s.same(Sp::FMul, &[ops[1], l]);
                s.same(Sp::GLExp, &[m])
            } else {
                let abs = s.same(Sp::GLFAbs, &ops[0..1]);
                let pow = s.same(Sp::GLPow, &[abs, ops[1]]);
                if mask.iter().all(|b| !b) {
                    pow
                } else {
                    let ot = s.ty(ops[1]);
                    let Some(zero) = s.number(&ot, 0.0) else { return false };
                    let lt = s.cmp(Sp::FOrdLessThan, &[ops[0], zero]);
                    let neg = s.same(Sp::FNegate, &[pow]);
                    let should = if mask.iter().all(|b| *b == mask[0]) {
                        lt
                    } else {
                        let mt = ot.i1_like();
                        let lit: alloc::vec::Vec<alloc::string::String> = mask.iter().map(|b| alloc::string::String::from(if *b { "true" } else { "false" })).collect();
                        let a = Attribute::Builtin { name: "dense".into(), body: alloc::format!("<[{}]>", lit.join(", ")).into(), ty: Some(mt.clone()) };
                        let odd = s.constant(a, mt);
                        s.cmp(Sp::LogicalAnd, &[lt, odd])
                    };
                    s.select(should, neg, pow)
                }
            }
        }
    } else if fpowi {
        if gl {
            let e = s.sp(Sp::ConvertSToF, &ops[1..2], dst.clone());
            let abs = s.same(Sp::GLFAbs, &ops[0..1]);
            let pow = s.same(Sp::GLPow, &[abs, e]);
            let Some(zf) = s.number(&dst, 0.0) else { return false };
            let lt = s.cmp(Sp::FOrdLessThan, &[ops[0], zf]);
            let pt = s.ty(ops[1]);
            let Some(one) = s.number(&pt, 1.0) else { return false };
            let low = s.same(Sp::BitwiseAnd, &[ops[1], one]);
            let odd = s.cmp(Sp::IEqual, &[low, one]);
            let should = s.cmp(Sp::LogicalAnd, &[lt, odd]);
            let neg = s.same(Sp::FNegate, &[pow]);
            s.select(should, neg, pow)
        } else if kernel {
            s.sp(Sp::CLPown, &ops, dst)
        } else {
            return false;
        }
    } else if round {
        if gl {
            let (Some(zero), Some(one), Some(half)) = (s.number(&dst, 0.0), s.number(&dst, 1.0), s.number(&dst, 0.5)) else { return false };
            let abs = s.same(Sp::GLFAbs, &ops[0..1]);
            let floor = s.same(Sp::GLFloor, &[abs]);
            let sub = s.same(Sp::FSub, &[abs, floor]);
            let greater = s.cmp(Sp::FOrdGreaterThanEqual, &[sub, half]);
            let sel = s.select(greater, one, zero);
            let add = s.same(Sp::FAdd, &[floor, sel]);
            // a math.copysign the conversion lowers in turn
            s.rw.put(math::CopySignOp::default(), math::CopySignOp::state(math::CopySignOpParts { lhs: add, rhs: ops[0], result: dst }, Vec::new(), None))
        } else if kernel {
            s.sp(Sp::CLRound, &ops, dst)
        } else {
            return false;
        }
    } else if sincos {
        let (sin, cos) = if gl { (Sp::GLSin, Sp::GLCos) } else if kernel { (Sp::CLSin, Sp::CLCos) } else { return false };
        let a = s.sp(sin, &ops, dst.clone());
        let b = s.sp(cos, &ops, dst);
        s.rw.replace_converted(op, &[a, b]);
        return true;
    } else {
        return false;
    };
    s.rw.replace_converted(op, &[v]);
    true
}

/// The lowering of math's ops, on options `C`
pub struct MathToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: MathSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for MathToSpirv<C> {
    const NAME: &'static str = "MathToSpirv";

    fn matches(op: &O) -> bool {
        mlirformat::Embed::<math::MathDialect<'a>>::as_dialect(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, &tc, op)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (MathToSpirv<C>, ());

/// `convert-math-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertMathToSpirv;

impl<'a, O: MathSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertMathToSpirv {
    const NAME: &'static str = "convert-math-to-spirv";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, PatternsOf<SpirvDefaults<false>>> = Selection::all();
        apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
    }
}
