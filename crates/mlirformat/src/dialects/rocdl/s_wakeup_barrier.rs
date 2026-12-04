#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wakes up waves associated with a given named barrier. Note, This op does not release waves waiting
/// at the barrier. It just signal other waves in the same work-group waiting on the indicated named barrier
/// to wake up.
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Wake up waves waiting on a named barrier.
/// rocdl.s.wakeup.barrier %ptr : !llvm.ptr<3>
/// ```
#[mlir::op("rocdl.s.wakeup.barrier", format = "$ptr attr-dict `:` qualified(type($ptr))")]
pub struct WakeupBarrierOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}
