use super::*;

#[mlir::op("complex.neq", format = "$lhs `,` $rhs attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects(), kinds(results = [K::Integer]))]
pub struct NotEqualOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
