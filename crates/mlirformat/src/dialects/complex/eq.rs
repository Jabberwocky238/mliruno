use super::*;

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
