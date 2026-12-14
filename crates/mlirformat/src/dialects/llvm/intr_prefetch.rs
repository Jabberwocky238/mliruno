use super::*;

#[mlir::op(
    "llvm.intr.prefetch",
    generic_only,
    traits(LLVM_AnyPointer(addr), I32Attr(rw), I32Attr(hint), I32Attr(cache))
)]
pub struct Prefetch {
    pub addr: ValueId,
    #[attr(int = "i32")]
    pub rw: Attribute<'static>,
    #[attr(int = "i32")]
    pub hint: Attribute<'static>,
    #[attr(int = "i32")]
    pub cache: Attribute<'static>,
}
