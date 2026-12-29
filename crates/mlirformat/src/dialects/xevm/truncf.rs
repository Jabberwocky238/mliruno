use super::*;

use mlircontext::Attr;

/// Floating point truncation from f16/bf16 to f8/bf8/f4
#[mlir::op(
    "xevm.truncf",
    format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<XeVM_HalfFloat>(src), AnyTypeOf<XeVM_NarrowInt>(dst), XevmTruncf(src, dst))
)]
pub struct TruncfOp {
    pub src: ValueId,
    #[attr(dialect = "xevm<src_etype")]
    pub src_etype: Attr,
    #[attr(dialect = "xevm<dst_etype")]
    pub dst_etype: Attr,
    pub dst: Ty,
}
