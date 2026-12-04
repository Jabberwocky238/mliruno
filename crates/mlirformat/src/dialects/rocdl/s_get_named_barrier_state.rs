#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Query named barrier state by pointer.
/// %0 = rocdl.s.get.named.barrier.state %ptr : !llvm.ptr<3> -> i32
/// ```
#[mlir::op("rocdl.s.get.named.barrier.state", format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)", results(res), kinds(results = [K::Integer]))]
pub struct GetNamedBarrierStateOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
