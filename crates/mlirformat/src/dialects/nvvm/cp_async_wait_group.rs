use super::*;

#[mlir::op(
    "nvvm.cp.async.wait.group",
    format = "$n attr-dict"
)]
pub struct CpAsyncWaitGroupOp {
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
}
