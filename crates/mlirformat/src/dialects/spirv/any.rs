#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Any`: Result is true if any component of Vector is true.
///
/// Result Type must be a Boolean type scalar.
///
/// Vector must be a vector of Boolean type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.Any %vector : vector<4xi1>
/// ```
#[mlir::op("spirv.Any", format = "$vector attr-dict `:` type($vector)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Bool]))]
pub struct AnyOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    pub vector_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
