#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.host_register`: Registers a memref for access from device.
///
/// This op maps the provided host buffer into the device address space.
///
/// This operation may not be supported in every environment, there is not yet a
/// way to check at runtime whether this feature is supported.
///
/// Writes from the host are guaranteed to be visible to device kernels that are
/// launched afterwards. Writes from the device are guaranteed to be visible on
/// the host after synchronizing with the device kernel completion.
#[mlir::op("gpu.host_register", format = "$value attr-dict `:` type($value)")]
pub struct HostRegisterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}
