use crate::Attribute;
use crate::Type;
use crate::ValueId;
use crate::mlir;





#[mlir::op("complex.conj", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct ConjOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.cos", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct CosOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.exp", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct ExpOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.expm1", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct Expm1Op<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.log", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct LogOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.log1p", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct Log1pOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.neg", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct NegOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.rsqrt", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct RsqrtOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.sign", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct SignOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.sin", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct SinOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.sqrt", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct SqrtOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.tan", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct TanOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
#[mlir::op("complex.tanh", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct TanhOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}


#[mlir::op("complex.re", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects())]
pub struct ReOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(el = ty)]
    pub result: Type<'a>,
}
#[mlir::op("complex.im", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects())]
pub struct ImOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(el = ty)]
    pub result: Type<'a>,
}
#[mlir::op("complex.abs", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects())]
pub struct AbsOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(el = ty)]
    pub result: Type<'a>,
}
#[mlir::op("complex.angle", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects())]
pub struct AngleOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(el = ty)]
    pub result: Type<'a>,
}


#[mlir::op("complex.add", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct AddOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
#[mlir::op("complex.sub", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct SubOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
#[mlir::op("complex.mul", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct MulOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
#[mlir::op("complex.div", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct DivOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
#[mlir::op("complex.pow", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct PowOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
#[mlir::op("complex.atan2", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects())]
pub struct Atan2Op<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}


#[mlir::op("complex.eq", format = "$lhs `,` $rhs attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects())]
pub struct EqualOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
#[mlir::op("complex.neq", format = "$lhs `,` $rhs attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects())]
pub struct NotEqualOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}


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
