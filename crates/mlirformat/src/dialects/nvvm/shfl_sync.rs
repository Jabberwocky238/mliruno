use super::*;

/// NVVM Dialect Op for shfl.sync
#[mlir::op(
    "nvvm.shfl.sync",
    format = "$kind $thread_mask `,` $val `,` $offset `,` $mask_and_clamp attr-dict `:` type($val) `->` type($res)",
    traits(AnyAttrOf<(NVVM_ShflKindAttr,)>(kind), AnyTypeOf<(I32, F32, LLVMStructType)>(res), I32(thread_mask), AnyTypeOf<(I32, F32)>(val), I32(offset, mask_and_clamp), Shfl(val, return_value_and_is_valid, res))
)]
pub struct ShflOp {
    #[dtype(is = i32)]
    pub thread_mask: ValueId,
    pub val: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub mask_and_clamp: ValueId,
    #[attr(dialect = "nvvm<shfl_kind")]
    pub kind: Attribute<'static>,
    pub return_value_and_is_valid: bool,
    pub res: Type<'static>,
}
