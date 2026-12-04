#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.set_default_device`: Set default GPU for operations after this by index
///
/// Operation that sets the current default GPU, using a zero-based index
/// into the set of GPUs on the system. The default GPU setting may be
/// thread-local.
#[mlir::op("gpu.set_default_device", format = "attr-dict $devIndex", effects(write(op)), kinds(operands = [K::Integer]))]
pub struct SetDefaultDeviceOp<'a> {
    #[slot(dev_index_ty, name = "devIndex")]
    pub dev_index: ValueId,
    #[dtype(is = i32)]
    pub dev_index_ty: Type<'a>,
}
