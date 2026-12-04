use super::*;

#[mlir::op("complex.create", format = "$real `,` $imaginary attr-dict `:` type($complex)", results(complex), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Float, K::Float]))]
pub struct CreateOp<'a> {
    #[slot(elem)]
    pub real: ValueId,
    #[slot(elem)]
    pub imaginary: ValueId,
    #[dtype(el = complex)]
    pub elem: Type<'a>,
    pub complex: Type<'a>,
}
