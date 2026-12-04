#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Hoist buffer allocations ("memref.alloc" and "memref.alloca") from loops
/// within the targeted op. This transform assumes that there are no buffer
/// deallocation ops in the IR.
///
/// This transform reads the `target` handle and modifies the payload.
#[mlir::op("transform.bufferization.buffer_loop_hoisting", format = "$target attr-dict `:` type($target)")]
pub struct BufferLoopHoistingOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
