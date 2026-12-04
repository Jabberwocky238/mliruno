#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.forall_to_for`: Converts scf.forall into a nest of scf.for operations
///
/// Converts the `scf.forall` operation pointed to by the given handle into a
/// set of nested `scf.for` operations. Each new operation corresponds to one
/// induction variable of the original "multifor" loop.
///
/// The operand handle must be associated with exactly one payload operation.
///
/// Loops with shared outputs are currently not supported.
///
/// #### Return Modes
///
/// Consumes the operand handle. Produces a silenceable failure if the operand
/// is not associated with a single `scf.forall` payload operation.
/// Returns as many handles as the given `forall` op has induction variables
/// that are associated with the generated `scf.for` loops.
/// Produces a silenceable failure if another number of resulting handles is
/// requested.
#[mlir::op("transform.loop.forall_to_for", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct ForallToForOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Vec<Type<'a>>,
}
