use super::*;

#[mlir::op(
    "gpu.set_default_device",
    format = "attr-dict $devIndex",
    traits(WritesAny, I32(dev_index))
)]
pub struct SetDefaultDeviceOp {
    #[name = "devIndex"]
    #[dtype(is = i32)]
    pub dev_index: ValueId,
}
