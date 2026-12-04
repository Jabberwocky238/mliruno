use super::*;

#[mlir::op("func.return", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FuncOp], IsTerminator, MemRefsNormalizable, ReturnLike), effects())]
pub struct Return<'a> {
    #[slot(types)]
    pub operands: Vec<ValueId>,
    pub types: Vec<Type<'a>>,
}
