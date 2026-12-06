use super::*;

#[mlir::op(
    "func.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, MemRefsNormalizable, ReturnLike)
)]
pub struct Return {
    #[slot(types)]
    pub operands: Vec<ValueId>,
    pub types: Vec<Type<'static>>,
}
