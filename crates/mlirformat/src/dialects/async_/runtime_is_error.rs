use super::*;

/// returns true if token, value or group is in error state
#[mlir::op(
    "async.runtime.is_error",
    format = "$operand attr-dict `:` type($operand)",
    traits(AnyTypeOf<Async_AnyAsyncType>(operand), I1(is_error))
)]
pub struct RuntimeIsErrorOp {
    pub operand: ValueId,
    #[dtype(is = i1)]
    pub is_error: Type<'static>,
}
