#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.suspend`: suspends the coroutine
///
/// The `async.coro.suspend` suspends the coroutine and transfers control to the
/// `suspend` successor. If suspended coroutine later resumed it will transfer
/// control to the `resume` successor. If it is destroyed it will transfer
/// control to the the `cleanup` successor.
///
/// In switched-resume lowering coroutine can be already in resumed state when
/// suspend operation is called, in this case control will be transferred to the
/// `resume` successor skipping the `suspend` successor.
#[mlir::op("async.coro.suspend", format = "$state `,` $suspendDest `,` $resumeDest `,` $cleanupDest attr-dict", traits(IsTerminator))]
pub struct CoroSuspendOp<'a> {
    #[slot(state_ty)]
    pub state: ValueId,
    #[successor(name = "suspendDest")]
    pub suspend_dest: BlockId,
    #[successor(name = "resumeDest")]
    pub resume_dest: BlockId,
    #[successor(name = "cleanupDest")]
    pub cleanup_dest: BlockId,
    #[dtype(is = "!async.coro.state")]
    pub state_ty: Type<'a>,
}
