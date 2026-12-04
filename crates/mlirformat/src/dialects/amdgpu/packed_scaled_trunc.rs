#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.packed_scaled_trunc`: Round two floats into a packed vector of floats
///
/// Scale and round the inputs `source` (which is undefined if not
/// specified) into the low or high word (bottom two or top two) elements
/// of the returned vector, keeping the other two elements of `existing`
/// unchanged if present (or undefined if it was not passed in).
///
/// The reason for this odd signature is that AMD GPUs cannot easily work with
/// sub-registers, and so the conversion intrinsics take 32-bit wide
/// packed vectors of float values.
#[mlir::op("amdgpu.packed_scaled_trunc", format = "attr-dict $source `into` ($existing^):(`undef`)? `[` $index `]` `,` $scale `:` type($source) `to` type($res) (`into` type($existing)^)?", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct PackedScaledTruncOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[slot(existing_ty)]
    pub existing: Vec<ValueId>,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    pub existing_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
