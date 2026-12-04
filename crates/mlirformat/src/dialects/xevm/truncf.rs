#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.truncf`: Floating point truncation from f16/bf16 to f8/bf8/f4
///
/// The `xevm.truncf` operation truncates a floating point value from
/// f16/bf16 to f8/bf8/f4 format.
#[mlir::op("xevm.truncf", format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type($src, $dst)", results(dst))]
pub struct TruncfOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "xevm<src_etype")]
    pub src_etype: Attribute<'a>,
    #[attr(dialect = "xevm<dst_etype")]
    pub dst_etype: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}
