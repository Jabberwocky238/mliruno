#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Select`: Select between two objects. Before version 1.4, results are only     computed per component.
///
/// Before version 1.4, Result Type must be a pointer, scalar, or vector.
///
/// The types of Object 1 and Object 2 must be the same as Result Type.
///
/// Condition must be a scalar or vector of Boolean type.
///
/// If Condition is a scalar and true, the result is Object 1. If Condition
/// is a scalar and false, the result is Object 2.
///
/// If Condition is a vector, Result Type must be a vector with the same
/// number of components as Condition and the result is a mix of Object 1
/// and Object 2: When a component of Condition is true, the corresponding
/// component in the result is taken from Object 1, otherwise it is taken
/// from Object 2.
///
/// #### Example:
///
/// ```mlir
/// %3 = spirv.Select %0, %1, %2 : i1, f32
/// %3 = spirv.Select %0, %1, %2 : i1, vector<3xi32>
/// %3 = spirv.Select %0, %1, %2 : vector<3xi1>, vector<3xf32>
/// ```
#[mlir::op("spirv.Select", format = "$condition `,` $true_value `,` $false_value attr-dict `:` type($condition) `,` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects(), kinds(operands = [K::BoolLike, K::Any, K::Any]))]
pub struct SelectOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(result)]
    pub true_value: ValueId,
    #[slot(result)]
    pub false_value: ValueId,
    pub condition_ty: Type<'a>,
    pub result: Type<'a>,
}
