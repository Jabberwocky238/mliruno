#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.on_device`: acc_on_device intrinsic operation
///
/// Represents a call to the OpenACC `acc_on_device` runtime function.
/// Returns whether the current thread is executing on the given device type.
///
/// Example:
///
/// ```mlir
/// %host = arith.constant 1 : i32
/// %on_host = acc.on_device %host : i32 -> i1
/// ```
#[mlir::op("acc.on_device", format = "$deviceType attr-dict `:` type($deviceType) `->` type($result)", results(result), kinds(results = [K::Integer]))]
pub struct OnDeviceOp<'a> {
    #[slot(device_type_ty, name = "deviceType")]
    pub device_type: ValueId,
    pub device_type_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
