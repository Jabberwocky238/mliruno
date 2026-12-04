#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cond_if`: Conditional if operator.
///
/// Evaluates a Boolean condition and then takes one of two distinct execution
/// paths. This implements the semantic If-then-else structure.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.cond_if", results(output_list), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = YieldOp, TosaOp, TosaResolvableShapeOperands))]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    pub then_graph: RegionId,
    pub else_graph: RegionId,
    pub condition_ty: Type<'a>,
    pub input_list_ty: Vec<Type<'a>>,
    pub output_list: Vec<Type<'a>>,
}
