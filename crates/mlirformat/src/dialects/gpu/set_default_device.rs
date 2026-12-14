use super::*;

#[mlir::op(
    "gpu.set_default_device",
    format = "attr-dict $devIndex",
    traits(WritesAny)
)]
pub struct SetDefaultDeviceOp {
    #[name = "devIndex"]
    #[dtype(is = i32)]
    pub dev_index: ValueId,
}
