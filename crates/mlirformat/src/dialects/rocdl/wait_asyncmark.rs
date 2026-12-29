use super::*;

use mlircontext::Attr;

/// Wait until N or fewer async operation groups are unexecuted
#[mlir::op(
    "rocdl.wait.asyncmark",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitAsyncmarkOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
