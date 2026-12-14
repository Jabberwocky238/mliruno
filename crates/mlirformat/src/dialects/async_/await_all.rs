use super::*;

/// waits for the all async tokens or values in the group to become ready
#[mlir::op(
    "async.await_all",
    format = "$operand attr-dict",
    traits(AnyTypeOf<Async_GroupType>(operand))
)]
pub struct AwaitAllOp {
    #[dtype(is = "!async.group")]
    pub operand: ValueId,
}
