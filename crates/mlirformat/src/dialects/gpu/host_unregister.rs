#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.host_unregister`: Unregisters a memref for access from device.
///
/// This op unmaps the provided host buffer from the device address space.
///
/// This operation may not be supported in every environment, there is not yet a
///     way to check at runtime whether this feature is supported.
#[mlir::op(
    "gpu.host_unregister",
    format = "$value attr-dict `:` type($value)",
    types("value" = Tp::And(&[
        Tp::UnrankedMemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct HostUnregisterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept host_unregister_hand {
            input: r#"func.func @f(%m: memref<*xf32>) {
  gpu.host_unregister %m : memref<*xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<*xf32>) {
    gpu.host_unregister %arg0 : memref<*xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<*xf32>):
    "gpu.host_unregister"(%arg0) : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
