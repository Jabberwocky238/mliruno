#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.yield`: yield operator
///
/// return operation within the conditional and body of
/// structured control flow. Operation takes variadic operands
/// but produces no results of its own.
#[mlir::op("tosa.yield", format = "$inputs attr-dict `:` type($inputs)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, TosaOp, TosaResolvableShapeOperands), effects())]
pub struct YieldOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
}
