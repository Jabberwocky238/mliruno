use super::*;

#[mlir::op(
    "llvm.intr.prefetch", generic_only
)]
pub struct Prefetch {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i32")]
    pub rw: Attribute<'static>,
    #[attr(int = "i32")]
    pub hint: Attribute<'static>,
    #[attr(int = "i32")]
    pub cache: Attribute<'static>,
    pub addr_ty: Type<'static>,
}
