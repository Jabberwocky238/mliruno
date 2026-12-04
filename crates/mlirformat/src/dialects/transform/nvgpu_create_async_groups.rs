#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Look for global to shared memory copies within the targeted op in the form
/// of vector transfer ops and convert them to async copies when possible.
/// Consecutive copies are put into the same group. A "wait" operation is
/// inserted right at the of end the group.
///
/// `bypass_l1` specifies whether `bypassL1` attributes should be added to
/// the async copies. `bypass_l1` is a compiler hint: only 16 byte transfers
/// can bypass the L1 cache, so this attribute is not set for any other transfer
/// sizes.
///
/// #### Return modes
///
/// This op consumes the `target` handle and produces the `result` handle, which
/// is mapped to the same payload operations as the `target` handle. The op
/// modifies the payload.
#[mlir::op("transform.nvgpu.create_async_groups", format = "$target attr-dict `:` functional-type($target, $result)", results(result))]
pub struct CreateAsyncGroupsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub bypass_l1: bool,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
