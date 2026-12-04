#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.nbarrier_wait`: It waits for a named barrier.
///
/// NbarrierWaitOp signals the hardware which named barrier
/// the current thread is waiting for, such that it can get notified when the
/// named barrier is completed.
#[mlir::op("xegpu.nbarrier_wait", format = "$nbarrier attr-dict `:` qualified(type($nbarrier))")]
pub struct NbarrierWaitOp<'a> {
    #[slot(nbarrier_ty)]
    pub nbarrier: ValueId,
    #[dtype(is = "!xegpu.nbarrier")]
    pub nbarrier_ty: Type<'a>,
}
