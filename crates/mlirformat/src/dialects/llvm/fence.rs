use super::*;

#[mlir::op(
    "llvm.fence",
    format = "(`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict"
)]
pub struct FenceOp {
    #[attr(int = "i64")]
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'static>>,
}
