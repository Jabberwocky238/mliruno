#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Join a named barrier.
/// rocdl.s.barrier.join %ptr : !llvm.ptr<3>
/// ```
#[mlir::op("rocdl.s.barrier.join", format = "$ptr attr-dict `:` qualified(type($ptr))")]
pub struct BarrierJoinOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}
