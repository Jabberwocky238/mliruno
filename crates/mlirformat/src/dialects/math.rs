use crate::Attribute;
use crate::Type;
use crate::ValueId;
use crate::mlir;

macro_rules! unary_f {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub operand: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! binary_f {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub lhs: ValueId,
            #[slot(result)]
            pub rhs: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! unary_i {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$operand attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub operand: ValueId,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! classify {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(ty)]
            pub operand: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            pub ty: Type<'a>,
            #[dtype(i1 = ty)]
            pub result: Type<'a>,
        }
    )*};
}

unary_f! {
    AbsF = "math.absf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], AcosOp = "math.acos" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], AcoshOp = "math.acosh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], AsinOp = "math.asin" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], AsinhOp = "math.asinh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    AtanOp = "math.atan" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], AtanhOp = "math.atanh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CbrtOp = "math.cbrt" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CeilOp = "math.ceil" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CosOp = "math.cos" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    CoshOp = "math.cosh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], ErfOp = "math.erf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], ErfcOp = "math.erfc" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], ExpOp = "math.exp" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], Exp2Op = "math.exp2" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    ExpM1Op = "math.expm1" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], FloorOp = "math.floor" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], LogOp = "math.log" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], Log10Op = "math.log10" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], Log1pOp = "math.log1p" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    Log2Op = "math.log2" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], RoundOp = "math.round" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], RoundEvenOp = "math.roundeven" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], RsqrtOp = "math.rsqrt" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], SinOp = "math.sin" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    SinhOp = "math.sinh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], SqrtOp = "math.sqrt" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], TanOp = "math.tan" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], TanhOp = "math.tanh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], TruncOp = "math.trunc" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
}

binary_f! { Atan2Op = "math.atan2" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CopySignOp = "math.copysign" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], PowFOp = "math.powf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()] }

unary_i! { AbsIOp = "math.absi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CountLeadingZerosOp = "math.ctlz" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CountTrailingZerosOp = "math.cttz" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CtPopOp = "math.ctpop" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()] }

classify! { IsFiniteOp = "math.isfinite" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects()], IsInfOp = "math.isinf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects()], IsNaNOp = "math.isnan" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects()], IsNormalOp = "math.isnormal" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects()] }

#[mlir::op("math.ipowi", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct IPowIOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[mlir::op("math.fpowi", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs) `,` type($rhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct FPowIOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
    pub rhs_ty: Type<'a>,
}

#[mlir::op("math.fma", format = "$a `,` $b `,` $c ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct FmaOp<'a> {
    #[slot(result)]
    pub a: ValueId,
    #[slot(result)]
    pub b: ValueId,
    #[slot(result)]
    pub c: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub roundingmode: Option<crate::arith::RoundingMode>,
    pub result: Type<'a>,
}

#[mlir::op("math.sincos", format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)", results(sin, cos), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct SincosOp<'a> {
    #[slot(sin)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub sin: Type<'a>,
    #[dtype(eq = sin)]
    pub cos: Type<'a>,
}

#[mlir::op("math.clampf", format = "$operand `to` ` ` `[` $min `,` $max `]` (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct ClampFOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    #[slot(result)]
    pub min: ValueId,
    #[slot(result)]
    pub max: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[mlir::dialect(
    "math",
    ops = [AbsF, AcosOp, AcoshOp, AsinOp, AsinhOp, AtanOp, AtanhOp, CbrtOp, CeilOp, CosOp, CoshOp, ErfOp, ErfcOp, ExpOp, Exp2Op, ExpM1Op, FloorOp, LogOp, Log10Op, Log1pOp, Log2Op, RoundOp, RoundEvenOp, RsqrtOp, SinOp, SinhOp, SqrtOp, TanOp, TanhOp, TruncOp, Atan2Op, CopySignOp, PowFOp, AbsIOp, CountLeadingZerosOp, CountTrailingZerosOp, CtPopOp, IsFiniteOp, IsInfOp, IsNaNOp, IsNormalOp, IPowIOp, FPowIOp, FmaOp, SincosOp, ClampFOp],
    dependents = ["arith"],
    materializer
)]
pub struct MathDialect;
