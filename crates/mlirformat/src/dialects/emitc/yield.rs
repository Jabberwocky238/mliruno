#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.yield`: Block termination operation
///
/// The `emitc.yield` terminates its parent EmitC op's region, optionally yielding
/// an SSA value. The semantics of how the values are yielded is defined by the
/// parent operation.
/// If `emitc.yield` has an operand, the operand must match the parent operation's
/// result. If the parent operation defines no values, then the `emitc.yield`
/// may be left out in the custom syntax and the builders will insert one
/// implicitly. Otherwise, it has to be present in the syntax to indicate which
/// value is yielded.
#[mlir::op("emitc.yield", format = "attr-dict ($result^ `:` type($result))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [DoOp, crate::dialects::emitc::ExpressionOp, crate::dialects::emitc::ForOp, crate::dialects::emitc::IfOp, SwitchOp], IsTerminator), effects())]
pub struct YieldOp<'a> {
    #[slot(result_ty)]
    pub result: Vec<ValueId>,
    pub result_ty: Vec<Type<'a>>,
}
