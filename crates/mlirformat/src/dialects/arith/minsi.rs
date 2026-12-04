use super::*;

#[mlir::op("arith.minsi", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct MinSI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
