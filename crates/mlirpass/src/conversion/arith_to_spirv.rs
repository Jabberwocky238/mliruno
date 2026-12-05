//! `convert-arith-to-spirv` (upstream `ArithToSPIRV.cpp`): arith's ops as SPIR-V ones on the
//! types the SPIR-V type converter of the op's target environment makes; booleans through the
//! logical ops, integers narrower than their converted type through shifts and masks, the GL or
//! OpenCL extended ops as the environment is a shader's or a kernel's (upstream picks the one its
//! conversion target allows); options `emulate-lt-32-bit-scalar-types`,
//! `emulate-unsupported-float-types`

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Error, FloatKind, NamedAttr, OpId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::arith::{CmpFPredicate, CmpIPredicate, RoundingMode};
use mlirformat::spirv::{SpirvMember, SpirvType};
use mlirformat::{arith, builtin, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvEmulation, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait ArithSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<arith::ArithDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>>
    + Contains<arith::AddF<'a>> + Contains<arith::AddUIExtended<'a>> + Contains<arith::AddI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::Bitcast<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Constant<'a>> + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::FPToSI<'a>> + Contains<arith::FPToUI<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MaxNumF<'a>> + Contains<arith::MaxUI<'a>> + Contains<arith::MaxSI<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::MinNumF<'a>> + Contains<arith::MinUI<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulSIExtended<'a>> + Contains<arith::MulI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::RemF<'a>> + Contains<arith::MulUIExtended<'a>> + Contains<arith::RemUI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::RemSI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::Select<'a>> + Contains<arith::SubF<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::SubUIExtended<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::SubI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::UIToFP<'a>>
    + Contains<spirv::BitcastOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitwiseXorOp<'a>> + Contains<spirv::CLFMaxOp<'a>> + Contains<spirv::CLFMinOp<'a>> + Contains<spirv::CLSAbsOp<'a>> + Contains<spirv::CLSMaxOp<'a>> + Contains<spirv::CLSMinOp<'a>> + Contains<spirv::CLUMaxOp<'a>> + Contains<spirv::CLUMinOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::ConvertFToSOp<'a>> + Contains<spirv::ConvertFToUOp<'a>> + Contains<spirv::ConvertSToFOp<'a>> + Contains<spirv::ConvertUToFOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::FConvertOp<'a>> + Contains<spirv::FDivOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::FOrdEqualOp<'a>> + Contains<spirv::FOrdGreaterThanEqualOp<'a>> + Contains<spirv::FOrdGreaterThanOp<'a>> + Contains<spirv::FOrdLessThanEqualOp<'a>> + Contains<spirv::FOrdLessThanOp<'a>> + Contains<spirv::FOrdNotEqualOp<'a>> + Contains<spirv::FRemOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::FUnordEqualOp<'a>> + Contains<spirv::FUnordGreaterThanEqualOp<'a>> + Contains<spirv::FUnordGreaterThanOp<'a>> + Contains<spirv::FUnordLessThanEqualOp<'a>> + Contains<spirv::FUnordLessThanOp<'a>> + Contains<spirv::FUnordNotEqualOp<'a>> + Contains<spirv::GLFMaxOp<'a>> + Contains<spirv::GLFMinOp<'a>> + Contains<spirv::GLNMaxOp<'a>> + Contains<spirv::GLNMinOp<'a>> + Contains<spirv::GLSAbsOp<'a>> + Contains<spirv::GLSMaxOp<'a>> + Contains<spirv::GLSMinOp<'a>> + Contains<spirv::GLUMaxOp<'a>> + Contains<spirv::GLUMinOp<'a>> + Contains<spirv::IAddCarryOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::INotEqualOp<'a>> + Contains<spirv::ISubBorrowOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::IsNanOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::LogicalEqualOp<'a>> + Contains<spirv::LogicalNotEqualOp<'a>> + Contains<spirv::LogicalNotOp<'a>> + Contains<spirv::LogicalOrOp<'a>> + Contains<spirv::OrderedOp<'a>> + Contains<spirv::SConvertOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::SGreaterThanEqualOp<'a>> + Contains<spirv::SGreaterThanOp<'a>> + Contains<spirv::SLessThanEqualOp<'a>> + Contains<spirv::SLessThanOp<'a>> + Contains<spirv::SMulExtendedOp<'a>> + Contains<spirv::SNegateOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::UDivOp<'a>> + Contains<spirv::UGreaterThanEqualOp<'a>> + Contains<spirv::UGreaterThanOp<'a>> + Contains<spirv::ULessThanEqualOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::UModOp<'a>> + Contains<spirv::UMulExtendedOp<'a>> + Contains<spirv::UnorderedOp<'a>>
{
}

impl<'a, O> ArithSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<arith::ArithDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>>
        + Contains<arith::AddF<'a>> + Contains<arith::AddUIExtended<'a>> + Contains<arith::AddI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::Bitcast<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Constant<'a>> + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::FPToSI<'a>> + Contains<arith::FPToUI<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MaxNumF<'a>> + Contains<arith::MaxUI<'a>> + Contains<arith::MaxSI<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::MinNumF<'a>> + Contains<arith::MinUI<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulSIExtended<'a>> + Contains<arith::MulI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::RemF<'a>> + Contains<arith::MulUIExtended<'a>> + Contains<arith::RemUI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::RemSI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::Select<'a>> + Contains<arith::SubF<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::SubUIExtended<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::SubI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::UIToFP<'a>>
    + Contains<spirv::BitcastOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitwiseXorOp<'a>> + Contains<spirv::CLFMaxOp<'a>> + Contains<spirv::CLFMinOp<'a>> + Contains<spirv::CLSAbsOp<'a>> + Contains<spirv::CLSMaxOp<'a>> + Contains<spirv::CLSMinOp<'a>> + Contains<spirv::CLUMaxOp<'a>> + Contains<spirv::CLUMinOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::ConvertFToSOp<'a>> + Contains<spirv::ConvertFToUOp<'a>> + Contains<spirv::ConvertSToFOp<'a>> + Contains<spirv::ConvertUToFOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::FConvertOp<'a>> + Contains<spirv::FDivOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::FOrdEqualOp<'a>> + Contains<spirv::FOrdGreaterThanEqualOp<'a>> + Contains<spirv::FOrdGreaterThanOp<'a>> + Contains<spirv::FOrdLessThanEqualOp<'a>> + Contains<spirv::FOrdLessThanOp<'a>> + Contains<spirv::FOrdNotEqualOp<'a>> + Contains<spirv::FRemOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::FUnordEqualOp<'a>> + Contains<spirv::FUnordGreaterThanEqualOp<'a>> + Contains<spirv::FUnordGreaterThanOp<'a>> + Contains<spirv::FUnordLessThanEqualOp<'a>> + Contains<spirv::FUnordLessThanOp<'a>> + Contains<spirv::FUnordNotEqualOp<'a>> + Contains<spirv::GLFMaxOp<'a>> + Contains<spirv::GLFMinOp<'a>> + Contains<spirv::GLNMaxOp<'a>> + Contains<spirv::GLNMinOp<'a>> + Contains<spirv::GLSAbsOp<'a>> + Contains<spirv::GLSMaxOp<'a>> + Contains<spirv::GLSMinOp<'a>> + Contains<spirv::GLUMaxOp<'a>> + Contains<spirv::GLUMinOp<'a>> + Contains<spirv::IAddCarryOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::INotEqualOp<'a>> + Contains<spirv::ISubBorrowOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::IsNanOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::LogicalEqualOp<'a>> + Contains<spirv::LogicalNotEqualOp<'a>> + Contains<spirv::LogicalNotOp<'a>> + Contains<spirv::LogicalOrOp<'a>> + Contains<spirv::OrderedOp<'a>> + Contains<spirv::SConvertOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::SGreaterThanEqualOp<'a>> + Contains<spirv::SGreaterThanOp<'a>> + Contains<spirv::SLessThanEqualOp<'a>> + Contains<spirv::SLessThanOp<'a>> + Contains<spirv::SMulExtendedOp<'a>> + Contains<spirv::SNegateOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::UDivOp<'a>> + Contains<spirv::UGreaterThanEqualOp<'a>> + Contains<spirv::UGreaterThanOp<'a>> + Contains<spirv::ULessThanEqualOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::UModOp<'a>> + Contains<spirv::UMulExtendedOp<'a>> + Contains<spirv::UnorderedOp<'a>>
{
}

/// `!spirv.struct<(t, t)>`
fn pair<'a>(t: Type<'a>) -> Type<'a> {
    let member = |ty: Type<'a>| SpirvMember { ty, offset: None, decorations: Vec::new() };
    SpirvType::Struct { name: None, members: Some(vec![member(t.clone()), member(t)]), decorations: Vec::new() }.into()
}

