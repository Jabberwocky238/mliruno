use super::*;

#[mlir::op(
    "gpu.set_default_device",
    format = "attr-dict $devIndex"
)]
pub struct SetDefaultDeviceOp {
    #[name = "devIndex"]
    #[dtype(is = i32)]
    pub dev_index: ValueId,
}
