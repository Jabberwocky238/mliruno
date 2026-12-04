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
#[mlir::op(
    "acc.on_device",
    format = "$deviceType attr-dict `:` type($deviceType) `->` type($result)",
    results(result),
    kinds(results = [K::Integer]),
    types(
        "deviceType" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "result" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct OnDeviceOp<'a> {
    #[slot(device_type_ty, name = "deviceType")]
    pub device_type: ValueId,
    pub device_type_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept on_device_accept_0 {
            input: r#"%devTypeInt = arith.constant 2 : i32
%onHostInt = acc.on_device %devTypeInt : i32 -> i1
%devTypeIndex = arith.constant 2 : index
%onHostIndex = acc.on_device %devTypeIndex : index -> i1
"#,
            custom: r#"module {
  %c2_i32 = arith.constant 2 : i32
  %0 = acc.on_device %c2_i32 : i32 -> i1
  %c2 = arith.constant 2 : index
  %1 = acc.on_device %c2 : index -> i1
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %1 = "acc.on_device"(%0) : (i32) -> i1
  %2 = "arith.constant"() <{value = 2 : index}> : () -> index
  %3 = "acc.on_device"(%2) : (index) -> i1
}) : () -> ()

"#,
        }
    }
}
