#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.while_loop`: output = input; While (Cond(output)) {output = Body(output)}
///
/// Generates and evaluates a Boolean condition and either executes a loop body
/// or exits the loop. This action is performed repeatedly after
/// updating and re-evaluating the Boolean condition every iteration. This
/// implements the semantic foreach or while iterative loop structure.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.while_loop", results(output_list), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = YieldOp, TosaOp, TosaResolvableShapeOperands))]
pub struct WhileOp<'a> {
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    pub cond_graph: RegionId,
    pub body_graph: RegionId,
    pub input_list_ty: Vec<Type<'a>>,
    pub output_list: Vec<Type<'a>>,
}
