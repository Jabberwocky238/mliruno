#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.parallel_for_to_nested_fors`: Converts scf.parallel into a nest of scf.for operations
///
/// Converts the `scf.parallel` operation pointed to by the given handle into a
/// set of nested `scf.for` operations. Each new operation corresponds to one
/// dimension of the original parallel loop.
///
/// The operand handle must be associated with exactly one payload operation.
///
/// Loops with shared outputs are currently not supported.
///
/// #### Return Modes
///
/// Consumes the operand handle. Produces a silenceable failure if the operand
/// is not associated with a single `scf.parallel` payload operation.
/// Returns as many handles as the given `parallel` op has dimensions that are
/// associated with the generated `scf.for` loops.
/// Produces a silenceable failure if another number of resulting handles is
/// requested.
#[mlir::op("transform.loop.parallel_for_to_nested_fors", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct ParallelForToNestedForOps<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Vec<Type<'a>>,
}
