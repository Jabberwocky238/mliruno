#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Waits on a given DS barrier and decrements pending count by -1.
/// Stays in order with ASYNC loads to LDS, and uses ASYNCcnt to track its completion.
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Async atomic barrier arrive (fire-and-forget).
/// rocdl.ds.atomic.async.barrier.arrive.b64 %ptr : !llvm.ptr<3>
/// ```
#[mlir::op("rocdl.ds.atomic.async.barrier.arrive.b64", format = "$barrierPtr attr-dict `:` qualified(type($barrierPtr))", effects(write(operand = 0)))]
pub struct DsAtomicAsyncBarrierArriveOp<'a> {
    #[slot(barrier_ptr_ty, name = "barrierPtr")]
    pub barrier_ptr: ValueId,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub barrier_ptr_ty: Type<'a>,
}
