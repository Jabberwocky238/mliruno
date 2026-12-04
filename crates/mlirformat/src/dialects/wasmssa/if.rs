#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.if`: Execute the if region if condition value is non-zero, the else region otherwise.
///
/// Execute the if region if the condition is non-zero. Otherwise the else region is executed.
/// The else region can be empty but must return the same datatype as the if region.
/// If clauses can be nested.
///
///  Example:
///
/// ```mlir
///  // Runs the if clause is %a is non-zero
///  wasmssa.if %a {
///     // Execute if %a is non-zero
///  } else {
///     // else clause
///  }
/// ```
///
/// Generic form only (directive `custom<ElseRegion>`).
#[mlir::op("wasmssa.if", traits(IsTerminator))]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[region(name = "if")]
    pub if_: RegionId,
    #[region(name = "else")]
    pub else_: RegionId,
    #[successor]
    pub target: BlockId,
    #[dtype(is = i32)]
    pub condition_ty: Type<'a>,
    pub inputs_ty: Vec<Type<'a>>,
}
