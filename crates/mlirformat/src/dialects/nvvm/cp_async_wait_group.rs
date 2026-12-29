use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.cp.async.wait.group",
    format = "$n attr-dict",
    traits(I32Attr(n))
)]
pub struct CpAsyncWaitGroupOp {
    #[attr(int = "i32")]
    pub n: Attr,
}
