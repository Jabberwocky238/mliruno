use super::*;

/// 结果是每个 `retained` 一个 `i1`
#[mlir::op(
    "bufferization.dealloc",
    format = "(` ``(` $memrefs^ `:` type($memrefs) `)` `if` ` ` `(` $conditions `)` )? (`retain` ` ` `(` $retained^ `:` type($retained) `)` )? attr-dict",
    traits(AttrSizedOperandSegments)
)]
pub struct DeallocOp {
    pub memrefs: Vec<ValueId>,
    #[dtype(is = i1)]
    pub conditions: Vec<ValueId>,
    pub retained: Vec<ValueId>,
    #[dtype(is = i1)]
    pub updated_conditions: Vec<Type<'static>>,
}
