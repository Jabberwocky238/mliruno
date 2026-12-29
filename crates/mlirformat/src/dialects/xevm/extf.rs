use super::*;

use mlircontext::Attr;

/// Floating point extension from f8/bf8/f4 to f16/bf16
#[mlir::op(
    "xevm.extf",
    format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<XeVM_NarrowInt>(src), AnyTypeOf<XeVM_HalfFloat>(dst), XevmExtf(src, dst))
)]
pub struct ExtfOp {
    pub src: ValueId,
    #[attr(dialect = "xevm<ext_src_etype")]
    pub src_etype: Attr,
    #[attr(dialect = "xevm<ext_dst_etype")]
    pub dst_etype: Attr,
    pub dst: Ty,
}
