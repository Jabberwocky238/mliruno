#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f4x2.to.f16x2`: Convert a pair of f4 inputs to f16x2
///
/// This Op converts the given f4 inputs in a packed i8 to f16.
///
/// The result `dst` is represented as a vector of f16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f4x2.to.f16x2", format = "$src attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)", results(dst), ods("relu" = C::Bool), kinds(operands = [K::Integer], results = [K::Vector]))]
pub struct ConvertF4x2ToF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(name = "srcType")]
    pub src_type: Attribute<'a>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = i8)]
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}
