#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Helper transform used to hoist a tensor.pad target operation. This operation
/// creates the packing loop nest required by the hoist_pad operation and makes
/// that functionality available independently.
///
/// TODO: In the future, we should consider rewriting as a linalg.pack after
/// hoisting since this abstraction is now available.
///
/// #### Return modes
///
/// This operation ignores non-tensor.pad ops and drops them in the result.
/// If any non-tensor.pad is passed, the transform emits a silenceable failure.
///
/// The return handle points to only the subset of successfully created packing
/// loop nests, which can be empty.
#[mlir::op("transform.structured.hoist_pad.build_packing_loop_nest", format = "$target `above` $loop (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type($target $loop, $packing_loop)", results(packing_loop))]
pub struct HoistPadBuildPackingLoopNestOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(loop_ty, name = "loop")]
    pub loop_: ValueId,
    #[attr(dense = "i64", default = "{}")]
    pub transpose: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub loop_ty: Type<'a>,
    pub packing_loop: Type<'a>,
}
