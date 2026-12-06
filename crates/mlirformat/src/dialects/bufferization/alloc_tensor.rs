use super::*;

/// MLIR 里是手写的 parse/print，与下面的声明式格式等价（`memory_space` 不在格式里，随 attr-dict 出现）
#[mlir::op(
    "bufferization.alloc_tensor",
    format = "`(` $dynamic_sizes `)` (`copy` `(` $copy^ `)`)? (`size_hint` `=` $size_hint^)? attr-dict `:` type($result)",
    traits(AttrSizedOperandSegments, AllTypesMatch(copy, result), AllTypesMatch(dynamic_sizes, size_hint))
)]
pub struct AllocTensorOp {
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    pub copy: Option<ValueId>,
    pub size_hint: Option<ValueId>,
    pub memory_space: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
