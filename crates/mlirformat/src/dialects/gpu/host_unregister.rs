use super::*;

#[mlir::op(
    "gpu.host_unregister",
    format = "$value attr-dict `:` type($value)"
)]
pub struct HostUnregisterOp {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'static>,
}