/// `i1` or a vector of it
fn is_bool(t: &Type<'_>) -> bool {
    matches!(t.element_type(), Type::Integer { width: 1, .. })
}

/// The bits of a scalar or a vector's element
fn elem_width(t: &Type<'_>) -> u32 {
    t.element_type().bit_width().unwrap_or(0)
}

/// upstream's `hasSameBitwidth`: of the scalar or the whole vector
fn same_bitwidth(a: &Type<'_>, b: &Type<'_>) -> bool {
    let bw = |t: &Type<'_>| match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => t.element_count().map_or(0, |n| n as u32 * elem_width(t)),
        _ => t.bit_width().unwrap_or(0),
    };
    let (x, y) = (bw(a), bw(b));
    x != 0 && x == y
}

/// The scalar `v` of `t`'s element type (an integer's bits, a float's value)
fn scalar_of(t: &Type<'_>, v: i128) -> Option<Scalar> {
    match t.element_type() {
        Type::Integer { width, .. } => Some(Scalar::Int(ApInt::new(*width, v))),
        Type::Float(k) => mlircontext::ApFloat::from_f64(*k, v as f64).map(Scalar::Float),
        _ => None,
    }
}

/// The constant `v` of type `t` (a vector's splat; a boolean's `true` / `false`)
fn constant_attr<'a>(t: &Type<'a>, v: i128) -> Option<Attribute<'a>> {
    let s = scalar_of(t, v)?;
    Some(match t {
        Type::Shaped(_) => Const::splat(s, t.clone()).into(),
        _ => Const::scalar(s, t.clone()).into(),
    })
}

/// Whether fast-math flags `fm` (`#arith.fastmath<..>`) hold `nnan`
fn nnan(fm: Option<&Attribute<'_>>) -> bool {
    let Some(Attribute::Extended { ext, .. }) = fm else { return false };
    ext.inner().is_some_and(|b| b.split(',').any(|f| matches!(f.trim(), "nnan" | "fast")))
}

/// The overflow flags (`#arith.overflow<nsw, nuw>`) of `op`: (nsw, nuw)
fn overflow<'a, O: ArithSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> (bool, bool) {
    let flags = mlirformat::Registry::prop(ssa.op(op), "overflowFlags");
    let Some(Attribute::Extended { ext, .. }) = flags.as_ref() else { return (false, false) };
    let body = ext.inner().unwrap_or("");
    let has = |f: &str| body.split(',').any(|x| x.trim() == f);
    (has("nsw"), has("nuw"))
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: ArithSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn constant(&mut self, value: Attribute<'a>, constant: Type<'a>) -> ValueId {
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None))
    }

    /// The constant `v` of `t`
    fn int(&mut self, t: &Type<'a>, v: i128) -> Option<ValueId> {
        let a = constant_attr(t, v)?;
        Some(self.constant(a, t.clone()))
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(condition), self.ty(true_value));
        self.rw.put(spirv::SelectOp::default(), spirv::SelectOp::state(spirv::SelectOpParts { condition, true_value, false_value, condition_ty, result }, Vec::new(), None))
    }

    fn is_nan(&mut self, operand: ValueId) -> ValueId {
        let operand_ty = self.ty(operand);
        let result = operand_ty.i1_like();
        self.rw.put(spirv::IsNanOp::default(), spirv::IsNanOp::state(spirv::IsNanOpParts { operand, operand_ty, result }, Vec::new(), None))
    }

    fn not(&mut self, operand: ValueId) -> ValueId {
        let operand_ty = self.ty(operand);
        let result = operand_ty.i1_like();
        self.rw.put(spirv::LogicalNotOp::default(), spirv::LogicalNotOp::state(spirv::LogicalNotOpParts { operand, operand_ty, result }, Vec::new(), None))
    }

    /// Member `i` of struct `composite`
    fn extract(&mut self, composite: ValueId, i: i64, component: Type<'a>) -> ValueId {
        let composite_ty = self.ty(composite);
        let indices = Attribute::Array(vec![Attribute::integer(i128::from(i), Type::int(32))]);
        self.rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite, composite_ty, component }, Vec::new(), None))
    }
}

/// A SPIR-V op of two operands of its result's type
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bin {
    IAdd,
    ISub,
    IMul,
    UDiv,
    SDiv,
    UMod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    ShrU,
    ShrS,
    FAdd,
    FSub,
    FMul,
    FDiv,
    FRem,
}

/// A GL / OpenCL extended op of two operands (`lhs`, `rhs`)
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lr {
    GlFMax,
    GlFMin,
    GlNMax,
    GlNMin,
    ClFMax,
    ClFMin,
    GlSMax,
    GlUMax,
    GlSMin,
    GlUMin,
    ClSMax,
    ClUMax,
    ClSMin,
    ClUMin,
}

/// A SPIR-V comparison (a boolean result)
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pred {
    IEq,
    INe,
    Slt,
    Sle,
    Sgt,
    Sge,
    Ult,
    Ule,
    Ugt,
    Uge,
    LEq,
    LNe,
    LAnd,
    LOr,
    FOeq,
    FOgt,
    FOge,
    FOlt,
    FOle,
    FOne,
    FUeq,
    FUgt,
    FUge,
    FUlt,
    FUle,
    FUne,
    Ord,
    Unord,
}

