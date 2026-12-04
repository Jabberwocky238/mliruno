//! The llvm ops the one-to-one lowerings make, typed: each target struct's [`LlvmTarget`] makes it
//! from the converted operands, the result type and the attributes carried over.

use alloc::boxed::Box;

use mlirformat::{llvm, Attribute, Op, Type};

use crate::{Body, ValueId};

/// What a lowering carries over from the op it lowers into the llvm op
#[derive(Clone, Default)]
pub struct LlvmAttrs<'a> {
    /// llvm's `fastmathFlags`
    pub fastmath: Option<Attribute<'a>>,
    /// llvm's `overflowFlags`
    pub overflow: Option<Attribute<'a>>,
    pub exact: bool,
    pub non_neg: bool,
    /// A constant's value
    pub value: Option<Attribute<'a>>,
    /// A constrained intrinsic's rounding and exceptions
    pub rounding: Option<(llvm::RoundingMode, llvm::FPExceptionBehavior)>,
}

/// An llvm op made from the converted operands, the result type and the carried attributes
pub type MakeLlvm<'a> = fn(&Body<'a>, &[ValueId], Type<'a>, &LlvmAttrs<'a>) -> Box<dyn Op<'a> + 'a>;

/// How a lowering makes one llvm op struct
#[derive(Clone, Copy)]
pub struct LlvmTarget<'a> {
    pub make: MakeLlvm<'a>,
}

impl<'a> LlvmTarget<'a> {
    pub fn make(&self, body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &LlvmAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        (self.make)(body, operands, ty, attrs)
    }
}

/// An llvm op struct a lowering makes: how
pub trait LlvmMapTo<'a> {
    const TARGET: LlvmTarget<'a>;
}

/// The [`LlvmTarget`] of the llvm op struct `$op` (`llvm::AddOp`)
#[macro_export]
macro_rules! map_target {
    ($($op:ident)::+) => {
        <$($op)::+<'_> as $crate::LlvmMapTo<'_>>::TARGET
    };
}

// impls: generated below

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::AddOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], overflow_flags: attrs.overflow.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::AddrSpaceCastOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::AndOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { lhs: operands[0], rhs: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::AShrOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], is_exact: attrs.exact, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::BitcastOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FAddOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FDivOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FMulOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FNegOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { operand: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FPExtOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { arg: operands[0], fastmath_flags: attrs.fastmath.clone(), arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FPToSIOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FPToUIOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FPTruncOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { arg: operands[0], fastmath_flags: attrs.fastmath.clone(), arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FRemOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FSubOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ACosOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ASinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ATanOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ATan2Op<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FCeilOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::CopySignOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::CosOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::CoshOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::CtPopOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { in_: operands[0], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ExpOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::Exp2Op<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstrainedFAddIntr<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { arg_0: operands[0], arg_1: operands[1], roundingmode: attrs.rounding.expect("a rounding mode").0, fp_exception_behavior: attrs.rounding.expect("a rounding mode").1, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstrainedFDivIntr<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { arg_0: operands[0], arg_1: operands[1], roundingmode: attrs.rounding.expect("a rounding mode").0, fp_exception_behavior: attrs.rounding.expect("a rounding mode").1, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstrainedFMAIntr<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { arg_0: operands[0], arg_1: operands[1], arg_2: operands[2], roundingmode: attrs.rounding.expect("a rounding mode").0, fp_exception_behavior: attrs.rounding.expect("a rounding mode").1, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstrainedFMulIntr<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { arg_0: operands[0], arg_1: operands[1], roundingmode: attrs.rounding.expect("a rounding mode").0, fp_exception_behavior: attrs.rounding.expect("a rounding mode").1, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstrainedFPTruncIntr<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { arg_0: operands[0], roundingmode: attrs.rounding.expect("a rounding mode").0, fp_exception_behavior: attrs.rounding.expect("a rounding mode").1, arg_0_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstrainedFSubIntr<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { arg_0: operands[0], arg_1: operands[1], roundingmode: attrs.rounding.expect("a rounding mode").0, fp_exception_behavior: attrs.rounding.expect("a rounding mode").1, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FAbsOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FFloorOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FMAOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], c: operands[2], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::LogOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::Log10Op<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::Log2Op<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::MaximumOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::MaxNumOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::MinimumOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::MinNumOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::PowOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { a: operands[0], b: operands[1], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::PowIOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { val: operands[0], power: operands[1], fastmath_flags: attrs.fastmath.clone(), val_ty: body[operands[0]].ty.clone(), power_ty: body[operands[1]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::RoundOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::RoundEvenOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SinhOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SMaxOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { a: operands[0], b: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SMinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { a: operands[0], b: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SqrtOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::TanOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::TanhOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::FTruncOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { in_: operands[0], fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::UMaxOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { a: operands[0], b: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::UMinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { a: operands[0], b: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::IntToPtrOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::LShrOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], is_exact: attrs.exact, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ConstantOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, _, ty, attrs| Box::new(Self { value: attrs.value.clone().expect("a constant value"), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::MulOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], overflow_flags: attrs.overflow.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::OrOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { lhs: operands[0], rhs: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::PtrToIntOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SDivOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], is_exact: attrs.exact, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SelectOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { condition: operands[0], true_value: operands[1], false_value: operands[2], fastmath_flags: attrs.fastmath.clone(), condition_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SExtOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ShlOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], overflow_flags: attrs.overflow.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SIToFPOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { arg: operands[0], arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SRemOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { lhs: operands[0], rhs: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::SubOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], overflow_flags: attrs.overflow.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::TruncOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { arg: operands[0], overflow_flags: attrs.overflow.clone(), arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::UDivOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, attrs| Box::new(Self { lhs: operands[0], rhs: operands[1], is_exact: attrs.exact, res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::UIToFPOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { arg: operands[0], non_neg: attrs.non_neg, arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::URemOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { lhs: operands[0], rhs: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::XOrOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |_, operands, ty, _| Box::new(Self { lhs: operands[0], rhs: operands[1], res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::ZExtOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { arg: operands[0], non_neg: attrs.non_neg, arg_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceAddOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceAndOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceFAddOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceFMaxOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceFMinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceFMulOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceMulOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceOrOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceSMaxOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceSMinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceUMaxOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceUMinOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::VPReduceXorOp<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { satrt_value: operands[0], val: operands[1], mask: operands[2], evl: operands[3], satrt_value_ty: body[operands[0]].ty.clone(), val_ty: body[operands[1]].ty.clone(), mask_ty: body[operands[2]].ty.clone(), evl_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_add<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_and<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_fadd<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { start_value: operands[0], input: operands[1], fastmath_flags: attrs.fastmath.clone(), start_value_ty: body[operands[0]].ty.clone(), input_ty: body[operands[1]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_fmax<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_fmaximum<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_fmin<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_fminimum<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), fastmath_flags: attrs.fastmath.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_fmul<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, attrs| Box::new(Self { start_value: operands[0], input: operands[1], fastmath_flags: attrs.fastmath.clone(), start_value_ty: body[operands[0]].ty.clone(), input_ty: body[operands[1]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_mul<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_or<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_smax<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_smin<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_umax<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_umin<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}

impl<'a> LlvmMapTo<'a> for mlirformat::llvm::vector_reduce_xor<'a> {
    const TARGET: LlvmTarget<'a> = LlvmTarget {
        make: |body, operands, ty, _| Box::new(Self { in_: operands[0], in_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }),
    };
}
