use crate::Attribute;
use crate::Type;
use crate::ValueId;
use crate::mlir;

macro_rules! unary {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(ty)]
            pub complex: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            pub ty: Type<'a>,
        }
    )*};
}

macro_rules! part {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(ty)]
            pub complex: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            pub ty: Type<'a>,
            #[dtype(el = ty)]
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! binary {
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

macro_rules! compare {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$lhs `,` $rhs attr-dict `:` type($lhs)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(ty)]
            pub lhs: ValueId,
            #[slot(ty)]
            pub rhs: ValueId,
            pub ty: Type<'a>,
            #[dtype(is = i1)]
            pub result: Type<'a>,
        }
    )*};
}

unary! {
    ConjOp = "complex.conj" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], CosOp = "complex.cos" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], ExpOp = "complex.exp" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], Expm1Op = "complex.expm1" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], LogOp = "complex.log" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()],
    Log1pOp = "complex.log1p" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], NegOp = "complex.neg" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], RsqrtOp = "complex.rsqrt" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], SignOp = "complex.sign" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], SinOp = "complex.sin" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()],
    SqrtOp = "complex.sqrt" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], TanOp = "complex.tan" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], TanhOp = "complex.tanh" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()],
}

part! { ReOp = "complex.re" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects()], ImOp = "complex.im" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects()], AbsOp = "complex.abs" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects()], AngleOp = "complex.angle" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects()] }

binary! {
    AddOp = "complex.add" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], SubOp = "complex.sub" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], MulOp = "complex.mul" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], DivOp = "complex.div" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()], PowOp = "complex.pow" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()],
    Atan2Op = "complex.atan2" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects()],
}

compare! { EqualOp = "complex.eq" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects()], NotEqualOp = "complex.neq" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects()] }

#[mlir::op("complex.constant", format = "$value attr-dict `:` type($complex)", results(complex), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub complex: Type<'a>,
}

#[mlir::op("complex.create", format = "$real `,` $imaginary attr-dict `:` type($complex)", results(complex), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CreateOp<'a> {
    #[slot(elem)]
    pub real: ValueId,
    #[slot(elem)]
    pub imaginary: ValueId,
    #[dtype(el = complex)]
    pub elem: Type<'a>,
    pub complex: Type<'a>,
}

#[mlir::op("complex.bitcast", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct BitcastOp<'a> {
    #[slot(in_ty)]
    pub operand: ValueId,
    pub in_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("complex.powi", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result) `,` type($rhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape), effects())]
pub struct PowiOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
    pub rhs_ty: Type<'a>,
}

#[mlir::dialect(
    "complex",
    ops = [ConjOp, CosOp, ExpOp, Expm1Op, LogOp, Log1pOp, NegOp, RsqrtOp, SignOp, SinOp, SqrtOp, TanOp, TanhOp, ReOp, ImOp, AbsOp, AngleOp, AddOp, SubOp, MulOp, DivOp, PowOp, Atan2Op, EqualOp, NotEqualOp, ConstantOp, CreateOp, BitcastOp, PowiOp],
    dependents = ["arith"],
    materializer
)]
pub struct ComplexDialect;
