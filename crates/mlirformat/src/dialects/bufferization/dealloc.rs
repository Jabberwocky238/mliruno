use super::*;

/// 结果是每个 `retained` 一个 `i1`
#[mlir::op(
    "bufferization.dealloc",
    format = "(` ``(` $memrefs^ `:` type($memrefs) `)` `if` ` ` `(` $conditions `)` )? (`retain` ` ` `(` $retained^ `:` type($retained) `)` )? attr-dict",
    results(updated_conditions),
    traits(AttrSizedOperandSegments)
)]
pub struct DeallocOp {
    #[slot(memrefs_ty)]
    pub memrefs: Vec<ValueId>,
    #[slot(conditions_ty)]
    pub conditions: Vec<ValueId>,
    #[slot(retained_ty)]
    pub retained: Vec<ValueId>,
    pub memrefs_ty: Vec<Type<'static>>,
    #[dtype(is = i1)]
    pub conditions_ty: Vec<Type<'static>>,
    pub retained_ty: Vec<Type<'static>>,
    #[dtype(is = i1)]
    pub updated_conditions: Vec<Type<'static>>,
}
