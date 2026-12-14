use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.wait_group",
    format = "$group attr-dict",
    traits(ConfinedAttr<I32Attr, IntMinValue<0>>(group))
)]
pub struct CpAsyncBulkWaitGroupOp {
    #[attr(int = "i32")]
    pub group: Attribute<'static>,
    pub read: bool,
}
