use super::*;

#[mlir::op(
    "gpu.host_unregister",
    format = "$value attr-dict `:` type($value)",
    traits(AnyTypeOf<AnyUnrankedMemRef>(value))
)]
pub struct HostUnregisterOp {
    pub value: ValueId,
}
