use super::*;

/// Floating point extension from f8/bf8/f4 to f16/bf16
#[mlir::op(
    "xevm.extf",
    format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<XeVM_NarrowInt>(src), AnyTypeOf<XeVM_HalfFloat>(dst), XevmExtf(src, dst))
)]
pub struct ExtfOp {
    pub src: ValueId,
    pub src_etype: ExtfSrcElemType,
    pub dst_etype: ExtfDstElemType,
    pub dst: Ty,
}
