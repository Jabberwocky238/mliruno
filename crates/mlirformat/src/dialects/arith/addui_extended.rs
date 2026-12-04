use super::*;

#[mlir::op("arith.addui_extended", format = "$lhs `,` $rhs attr-dict `:` type($sum) `,` type($overflow)", results(sum, overflow), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct AddUIExtended<'a> {
    #[slot(sum)]
    pub lhs: ValueId,
    #[slot(sum)]
    pub rhs: ValueId,
    pub sum: Type<'a>,
    pub overflow: Type<'a>,
}
