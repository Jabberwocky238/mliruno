#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.MaskedScatter`: Scatter values to memory using a vector of pointers and a mask
///
/// Writes values from a vector into memory locations pointed to by a
/// vector of pointers. Only lanes where the mask is true are written.
///
/// PtrVector must be a vector of pointers to the scalar element type of
/// InputVector. It must have the same number of components as InputVector.
///
/// Alignment is the known minimum alignment in bytes of each pointer in
/// PtrVector.
///
/// Mask must be a vector of boolean type with the same number of components
/// as InputVector.
///
/// InputVector is the vector of values to scatter into memory.
///
/// #### Example:
///
/// ```mlir
/// spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
///           : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
///             vector<4xi1>, vector<4xf32>
/// ```
#[mlir::op("spirv.INTEL.MaskedScatter", format = "$ptr_vector `,` $alignment `,` $mask `,` $input_vector attr-dict `:` type($ptr_vector) `,` type($alignment) `,` type($mask) `,` type($input_vector)", kinds(operands = [K::Vector, K::Integer, K::Vector, K::Vector]))]
pub struct INTELMaskedScatterOp<'a> {
    #[slot(ptr_vector_ty)]
    pub ptr_vector: ValueId,
    #[slot(alignment_ty)]
    pub alignment: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(input_vector_ty)]
    pub input_vector: ValueId,
    pub ptr_vector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub alignment_ty: Type<'a>,
    #[dtype(i1 = input_vector_ty)]
    pub mask_ty: Type<'a>,
    pub input_vector_ty: Type<'a>,
}
