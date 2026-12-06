use super::*;

#[mlir::op(
    "gpu.host_unregister",
    format = "$value attr-dict `:` type($value)"
)]
pub struct HostUnregisterOp {
    pub value: ValueId,
}
