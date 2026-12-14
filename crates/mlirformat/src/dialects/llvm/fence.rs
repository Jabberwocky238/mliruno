use super::*;

#[mlir::op(
    "llvm.fence",
    format = "(`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict",
    traits(Fence(ordering), StrAttr(syncscope))
)]
pub struct FenceOp {
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'static>>,
}
