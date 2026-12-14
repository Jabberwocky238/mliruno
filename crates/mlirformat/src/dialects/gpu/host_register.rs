use super::*;

#[mlir::op(
    "gpu.host_register",
    format = "$value attr-dict `:` type($value)",
    traits(AnyTypeOf<AnyUnrankedMemRef>(value))
)]
pub struct HostRegisterOp {
    pub value: ValueId,
}
