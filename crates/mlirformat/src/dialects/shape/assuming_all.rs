#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.assuming_all`: Return a logical AND of all witnesses
///
/// Used to simplify constraints as any single failing precondition is enough
/// to prevent execution.
///
/// "assuming" operations represent an execution order restriction to the
/// compiler, information for dependent code to rely on (by assuming), and
/// nothing else. They should not exist after a program is fully lowered and
/// ready to execute.
///
/// Example:
/// ```mlir
/// %w0 = shape.cstr_broadcastable [2,2], [3,1,2] // Passing
/// %w1 = shape.cstr_broadcastable [2,2], [3,2] // Failure
/// %w2 = shape.cstr_eq [1,2], [1,2], [1,2] // Passing
/// %wf = shape.assuming_all %w0, %w1 // Failure
/// %wt = shape.assuming_all %w0, %w2 // Passing
/// ```
#[mlir::op("shape.assuming_all", format = "$inputs attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct AssumingAllOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!shape.witness")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}
