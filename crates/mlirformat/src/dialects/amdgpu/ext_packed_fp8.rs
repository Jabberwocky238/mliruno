#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ext_packed_fp8`: Extend a fp8 value to a float or a vector of packed fp8 values to two floats
///
/// Extend one or two 8-bit floats in `source[index]` to a 32-bit float or
/// two floats and return them.
///
/// This rather unusual signature arises from the fact that AMD GPUs cannot
/// easily work with sub 32-bit quantities, so the compiler intrinsics for
/// extending 8-bit floats (which are, currently, the only way to work with
/// this operation) take packed vectors of 4 such floats.
///
/// If the passed-in vector has fewer than four elements, or the input is scalar,
/// the remaining values in the <4 x i8> will be filled with
/// undefined values as needed.
#[mlir::op("amdgpu.ext_packed_fp8", format = "attr-dict $source `[` $index `]` `:` type($source) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ExtPackedFp8Op<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub res: Type<'a>,
}
