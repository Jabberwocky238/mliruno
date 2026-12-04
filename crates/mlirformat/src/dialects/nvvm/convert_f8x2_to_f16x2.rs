#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f8x2.to.f16x2`: Convert a pair of f8 inputs to f16x2
///
/// This Op converts the given f8 inputs in a i8x2 vector to f16.
///
/// The result `dst` is represented as a vector of f16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f8x2.to.f16x2", format = "$src attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)", results(dst), ods("relu" = C::Bool), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct ConvertF8x2ToF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(name = "srcType")]
    pub src_type: Attribute<'a>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}
