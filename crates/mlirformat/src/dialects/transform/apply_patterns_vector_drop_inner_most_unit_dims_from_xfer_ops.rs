#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply vector patterns to drop the inner most unit dims from
/// vector.transfer_read and vector.transfer_write Ops by taking a subview (via
/// memref.subview) of the original source/destination MemRef. Since it
/// requires the input/ouptu to be MemRefs, this Op is only helpful
/// past-bufferization.
#[mlir::op("transform.apply_patterns.vector.drop_inner_most_unit_dims_from_xfer_ops", format = "attr-dict")]
pub struct ApplyDropInnerMostUnitDimsFromXferOpsPatternsOp<'a> {
}
