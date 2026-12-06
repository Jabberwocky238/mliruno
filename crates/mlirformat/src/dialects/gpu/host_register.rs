use super::*;

#[mlir::op(
    "gpu.host_register",
    format = "$value attr-dict `:` type($value)"
)]
pub struct HostRegisterOp {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'static>,
}
