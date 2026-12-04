use super::*;

#[mlir::op("complex.bitcast", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct BitcastOp<'a> {
    #[slot(in_ty)]
    pub operand: ValueId,
    pub in_ty: Type<'a>,
    pub result: Type<'a>,
}
