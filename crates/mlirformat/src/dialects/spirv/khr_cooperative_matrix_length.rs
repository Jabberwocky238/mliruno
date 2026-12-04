#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.CooperativeMatrixLength`: Queries the number of cooperative matrix components
///
/// Number of components of a cooperative matrix type accessible to each
/// invocation when treated as a composite.
///
/// The type attribute must be a cooperative matrix type.
///
/// #### Example:
///
/// ```text
/// %0 = spirv.KHR.CooperativeMatrixLength :
///        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>
/// ```
#[mlir::op("spirv.KHR.CooperativeMatrixLength", format = "attr-dict `:` $cooperative_matrix_type", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Integer]))]
pub struct KHRCooperativeMatrixLengthOp<'a> {
    pub cooperative_matrix_type: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
