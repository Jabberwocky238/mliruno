#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.scaled_ext_packed`: Extend a vector of packed floating point values
///
/// Extend and scale two packed floats in `source[index]` to two floats and
/// return them.
///
/// This rather unusual signature arises from the fact that AMD GPUs cannot
/// easily work with sub 32-bit quantities, so the compiler intrinsics for
/// extending 8-bit floats (which are, currently, the only way to work with
/// this operation) take packed vectors of 2 such floats.
///
/// If the passed-in vector has fewer than two elements, or the input is scalar,
/// the remaining values in the <2 x i8> will be filled with
/// undefined values as needed.
#[mlir::op("amdgpu.scaled_ext_packed", format = "attr-dict $source `[` $index `]` `,` $scale `:` type($source) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Any, K::Float]))]
pub struct ScaledExtPackedOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    pub res: Type<'a>,
}
