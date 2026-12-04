use super::*;

#[mlir::op("arith.mulsi_extended", format = "$lhs `,` $rhs attr-dict `:` type($lhs)", results(low, high), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct MulSIExtended<'a> {
    #[slot(low)]
    pub lhs: ValueId,
    #[slot(low)]
    pub rhs: ValueId,
    pub low: Type<'a>,
    #[dtype(eq = low)]
    pub high: Type<'a>,
}
