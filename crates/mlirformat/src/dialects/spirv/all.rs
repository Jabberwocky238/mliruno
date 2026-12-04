#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.All`: Result is true if all components of Vector are true.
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
/// %result = spirv.All %vector : vector<4xi1>
/// ```
#[mlir::op("spirv.All", format = "$vector attr-dict `:` type($vector)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Bool]))]
pub struct AllOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    pub vector_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
