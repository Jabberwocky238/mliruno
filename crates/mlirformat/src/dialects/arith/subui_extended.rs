use super::*;

#[mlir::op("arith.subui_extended", format = "$lhs `,` $rhs attr-dict `:` type($diff) `,` type($borrow)", results(diff, borrow), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct SubUIExtended<'a> {
    #[slot(diff)]
    pub lhs: ValueId,
    #[slot(diff)]
    pub rhs: ValueId,
    pub diff: Type<'a>,
    pub borrow: Type<'a>,
}
