#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.forall_to_parallel`: Converts scf.forall into a nest of scf.for operations
///
/// Converts the `scf.forall` operation pointed to by the given handle into an
/// `scf.parallel` operation.
///
/// The operand handle must be associated with exactly one payload operation.
///
/// Loops with outputs are not supported.
///
/// #### Return Modes
///
/// Consumes the operand handle. Produces a silenceable failure if the operand
/// is not associated with a single `scf.forall` payload operation.
/// Returns a handle to the new `scf.parallel` operation.
/// Produces a silenceable failure if another number of resulting handles is
/// requested.
#[mlir::op("transform.loop.forall_to_parallel", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct ForallToParallelOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Vec<Type<'a>>,
}
