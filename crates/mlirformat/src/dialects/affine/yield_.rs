use super::*;

/// `affine.yield [%v, .. : t, ..]`：affine.for / if / parallel 的终结符
#[mlir::op(
    "affine.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, MemRefsNormalizable, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    #[slot(types)]
    pub operands: Vec<ValueId>,
    pub types: Vec<Type<'static>>,
}
