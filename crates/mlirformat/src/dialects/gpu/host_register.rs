use super::*;

#[mlir::op(
    "gpu.host_register",
    format = "$value attr-dict `:` type($value)"
)]
pub struct HostRegisterOp {
    pub value: ValueId,
}
