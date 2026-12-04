#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.extf`: Floating point extension from f8/bf8/f4 to f16/bf16
///
/// The `xevm.extf` operation extends a floating point value from
/// f8/bf8/f4 format to f16/bf16 format. It is the inverse of `xevm.truncf`.
#[mlir::op("xevm.extf", format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type($src, $dst)", results(dst))]
pub struct ExtfOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "xevm<ext_src_etype")]
    pub src_etype: Attribute<'a>,
    #[attr(dialect = "xevm<ext_dst_etype")]
    pub dst_etype: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}
