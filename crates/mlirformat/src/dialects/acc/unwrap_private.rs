#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.unwrap_private`: Unwrap acc.private_type handle to pointer-like storage
///
/// Converts a privatization handle (`acc.private_type<T>`) to a pointer-like
/// view of the underlying private storage.
#[mlir::op(
    "acc.unwrap_private",
    format = "$handle attr-dict `:` qualified(type($handle)) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("handle" = Tp::Dialect("acc.private_type"))
)]
pub struct UnwrapPrivateOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(strip = "acc.private_type")]
    pub handle_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unwrap_private_accept_0 {
            input: r#"func.func @unwrap_private_to_byte_memref() {
  %h = acc.privatize : () -> !acc.private_type<memref<f64>>
  %storage = acc.unwrap_private %h : !acc.private_type<memref<f64>> to memref<?xi8>
  return
}
"#,
            custom: r#"module {
  func.func @unwrap_private_to_byte_memref() {
    %0 = acc.privatize : () -> !acc.private_type<memref<f64>>
    %1 = acc.unwrap_private %0 : !acc.private_type<memref<f64>> to memref<?xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unwrap_private_to_byte_memref"}> ({
    %0 = "acc.privatize"() : () -> !acc.private_type<memref<f64>>
    %1 = "acc.unwrap_private"(%0) : (!acc.private_type<memref<f64>>) -> memref<?xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unwrap_private_accept_1 {
            input: r#"func.func @unwrap_private_to_memref() {
  %h = acc.privatize : () -> !acc.private_type<memref<i32>>
  %m = acc.unwrap_private %h : !acc.private_type<memref<i32>> to memref<i32>
  %z = arith.constant 0 : i32
  memref.store %z, %m[] : memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @unwrap_private_to_memref() {
    %0 = acc.privatize : () -> !acc.private_type<memref<i32>>
    %1 = acc.unwrap_private %0 : !acc.private_type<memref<i32>> to memref<i32>
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %1[] : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unwrap_private_to_memref"}> ({
    %0 = "acc.privatize"() : () -> !acc.private_type<memref<i32>>
    %1 = "acc.unwrap_private"(%0) : (!acc.private_type<memref<i32>>) -> memref<i32>
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "memref.store"(%2, %1) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
