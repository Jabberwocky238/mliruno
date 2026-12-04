#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.store`: stores the value into the runtime async.value
///
/// The `async.runtime.store` operation stores the value into the runtime
/// async.value storage.
#[mlir::op(
    "async.runtime.store",
    format = "$value `,` $storage attr-dict `:` type($storage)",
    types(
        "value" = Tp::Not(&Tp::Token),
        "storage" = Tp::Dialect("async.value")
    )
)]
pub struct RuntimeStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(storage_ty)]
    pub storage: ValueId,
    #[dtype(el = storage_ty)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "async.value")]
    pub storage_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_store_upstream {
            input: r#"func.func @store(%arg0: f32, %arg1: !async.value<f32>) {
  async.runtime.store %arg0, %arg1 : <f32>
  return
}
"#,
            custom: r#"module {
  func.func @store(%arg0: f32, %arg1: !async.value<f32>) {
    async.runtime.store %arg0, %arg1 : <f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, !async.value<f32>) -> (), sym_name = "store"}> ({
  ^bb0(%arg0: f32, %arg1: !async.value<f32>):
    "async.runtime.store"(%arg0, %arg1) : (f32, !async.value<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
