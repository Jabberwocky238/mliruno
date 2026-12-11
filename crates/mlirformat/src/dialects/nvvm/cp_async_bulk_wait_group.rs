use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.wait_group",
    format = "$group attr-dict"
)]
pub struct CpAsyncBulkWaitGroupOp {
    #[attr(int = "i32")]
    pub group: Attribute<'static>,
    pub read: bool,
}
