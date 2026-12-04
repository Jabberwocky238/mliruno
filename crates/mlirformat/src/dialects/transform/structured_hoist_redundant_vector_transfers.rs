#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Hoist vector.transfer_read / vector.transfer_write pairs out of immediately
/// enclosing scf::ForOp iteratively, if the following conditions are true:
///    1. The 2 ops access the same memref with the same indices.
///    2. All operands are invariant under the enclosing scf::ForOp.
///    3. No uses of the memref either dominate the transfer_read or are
///    dominated by the transfer_write (i.e. no aliasing between the write and
///    the read across the loop)
///
/// WARNING: This hoisting does not model parallelism and is generally incorrect
/// when used on distributed loops with memref semantics!
/// TODO: obsolete and should be retired.
///
/// #### Return modes:
///
/// The operation always succeeds and returns a handle to the transformed
/// function op.
#[mlir::op("transform.structured.hoist_redundant_vector_transfers", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct HoistRedundantVectorTransfersOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub verify_non_zero_trip: bool,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
