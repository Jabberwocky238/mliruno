use super::*;

/// MLIR 里是手写的 parse/print，与下面的声明式格式等价（`memory_space` 不在格式里，随 attr-dict 出现）
#[mlir::op(
    "bufferization.alloc_tensor",
    format = "`(` $dynamic_sizes `)` (`copy` `(` $copy^ `)`)? (`size_hint` `=` $size_hint^)? attr-dict `:` type($result)",
    results(result),
    traits(AttrSizedOperandSegments)
)]
pub struct AllocTensorOp {
    #[slot(index_ty)]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(result)]
    pub copy: Option<ValueId>,
    #[slot(index_ty)]
    pub size_hint: Option<ValueId>,
    pub memory_space: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    pub result: Type<'static>,
}
