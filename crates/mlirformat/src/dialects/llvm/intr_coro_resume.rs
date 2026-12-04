#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.resume", format = "$handle attr-dict `:` qualified(type($handle))")]
pub struct CoroResumeOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'a>,
}
