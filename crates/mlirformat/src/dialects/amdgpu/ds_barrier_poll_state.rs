#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_barrier_poll_state`: Atomically read the state of an in-LDS barrier.
///
/// Atomically read and return the state of the barrier at `base[indices...]`.
///
/// This will ultimately act like a `memref.load`, but this operation will ensure
/// that appropriate atomic orderings and syncscopes are set.
/// The indices must be non-negative and in-bounds for the corresponding
/// dimensions of `base`.
///
/// Example:
/// ```mlir
/// %state = amdgpu.ds_barrier_poll_state %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> -> !amdgpu.ds_barrier_state
/// ```
///
/// This operation is only available on gfx1250+.
#[mlir::op("amdgpu.ds_barrier_poll_state", format = "$base `[` $indices `]` attr-dict `:` type($base) `->` type($out)", results(out), effects(read(operand = 0), write(operand = 0)))]
pub struct DsBarrierPollStateOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = "!amdgpu.ds_barrier_state")]
    pub out: Type<'a>,
}
