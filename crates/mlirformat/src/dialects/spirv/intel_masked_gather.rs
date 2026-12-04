#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.MaskedGather`: Gather values from memory using a vector of pointers and a mask
///
/// Reads values from a vector of pointers gathering them into a result
/// vector. Lanes where the mask is false receive the corresponding
/// FillEmpty value.
///
/// Result Type must be a vector of numerical type.
///
/// PtrVector must be a vector of pointers to the scalar element type of
/// Result Type. It must have the same number of components as Result Type.
///
/// Alignment is the known minimum alignment in bytes of each pointer in
/// PtrVector.
///
/// Mask must be a vector of boolean type with the same number of components
/// as Result Type.
///
/// FillEmpty must have the same type as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
///           : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
///             vector<4xi1>, vector<4xf32> -> vector<4xf32>
/// ```
#[mlir::op("spirv.INTEL.MaskedGather", format = "$ptr_vector `,` $alignment `,` $mask `,` $fill_empty attr-dict `:` type($ptr_vector) `,` type($alignment) `,` type($mask) `,` type($fill_empty) `->` type($result)", results(result), kinds(operands = [K::Vector, K::Integer, K::Vector, K::Vector], results = [K::Vector]))]
pub struct INTELMaskedGatherOp<'a> {
    #[slot(ptr_vector_ty)]
    pub ptr_vector: ValueId,
    #[slot(alignment_ty)]
    pub alignment: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub fill_empty: ValueId,
    pub ptr_vector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub alignment_ty: Type<'a>,
    #[dtype(i1 = result)]
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}
