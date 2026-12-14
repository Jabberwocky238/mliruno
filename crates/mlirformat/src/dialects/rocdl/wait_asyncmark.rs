use super::*;

/// Wait until N or fewer async operation groups are unexecuted
#[mlir::op(
    "rocdl.wait.asyncmark",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitAsyncmarkOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
