#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.set_default_device`: Set default GPU for operations after this by index
///
/// Operation that sets the current default GPU, using a zero-based index
/// into the set of GPUs on the system. The default GPU setting may be
/// thread-local.
#[mlir::op(
    "gpu.set_default_device",
    format = "attr-dict $devIndex",
    effects(write(op)),
    kinds(operands = [K::Integer]),
    types("devIndex" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct SetDefaultDeviceOp<'a> {
    #[slot(dev_index_ty, name = "devIndex")]
    pub dev_index: ValueId,
    #[dtype(is = i32)]
    pub dev_index_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept set_default_device_accept_0 {
            input: r#"module attributes {gpu.container_module} {
  func.func @set_default_device(%arg0: i32) {
    gpu.set_default_device %arg0
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @set_default_device(%arg0: i32) {
    gpu.set_default_device %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "set_default_device"}> ({
  ^bb0(%arg0: i32):
    "gpu.set_default_device"(%arg0) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
    }
}
