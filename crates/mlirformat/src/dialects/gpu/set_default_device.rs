use super::*;

#[mlir::op(
    "gpu.set_default_device",
    format = "attr-dict $devIndex"
)]
pub struct SetDefaultDeviceOp {
    #[slot(dev_index_ty, name = "devIndex")]
    pub dev_index: ValueId,
    #[dtype(is = i32)]
    pub dev_index_ty: Type<'static>,
}
