#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Hoist the tensor.pad target operation by at most the given number of loops.
/// Optionally apply the transpose attribute to the inner dimensions.
///
/// TODO: In the future, we should consider rewriting as a linalg.pack after
/// hoisting since this abstraction is now available.
/// TODO: Maybe also return the linalg.generic transpose created at some point.
///
/// #### Return modes
///
/// This operation ignores non-tensor.pad ops and drops them in the result.
/// If any non-tensor.pad is passed, the transform emits a silenceable failure.
///
/// If all the operations referred to by the `target` handle padproperly, the
/// transform succeeds. Otherwise the transform produces a silenceable failure.
///
/// The return handle points to only the subset of successfully hoisted
/// tensor.pad operations, which can be empty.
#[mlir::op("transform.structured.hoist_pad", format = "$target `by` $num_loops `loops` (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct HoistPadOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'a>,
    #[attr(dense = "i64", default = "{}")]
    pub transpose: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
