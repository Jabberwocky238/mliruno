use super::*;

/// Floating point truncation from f16/bf16 to f8/bf8/f4
#[mlir::op(
    "xevm.truncf",
    format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<XeVM_HalfFloat>(src), AnyTypeOf<XeVM_NarrowInt>(dst), Truncf(src, dst))
)]
pub struct TruncfOp {
    pub src: ValueId,
    #[attr(dialect = "xevm<src_etype")]
    pub src_etype: Attribute<'static>,
    #[attr(dialect = "xevm<dst_etype")]
    pub dst_etype: Attribute<'static>,
    pub dst: Type<'static>,
}