/// A SPIR-V op of one operand of its result's type
#[derive(Clone, Copy, PartialEq, Eq)]
enum Un {
    FNeg,
    SNeg,
    GlSAbs,
    ClSAbs,
}

/// A SPIR-V conversion
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cast {
    SConvert,
    UConvert,
    FConvert,
    UToF,
    SToF,
    FToU,
    FToS,
    Bitcast,
}

/// A SPIR-V op of a two-member struct result
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ext {
    AddCarry,
    SubBorrow,
    SMulExt,
    UMulExt,
}

impl<'a, O: ArithSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    /// `to` of `operand1`, `operand2`, of type `result`, with attributes `attrs`
    fn bin(&mut self, to: Bin, operand1: ValueId, operand2: ValueId, result: Type<'a>, attrs: Vec<NamedAttr<'a>>) -> ValueId {
        let operand2_ty = self.ty(operand2);
        let rw = &mut *self.rw;
        match to {
            Bin::IAdd => rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1, operand2, result }, attrs, None)),
            Bin::ISub => rw.put(spirv::ISubOp::default(), spirv::ISubOp::state(spirv::ISubOpParts { operand1, operand2, result }, attrs, None)),
            Bin::IMul => rw.put(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1, operand2, result }, attrs, None)),
            Bin::UDiv => rw.put(spirv::UDivOp::default(), spirv::UDivOp::state(spirv::UDivOpParts { operand1, operand2, result }, attrs, None)),
            Bin::SDiv => rw.put(spirv::SDivOp::default(), spirv::SDivOp::state(spirv::SDivOpParts { operand1, operand2, result }, attrs, None)),
            Bin::UMod => rw.put(spirv::UModOp::default(), spirv::UModOp::state(spirv::UModOpParts { operand1, operand2, result }, attrs, None)),
            Bin::BitAnd => rw.put(spirv::BitwiseAndOp::default(), spirv::BitwiseAndOp::state(spirv::BitwiseAndOpParts { operand1, operand2, result }, attrs, None)),
            Bin::BitOr => rw.put(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(spirv::BitwiseOrOpParts { operand1, operand2, result }, attrs, None)),
            Bin::BitXor => rw.put(spirv::BitwiseXorOp::default(), spirv::BitwiseXorOp::state(spirv::BitwiseXorOpParts { operand1, operand2, result }, attrs, None)),
            Bin::Shl => rw.put(spirv::ShiftLeftLogicalOp::default(), spirv::ShiftLeftLogicalOp::state(spirv::ShiftLeftLogicalOpParts { operand1, operand2, operand2_ty, result }, attrs, None)),
            Bin::ShrU => rw.put(spirv::ShiftRightLogicalOp::default(), spirv::ShiftRightLogicalOp::state(spirv::ShiftRightLogicalOpParts { operand1, operand2, operand2_ty, result }, attrs, None)),
            Bin::ShrS => rw.put(spirv::ShiftRightArithmeticOp::default(), spirv::ShiftRightArithmeticOp::state(spirv::ShiftRightArithmeticOpParts { operand1, operand2, operand2_ty, result }, attrs, None)),
            Bin::FAdd => rw.put(spirv::FAddOp::default(), spirv::FAddOp::state(spirv::FAddOpParts { operand1, operand2, result }, attrs, None)),
            Bin::FSub => rw.put(spirv::FSubOp::default(), spirv::FSubOp::state(spirv::FSubOpParts { operand1, operand2, result }, attrs, None)),
            Bin::FMul => rw.put(spirv::FMulOp::default(), spirv::FMulOp::state(spirv::FMulOpParts { operand1, operand2, result }, attrs, None)),
            Bin::FDiv => rw.put(spirv::FDivOp::default(), spirv::FDivOp::state(spirv::FDivOpParts { operand1, operand2, result }, attrs, None)),
            Bin::FRem => rw.put(spirv::FRemOp::default(), spirv::FRemOp::state(spirv::FRemOpParts { operand1, operand2, result }, attrs, None)),
        }
    }

    fn lr(&mut self, to: Lr, lhs: ValueId, rhs: ValueId, result: Type<'a>) -> ValueId {
        let rw = &mut *self.rw;
        match to {
            Lr::GlFMax => rw.put(spirv::GLFMaxOp::default(), spirv::GLFMaxOp::state(spirv::GLFMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlFMin => rw.put(spirv::GLFMinOp::default(), spirv::GLFMinOp::state(spirv::GLFMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlNMax => rw.put(spirv::GLNMaxOp::default(), spirv::GLNMaxOp::state(spirv::GLNMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlNMin => rw.put(spirv::GLNMinOp::default(), spirv::GLNMinOp::state(spirv::GLNMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::ClFMax => rw.put(spirv::CLFMaxOp::default(), spirv::CLFMaxOp::state(spirv::CLFMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::ClFMin => rw.put(spirv::CLFMinOp::default(), spirv::CLFMinOp::state(spirv::CLFMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlSMax => rw.put(spirv::GLSMaxOp::default(), spirv::GLSMaxOp::state(spirv::GLSMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlUMax => rw.put(spirv::GLUMaxOp::default(), spirv::GLUMaxOp::state(spirv::GLUMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlSMin => rw.put(spirv::GLSMinOp::default(), spirv::GLSMinOp::state(spirv::GLSMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::GlUMin => rw.put(spirv::GLUMinOp::default(), spirv::GLUMinOp::state(spirv::GLUMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::ClSMax => rw.put(spirv::CLSMaxOp::default(), spirv::CLSMaxOp::state(spirv::CLSMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::ClUMax => rw.put(spirv::CLUMaxOp::default(), spirv::CLUMaxOp::state(spirv::CLUMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::ClSMin => rw.put(spirv::CLSMinOp::default(), spirv::CLSMinOp::state(spirv::CLSMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Lr::ClUMin => rw.put(spirv::CLUMinOp::default(), spirv::CLUMinOp::state(spirv::CLUMinOpParts { lhs, rhs, result }, Vec::new(), None)),
        }
    }

    /// `to` of `operand1`, `operand2`
    fn pred(&mut self, to: Pred, operand1: ValueId, operand2: ValueId) -> ValueId {
        let operand1_ty = self.ty(operand1);
        let result = operand1_ty.i1_like();
        let rw = &mut *self.rw;
        match to {
            Pred::IEq => rw.put(spirv::IEqualOp::default(), spirv::IEqualOp::state(spirv::IEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::INe => rw.put(spirv::INotEqualOp::default(), spirv::INotEqualOp::state(spirv::INotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Slt => rw.put(spirv::SLessThanOp::default(), spirv::SLessThanOp::state(spirv::SLessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Sle => rw.put(spirv::SLessThanEqualOp::default(), spirv::SLessThanEqualOp::state(spirv::SLessThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Sgt => rw.put(spirv::SGreaterThanOp::default(), spirv::SGreaterThanOp::state(spirv::SGreaterThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Sge => rw.put(spirv::SGreaterThanEqualOp::default(), spirv::SGreaterThanEqualOp::state(spirv::SGreaterThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Ult => rw.put(spirv::ULessThanOp::default(), spirv::ULessThanOp::state(spirv::ULessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Ule => rw.put(spirv::ULessThanEqualOp::default(), spirv::ULessThanEqualOp::state(spirv::ULessThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Ugt => rw.put(spirv::UGreaterThanOp::default(), spirv::UGreaterThanOp::state(spirv::UGreaterThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Uge => rw.put(spirv::UGreaterThanEqualOp::default(), spirv::UGreaterThanEqualOp::state(spirv::UGreaterThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::LEq => rw.put(spirv::LogicalEqualOp::default(), spirv::LogicalEqualOp::state(spirv::LogicalEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::LNe => rw.put(spirv::LogicalNotEqualOp::default(), spirv::LogicalNotEqualOp::state(spirv::LogicalNotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::LAnd => rw.put(spirv::LogicalAndOp::default(), spirv::LogicalAndOp::state(spirv::LogicalAndOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::LOr => rw.put(spirv::LogicalOrOp::default(), spirv::LogicalOrOp::state(spirv::LogicalOrOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FOeq => rw.put(spirv::FOrdEqualOp::default(), spirv::FOrdEqualOp::state(spirv::FOrdEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FOgt => rw.put(spirv::FOrdGreaterThanOp::default(), spirv::FOrdGreaterThanOp::state(spirv::FOrdGreaterThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FOge => rw.put(spirv::FOrdGreaterThanEqualOp::default(), spirv::FOrdGreaterThanEqualOp::state(spirv::FOrdGreaterThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FOlt => rw.put(spirv::FOrdLessThanOp::default(), spirv::FOrdLessThanOp::state(spirv::FOrdLessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FOle => rw.put(spirv::FOrdLessThanEqualOp::default(), spirv::FOrdLessThanEqualOp::state(spirv::FOrdLessThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FOne => rw.put(spirv::FOrdNotEqualOp::default(), spirv::FOrdNotEqualOp::state(spirv::FOrdNotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FUeq => rw.put(spirv::FUnordEqualOp::default(), spirv::FUnordEqualOp::state(spirv::FUnordEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FUgt => rw.put(spirv::FUnordGreaterThanOp::default(), spirv::FUnordGreaterThanOp::state(spirv::FUnordGreaterThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FUge => rw.put(spirv::FUnordGreaterThanEqualOp::default(), spirv::FUnordGreaterThanEqualOp::state(spirv::FUnordGreaterThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FUlt => rw.put(spirv::FUnordLessThanOp::default(), spirv::FUnordLessThanOp::state(spirv::FUnordLessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FUle => rw.put(spirv::FUnordLessThanEqualOp::default(), spirv::FUnordLessThanEqualOp::state(spirv::FUnordLessThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::FUne => rw.put(spirv::FUnordNotEqualOp::default(), spirv::FUnordNotEqualOp::state(spirv::FUnordNotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Ord => rw.put(spirv::OrderedOp::default(), spirv::OrderedOp::state(spirv::OrderedOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Pred::Unord => rw.put(spirv::UnorderedOp::default(), spirv::UnorderedOp::state(spirv::UnorderedOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
        }
    }

    fn un(&mut self, to: Un, operand: ValueId, result: Type<'a>) -> ValueId {
        let rw = &mut *self.rw;
        match to {
            Un::FNeg => rw.put(spirv::FNegateOp::default(), spirv::FNegateOp::state(spirv::FNegateOpParts { operand, result }, Vec::new(), None)),
            Un::SNeg => rw.put(spirv::SNegateOp::default(), spirv::SNegateOp::state(spirv::SNegateOpParts { operand, result }, Vec::new(), None)),
            Un::GlSAbs => rw.put(spirv::GLSAbsOp::default(), spirv::GLSAbsOp::state(spirv::GLSAbsOpParts { operand, result }, Vec::new(), None)),
            Un::ClSAbs => rw.put(spirv::CLSAbsOp::default(), spirv::CLSAbsOp::state(spirv::CLSAbsOpParts { operand, result }, Vec::new(), None)),
        }
    }

    /// `to` of `operand` to `result`, with attributes `attrs`
    fn cast(&mut self, to: Cast, operand: ValueId, result: Type<'a>, attrs: Vec<NamedAttr<'a>>) -> ValueId {
        let operand_ty = self.ty(operand);
        let rw = &mut *self.rw;
        match to {
            Cast::SConvert => rw.put(spirv::SConvertOp::default(), spirv::SConvertOp::state(spirv::SConvertOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::UConvert => rw.put(spirv::UConvertOp::default(), spirv::UConvertOp::state(spirv::UConvertOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::FConvert => rw.put(spirv::FConvertOp::default(), spirv::FConvertOp::state(spirv::FConvertOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::UToF => rw.put(spirv::ConvertUToFOp::default(), spirv::ConvertUToFOp::state(spirv::ConvertUToFOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::SToF => rw.put(spirv::ConvertSToFOp::default(), spirv::ConvertSToFOp::state(spirv::ConvertSToFOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::FToU => rw.put(spirv::ConvertFToUOp::default(), spirv::ConvertFToUOp::state(spirv::ConvertFToUOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::FToS => rw.put(spirv::ConvertFToSOp::default(), spirv::ConvertFToSOp::state(spirv::ConvertFToSOpParts { operand, operand_ty, result }, attrs, None)),
            Cast::Bitcast => rw.put(spirv::BitcastOp::default(), spirv::BitcastOp::state(spirv::BitcastOpParts { operand, operand_ty, result }, attrs, None)),
        }
    }

    /// `to` of `operand1`, `operand2`: a struct of two of their type
    fn ext(&mut self, to: Ext, operand1: ValueId, operand2: ValueId) -> ValueId {
        let (operand1_ty, operand2_ty) = (self.ty(operand1), self.ty(operand2));
        let result = pair(operand1_ty.clone());
        let rw = &mut *self.rw;
        match to {
            Ext::AddCarry => rw.put(spirv::IAddCarryOp::default(), spirv::IAddCarryOp::state(spirv::IAddCarryOpParts { operand1, operand2, operand1_ty, operand2_ty, result }, Vec::new(), None)),
            Ext::SubBorrow => rw.put(spirv::ISubBorrowOp::default(), spirv::ISubBorrowOp::state(spirv::ISubBorrowOpParts { operand1, operand2, operand1_ty, operand2_ty, result }, Vec::new(), None)),
            Ext::SMulExt => rw.put(spirv::SMulExtendedOp::default(), spirv::SMulExtendedOp::state(spirv::SMulExtendedOpParts { operand1, operand2, operand1_ty, operand2_ty, result }, Vec::new(), None)),
            Ext::UMulExt => rw.put(spirv::UMulExtendedOp::default(), spirv::UMulExtendedOp::state(spirv::UMulExtendedOpParts { operand1, operand2, operand1_ty, operand2_ty, result }, Vec::new(), None)),
        }
    }
}


/// upstream's `convertIntegerAttr`: `v` in `width` bits where it fits them, signed or not
fn fit_int(v: ApInt, width: u32) -> Option<ApInt> {
    let fits_unsigned = width >= 128 || v.unsigned() < (1u128 << width);
    let s = v.signed();
    let fits_signed = width >= 128 || (s >= -(1i128 << (width - 1)) && s < (1i128 << (width - 1)));
    (fits_unsigned || fits_signed).then(|| ApInt::new(width, s))
}

/// A constant's element `s` of type `src` as one of type `dst` (upstream's attribute conversions)
fn convert_scalar(s: Scalar, src: &Type<'_>, dst: &Type<'_>, emulate_floats: bool) -> Option<Scalar> {
    match (src, dst) {
        (Type::Float(_), Type::Integer { width: 8, .. }) if emulate_floats && src.bit_width() == Some(8) => {
            let f = s.float()?;
            Some(Scalar::Int(ApInt::from_bits(8, u128::from(f.bits))))
        }
        (Type::Float(_), _) if src == dst => Some(s),
        (Type::Float(_), Type::Float(FloatKind::F32)) => s.convert_float(FloatKind::F32),
        (Type::Float(_), _) => None,
        (Type::Integer { width: 1, .. }, _) => Some(s),
        (_, Type::Integer { width, .. }) => fit_int(s.int()?, *width).map(Scalar::Int),
        _ => None,
    }
}

/// `arith.constant` as `spirv.Constant` (upstream's `ConstantCompositeOpPattern` and
/// `ConstantScalarOpPattern`)
fn constant<'a, O: ArithSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(value) = ssa.get::<arith::Constant<'a>>(op).map(|c| c.value.clone()) else { return false };
    let src = ssa.value_type(ssa.result(op, 0)).clone();
    let Ok(c) = Const::try_from(&value) else { return false };
    let emulate = tc.opts.emulate_unsupported_floats;
    let (attr, ty) = match &src {
        Type::Shaped(s) if src.element_count() != Some(1) => {
            if !matches!(s.kind, ShapedKind::Vector | ShapedKind::Tensor) {
                return false;
            }
            let Some(dst) = tc.convert(&src) else { return false };
            let Some(n) = src.element_count() else { return false };
            let dims = s.dims().unwrap_or_default();
            let tensor = s.kind == ShapedKind::Tensor;
            if dims.len() > 1 && !tensor {
                return false;
            }
            let src_elem = (*s.elem).clone();
            let dst_elem = match (SpirvType::try_from(&dst), &dst) {
                (Ok(SpirvType::Array { elem, .. }), _) => (*elem).clone(),
                (_, Type::Shaped(v)) => (*v.elem).clone(),
                _ => return false,
            };
            if src_elem != dst_elem && is_bool(&src_elem) {
                return false;
            }
            let shape: Vec<i64> = if tensor && dims.len() > 1 { vec![n as i64] } else { dims };
            let new_ty = if tensor { Type::tensor(&shape, dst_elem.clone()) } else { Type::vector(&shape, &vec![false; shape.len()], dst_elem.clone()) };
            let Some(mapped) = c.map(new_ty, |v| if src_elem == dst_elem { Some(v) } else { convert_scalar(v, &src_elem, &dst_elem, emulate) }) else { return false };
            (Attribute::from(mapped), dst)
        }
        _ => {
            let elem = src.element_type().clone();
            if !matches!(elem, Type::Integer { .. } | Type::Index | Type::Float(_)) {
                return false;
            }
            let Some(dst) = tc.convert(&elem) else { return false };
            let Some(v) = c.splat_value() else { return false };
            let from = if elem == Type::Index { Type::int(64) } else { elem.clone() };
            let Some(s) = (if from == dst { Some(v) } else { convert_scalar(v, &from, &dst, emulate) }) else { return false };
            (Attribute::from(Const::scalar(s, dst.clone())), dst)
        }
    };
    let v = S { rw }.constant(attr, ty);
    rw.replace_converted(op, &[v]);
    true
}

/// upstream's `convertArithRoundingModeToSPIRV`
fn rounding(m: RoundingMode) -> Option<&'static str> {
    match m {
        RoundingMode::downward => Some("RTN"),
        RoundingMode::to_nearest_even => Some("RTE"),
        RoundingMode::toward_zero => Some("RTZ"),
        RoundingMode::upward => Some("RTP"),
        RoundingMode::to_nearest_away => None,
    }
}

/// The SPIR-V comparison of an integer predicate
fn cmpi(p: CmpIPredicate) -> Pred {
    match p {
        CmpIPredicate::eq => Pred::IEq,
        CmpIPredicate::ne => Pred::INe,
        CmpIPredicate::slt => Pred::Slt,
        CmpIPredicate::sle => Pred::Sle,
        CmpIPredicate::sgt => Pred::Sgt,
        CmpIPredicate::sge => Pred::Sge,
        CmpIPredicate::ult => Pred::Ult,
        CmpIPredicate::ule => Pred::Ule,
        CmpIPredicate::ugt => Pred::Ugt,
        CmpIPredicate::uge => Pred::Uge,
    }
}

/// The SPIR-V comparison of a float predicate (ord / uno / false / true: none)
fn cmpf(p: CmpFPredicate) -> Option<Pred> {
    Some(match p {
        CmpFPredicate::oeq => Pred::FOeq,
        CmpFPredicate::ogt => Pred::FOgt,
        CmpFPredicate::oge => Pred::FOge,
        CmpFPredicate::olt => Pred::FOlt,
        CmpFPredicate::ole => Pred::FOle,
        CmpFPredicate::one => Pred::FOne,
        CmpFPredicate::ueq => Pred::FUeq,
        CmpFPredicate::ugt => Pred::FUgt,
        CmpFPredicate::uge => Pred::FUge,
        CmpFPredicate::ult => Pred::FUlt,
        CmpFPredicate::ule => Pred::FUle,
        CmpFPredicate::une => Pred::FUne,
        _ => return None,
    })
}

/// How an arith op of the usual shape lowers
#[derive(Clone, Copy)]
enum Via {
    /// booleans as a logical op, else an elementwise op (`unsigned`: one emulation would break;
    /// `wrap`: the overflow flags as decorations)
    Elementwise { boolean: Option<Pred>, to: Bin, unsigned: bool, wrap: bool },
    /// booleans as `a & ~b`, else an elementwise op
    AndNot { to: Option<Bin>, unsigned: bool },
    /// a GL / OpenCL op of two operands, booleans as a logical op
    Extended { boolean: Option<Pred>, gl: Lr, cl: Lr, unsigned: bool },
}

fn via<'a, O: ArithSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Via> {
    let e = |boolean, to, unsigned, wrap| Some(Via::Elementwise { boolean, to, unsigned, wrap });
    let x = |boolean, gl, cl, unsigned| Some(Via::Extended { boolean, gl, cl, unsigned });
    if ssa.is::<arith::AddI<'a>>(op) {
        e(Some(Pred::LNe), Bin::IAdd, false, true)
    } else if ssa.is::<arith::SubI<'a>>(op) {
        e(Some(Pred::LNe), Bin::ISub, false, true)
    } else if ssa.is::<arith::MulI<'a>>(op) {
        e(Some(Pred::LAnd), Bin::IMul, false, true)
    } else if ssa.is::<arith::DivUI<'a>>(op) {
        e(Some(Pred::LAnd), Bin::UDiv, true, false)
    } else if ssa.is::<arith::DivSI<'a>>(op) {
        e(Some(Pred::LAnd), Bin::SDiv, false, false)
    } else if ssa.is::<arith::AndI<'a>>(op) {
        e(Some(Pred::LAnd), Bin::BitAnd, false, false)
    } else if ssa.is::<arith::OrI<'a>>(op) {
        e(Some(Pred::LOr), Bin::BitOr, false, false)
    } else if ssa.is::<arith::XOrI<'a>>(op) {
        e(Some(Pred::LNe), Bin::BitXor, false, false)
    } else if ssa.is::<arith::AddF<'a>>(op) {
        e(None, Bin::FAdd, false, false)
    } else if ssa.is::<arith::SubF<'a>>(op) {
        e(None, Bin::FSub, false, false)
    } else if ssa.is::<arith::MulF<'a>>(op) {
        e(None, Bin::FMul, false, false)
    } else if ssa.is::<arith::DivF<'a>>(op) {
        e(None, Bin::FDiv, false, false)
    } else if ssa.is::<arith::RemF<'a>>(op) {
        e(None, Bin::FRem, false, false)
    } else if ssa.is::<arith::RemUI<'a>>(op) {
        Some(Via::AndNot { to: Some(Bin::UMod), unsigned: true })
    } else if ssa.is::<arith::RemSI<'a>>(op) {
        Some(Via::AndNot { to: None, unsigned: false })
    } else if ssa.is::<arith::ShLI<'a>>(op) {
        Some(Via::AndNot { to: Some(Bin::Shl), unsigned: false })
    } else if ssa.is::<arith::ShRUI<'a>>(op) {
        Some(Via::AndNot { to: Some(Bin::ShrU), unsigned: false })
    } else if ssa.is::<arith::MaxSI<'a>>(op) {
        x(Some(Pred::LAnd), Lr::GlSMax, Lr::ClSMax, false)
    } else if ssa.is::<arith::MaxUI<'a>>(op) {
        x(Some(Pred::LOr), Lr::GlUMax, Lr::ClUMax, false)
    } else if ssa.is::<arith::MinSI<'a>>(op) {
        x(Some(Pred::LOr), Lr::GlSMin, Lr::ClSMin, false)
    } else if ssa.is::<arith::MinUI<'a>>(op) {
        x(Some(Pred::LAnd), Lr::GlUMin, Lr::ClUMin, false)
    } else {
        None
    }
}

/// Lowers arith op `op` on the type converter `tc`
fn lower<'a, O: ArithSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    if ssa.is::<arith::Constant<'a>>(op) {
        rw.set_before(op);
        return constant(rw, tc, op);
    }
    let gl = tc.env.allows_cap("Shader");
    let kernel = tc.env.allows_cap("Kernel");
    let results: Vec<ValueId> = ssa.results(op).to_vec();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let orig_in: Vec<Type<'a>> = operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
    let rt = results.first().map(|r| ssa.value_type(*r).clone());
    let dst = rt.as_ref().and_then(|t| tc.convert(t));
    let fastmath = mlirformat::Registry::prop(ssa.op(op), "fastmath");
    let nnan = nnan(fastmath.as_ref());
    let (nsw, nuw) = overflow(ssa, op);
    let cmpi_p = ssa.get::<arith::CmpI<'a>>(op).map(|c| c.predicate);
    let cmpf_p = ssa.get::<arith::CmpF<'a>>(op).map(|c| c.predicate);
    let round = ssa.get::<arith::TruncF<'a>>(op).and_then(|t| t.roundingmode);
    let kind = via(ssa, op);
    rw.set_before(op);
    // the adaptor's operands
    let mut ops = Vec::new();
    for v in &operands {
        let Some(to) = tc.convert(rw.ssa().value_type(*v)) else { return false };
        ops.push(rw.materialize(*v, to));
    }
    let in_ty: Vec<Type<'a>> = ops.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    let boolean = in_ty.first().is_some_and(is_bool);
    let mut s = S { rw };
    // an unsigned op whose emulated width differs (upstream reports it)
    let emulated = |rt: &Type<'_>, dst: &Type<'_>| !matches!(rt.element_type(), Type::Index) && rt != dst;
    let v: ValueId = if let Some(k) = kind {
        let Some(dst) = dst.clone() else { return false };
        let rt = rt.clone().unwrap_or(Type::NoneType);
        match k {
            Via::Elementwise { boolean: Some(p), .. } if boolean => s.pred(p, ops[0], ops[1]),
            Via::Elementwise { to, unsigned, wrap, .. } => {
                if unsigned && emulated(&rt, &dst) {
                    return false;
                }
                let mut attrs = Vec::new();
                if wrap && tc.env.allows_ext("SPV_KHR_no_integer_wrap_decoration") {
                    if nsw {
                        attrs.push(NamedAttr { name: "no_signed_wrap".into(), value: Some(Attribute::Unit) });
                    }
                    if nuw {
                        attrs.push(NamedAttr { name: "no_unsigned_wrap".into(), value: Some(Attribute::Unit) });
                    }
                }
                s.bin(to, ops[0], ops[1], dst, attrs)
            }
            Via::AndNot { .. } if boolean => {
                let n = s.not(ops[1]);
                s.pred(Pred::LAnd, ops[0], n)
            }
            Via::AndNot { to: Some(to), unsigned } => {
                if unsigned && emulated(&rt, &dst) {
                    return false;
                }
                s.bin(to, ops[0], ops[1], dst, Vec::new())
            }
            Via::AndNot { to: None, .. } => {
                // remsi: |a| umod |b|, the sign of a (upstream's emulateSignedRemainder)
                let t = in_ty[0].clone();
                let abs = if gl { Un::GlSAbs } else if kernel { Un::ClSAbs } else { return false };
                let (la, ra) = (s.un(abs, ops[0], t.clone()), s.un(abs, ops[1], t.clone()));
                let m = s.bin(Bin::UMod, la, ra, t.clone(), Vec::new());
                let pos = s.pred(Pred::IEq, ops[0], la);
                let neg = s.un(Un::SNeg, m, t);
                s.select(pos, m, neg)
            }
            Via::Extended { boolean: Some(p), .. } if boolean => s.pred(p, ops[0], ops[1]),
            Via::Extended { gl: g, cl, unsigned, .. } => {
                if unsigned && emulated(&rt, &dst) {
                    return false;
                }
                let to = if gl { g } else if kernel { cl } else { return false };
                s.lr(to, ops[0], ops[1], dst)
            }
        }
    } else if s.rw.ssa().is::<arith::ShRSI<'a>>(op) {
        let Some(dst) = dst else { return false };
        if boolean { ops[0] } else { s.bin(Bin::ShrS, ops[0], ops[1], dst, Vec::new()) }
    } else if s.rw.ssa().is::<arith::NegF<'a>>(op) {
        let Some(dst) = dst else { return false };
        s.un(Un::FNeg, ops[0], dst)
    } else if s.rw.ssa().is::<arith::MaximumF<'a>>(op) || s.rw.ssa().is::<arith::MinimumF<'a>>(op) {
        let Some(dst) = dst else { return false };
        let max = s.rw.ssa().is::<arith::MaximumF<'a>>(op);
        let to = match (gl, kernel, max) {
            (true, _, true) => Lr::GlFMax,
            (true, _, false) => Lr::GlFMin,
            (false, true, true) => Lr::ClFMax,
            (false, true, false) => Lr::ClFMin,
            _ => return false,
        };
        let m = s.lr(to, ops[0], ops[1], dst);
        if nnan {
            m
        } else {
            let (l, r) = (s.is_nan(ops[0]), s.is_nan(ops[1]));
            let s1 = s.select(l, ops[0], m);
            s.select(r, ops[1], s1)
        }
    } else if s.rw.ssa().is::<arith::MaxNumF<'a>>(op) || s.rw.ssa().is::<arith::MinNumF<'a>>(op) {
        let Some(dst) = dst else { return false };
        let max = s.rw.ssa().is::<arith::MaxNumF<'a>>(op);
        let to = match (gl, kernel, max) {
            (true, _, true) => Lr::GlNMax,
            (true, _, false) => Lr::GlNMin,
            (false, true, true) => Lr::ClFMax,
            (false, true, false) => Lr::ClFMin,
            _ => return false,
        };
        s.lr(to, ops[0], ops[1], dst)
    } else if s.rw.ssa().is::<arith::Select<'a>>(op) {
        s.select(ops[0], ops[1], ops[2])
    } else if let Some(p) = cmpi_p {
        let src = orig_in[0].clone();
        if is_bool(&src) {
            match p {
                CmpIPredicate::eq => s.pred(Pred::LEq, ops[0], ops[1]),
                CmpIPredicate::ne => s.pred(Pred::LNe, ops[0], ops[1]),
                CmpIPredicate::uge | CmpIPredicate::ugt | CmpIPredicate::ule | CmpIPredicate::ult => {
                    // through i32 (an arith.cmpi the conversion then lowers)
                    let i32t = match &in_ty[0] {
                        Type::Shaped(v) => Type::vector(&v.dims().unwrap_or_default(), &vec![false; v.dims().map_or(0, |d| d.len())], Type::int(32)),
                        _ => Type::int(32),
                    };
                    let ext = |s: &mut S<'_, '_, 'a, O>, v: ValueId| {
                        let in_ty = s.ty(v);
                        s.rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input: v, in_ty, out: i32t.clone() }, Vec::new(), None))
                    };
                    let (l, r) = (ext(&mut s, ops[0]), ext(&mut s, ops[1]));
                    let result = i32t.i1_like();
                    s.rw.put(arith::CmpI { predicate: p, ..Default::default() }, arith::CmpI::state(arith::CmpIParts { lhs: l, rhs: r, ty: i32t.clone(), result }, Vec::new(), None))
                }
                _ => return false,
            }
        } else {
            let Some(d) = tc.convert(&src) else { return false };
            let unsigned = matches!(p, CmpIPredicate::ult | CmpIPredicate::ule | CmpIPredicate::ugt | CmpIPredicate::uge);
            if unsigned && !matches!(src.element_type(), Type::Index) && src != d && !same_bitwidth(&src, &d) {
                return false;
            }
            s.pred(cmpi(p), ops[0], ops[1])
        }
    } else if let Some(p) = cmpf_p {
        match p {
            CmpFPredicate::ord | CmpFPredicate::uno if kernel => s.pred(if p == CmpFPredicate::ord { Pred::Ord } else { Pred::Unord }, ops[0], ops[1]),
            CmpFPredicate::ord | CmpFPredicate::uno => {
                let Some(t) = rt.clone() else { return false };
                if nnan {
                    let Some(c) = s.int(&t, i128::from(p == CmpFPredicate::ord)) else { return false };
                    c
                } else {
                    let (l, r) = (s.is_nan(ops[0]), s.is_nan(ops[1]));
                    let either = s.pred(Pred::LOr, l, r);
                    if p == CmpFPredicate::ord { s.not(either) } else { either }
                }
            }
            _ => {
                let Some(to) = cmpf(p) else { return false };
                s.pred(to, ops[0], ops[1])
            }
        }
    } else if s.rw.ssa().is::<arith::AddUIExtended<'a>>(op) || s.rw.ssa().is::<arith::SubUIExtended<'a>>(op) {
        let to = if s.rw.ssa().is::<arith::AddUIExtended<'a>>(op) { Ext::AddCarry } else { Ext::SubBorrow };
        let t = in_ty[0].clone();
        let r = s.ext(to, ops[0], ops[1]);
        let value = s.extract(r, 0, t.clone());
        let flag = s.extract(r, 1, t.clone());
        let Some(one) = s.int(&t, 1) else { return false };
        let flag = s.pred(Pred::IEq, flag, one);
        s.rw.replace_converted(op, &[value, flag]);
        return true;
    } else if s.rw.ssa().is::<arith::MulSIExtended<'a>>(op) || s.rw.ssa().is::<arith::MulUIExtended<'a>>(op) {
        let to = if s.rw.ssa().is::<arith::MulSIExtended<'a>>(op) { Ext::SMulExt } else { Ext::UMulExt };
        let t = in_ty[0].clone();
        let r = s.ext(to, ops[0], ops[1]);
        let low = s.extract(r, 0, t.clone());
        let high = s.extract(r, 1, t);
        s.rw.replace_converted(op, &[low, high]);
        return true;
    } else {
        // the casts
        let Some(dst) = dst else { return false };
        let src = in_ty[0].clone();
        let orig = orig_in[0].clone();
        let rt = rt.unwrap_or(Type::NoneType);
        let bool_to_value = |s: &mut S<'_, '_, 'a, O>| -> Option<ValueId> {
            let (zero, one) = (s.int(&dst, 0)?, s.int(&dst, 1)?);
            Some(s.select(ops[0], one, zero))
        };
        let shift_or_mask = |s: &mut S<'_, '_, 'a, O>, signed: bool, from_bits: u32, to_bits: u32, x: ValueId, t: &Type<'a>| -> Option<ValueId> {
            if signed {
                let by = s.int(t, i128::from(to_bits - from_bits))?;
                let l = s.bin(Bin::Shl, x, by, t.clone(), Vec::new());
                Some(s.bin(Bin::ShrS, l, by, t.clone(), Vec::new()))
            } else {
                let mask = s.int(t, (1i128 << from_bits) - 1)?;
                Some(s.bin(Bin::BitAnd, x, mask, t.clone(), Vec::new()))
            }
        };
        let typecast = |s: &mut S<'_, '_, 'a, O>, to: Cast, attrs: Vec<NamedAttr<'a>>| -> Option<ValueId> {
            if is_bool(&src) || is_bool(&dst) {
                return None;
            }
            Some(if dst == src { ops[0] } else { s.cast(to, ops[0], dst.clone(), attrs) })
        };
        let r = if s.rw.ssa().is::<arith::ExtUI<'a>>(op) {
            if boolean {
                bool_to_value(&mut s)
            } else if dst == src {
                shift_or_mask(&mut s, false, elem_width(&orig), 0, ops[0], &dst)
            } else {
                Some(s.cast(Cast::UConvert, ops[0], dst.clone(), Vec::new()))
            }
        } else if s.rw.ssa().is::<arith::ExtSI<'a>>(op) {
            if boolean {
                let w = elem_width(&dst);
                let all = if w >= 128 { -1 } else { (1i128 << w) - 1 };
                match (s.int(&dst, all), s.int(&dst, 0)) {
                    (Some(a), Some(z)) => Some(s.select(ops[0], a, z)),
                    _ => None,
                }
            } else if dst == src {
                shift_or_mask(&mut s, true, elem_width(&orig), elem_width(&rt), ops[0], &dst)
            } else {
                Some(s.cast(Cast::SConvert, ops[0], dst.clone(), Vec::new()))
            }
        } else if s.rw.ssa().is::<arith::TruncI<'a>>(op) {
            if is_bool(&dst) {
                let one = s.int(&src, 1);
                match (one, s.int(&dst, 0), s.int(&dst, 1)) {
                    (Some(m), Some(z), Some(o)) => {
                        let masked = s.bin(Bin::BitAnd, ops[0], m, src.clone(), Vec::new());
                        let is_one = s.pred(Pred::IEq, masked, m);
                        Some(s.select(is_one, o, z))
                    }
                    _ => None,
                }
            } else if dst == src {
                shift_or_mask(&mut s, false, elem_width(&rt), 0, ops[0], &dst)
            } else {
                Some(s.cast(Cast::SConvert, ops[0], dst.clone(), Vec::new()))
            }
        } else if s.rw.ssa().is::<arith::UIToFP<'a>>(op) || s.rw.ssa().is::<arith::SIToFP<'a>>(op) {
            let signed = s.rw.ssa().is::<arith::SIToFP<'a>>(op);
            if boolean {
                if signed { None } else { bool_to_value(&mut s) }
            } else {
                let (ob, cb) = (elem_width(&orig), elem_width(&src));
                let to = if signed { Cast::SToF } else { Cast::UToF };
                let x = if ob >= cb { Some(ops[0]) } else { shift_or_mask(&mut s, signed, ob, cb, ops[0], &src) };
                x.map(|x| s.cast(to, x, dst.clone(), Vec::new()))
            }
        } else if s.rw.ssa().is::<arith::IndexCast<'a>>(op) {
            if is_bool(&rt) {
                s.int(&src, 0).map(|z| s.pred(Pred::INe, z, ops[0]))
            } else if boolean {
                bool_to_value(&mut s)
            } else {
                typecast(&mut s, Cast::SConvert, Vec::new())
            }
        } else if s.rw.ssa().is::<arith::IndexCastUI<'a>>(op) {
            typecast(&mut s, Cast::UConvert, Vec::new())
        } else if s.rw.ssa().is::<arith::Bitcast<'a>>(op) {
            typecast(&mut s, Cast::Bitcast, Vec::new())
        } else if s.rw.ssa().is::<arith::FPToUI<'a>>(op) {
            typecast(&mut s, Cast::FToU, Vec::new())
        } else if s.rw.ssa().is::<arith::FPToSI<'a>>(op) {
            typecast(&mut s, Cast::FToS, Vec::new())
        } else if s.rw.ssa().is::<arith::ExtF<'a>>(op) {
            typecast(&mut s, Cast::FConvert, Vec::new())
        } else if s.rw.ssa().is::<arith::TruncF<'a>>(op) {
            let attrs = match round.map(rounding) {
                None => Vec::new(),
                Some(Some(m)) => vec![NamedAttr { name: "fp_rounding_mode".into(), value: Some(Attribute::dialect("spirv.fp_rounding_mode", &format!("<{m}>"))) }],
                Some(None) => return false,
            };
            typecast(&mut s, Cast::FConvert, attrs)
        } else {
            None
        };
        let Some(r) = r else { return false };
        r
    };
    s.rw.replace_converted(op, &[v]);
    true
}

/// The lowering of arith's ops, on options `C`
pub struct ArithToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: ArithSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for ArithToSpirv<C> {
    const NAME: &'static str = "ArithToSpirv";

    fn matches(op: &O) -> bool {
        mlirformat::Embed::<arith::ArithDialect<'a>>::as_dialect(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, &tc, op)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (ArithToSpirv<C>, ());

fn run<'a, O: ArithSpirvRegistry<'a>, C: SpirvConfig>(ssa: &mut SSA<'a, O>, op: OpId) -> Result<(), Error> {
    let patterns: Selection<'a, O, PatternsOf<C>> = Selection::all();
    apply_type_conversion::<O, _, (), (InDialect<arith::ArithDialect<'a>>, ())>(ssa, op, &patterns)
}

/// `convert-arith-to-spirv`, on any op: arith illegal
pub struct ConvertArithToSpirv;

impl<'a, O: ArithSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertArithToSpirv {
    const NAME: &'static str = "convert-arith-to-spirv";
    const OPTIONS: &'static [&'static str] = &["emulate-lt-32-bit-scalar-types", "emulate-unsupported-float-types"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        match (options.flag("emulate-lt-32-bit-scalar-types", true)?, options.flag("emulate-unsupported-float-types", true)?) {
            (true, true) => run::<O, SpirvEmulation<true, true>>(ssa, op),
            (true, false) => run::<O, SpirvEmulation<true, false>>(ssa, op),
            (false, true) => run::<O, SpirvEmulation<false, true>>(ssa, op),
            (false, false) => run::<O, SpirvEmulation<false, false>>(ssa, op),
        }
    }
}
