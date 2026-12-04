#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Copies the data from the source to the destination memref.
///
/// Usage:
///
/// ```mlir
/// memref.copy %arg0, %arg1 : memref<?xf32> to memref<?xf32>
/// ```
///
/// Source and destination are expected to have the same element type and shape.
/// Otherwise, the result is undefined. They may have different layouts.
#[mlir::op(
    "memref.copy",
    format = "$source `,` $target attr-dict `:` type($source) `to` type($target)",
    traits(
        SameOperandsElementType,
        SameOperandsShape
    ),
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    kinds(operands = [
        K::MemRef,
        K::MemRef
    ]),
    types(
        "source" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "target" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CopyOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(target_ty)]
    pub target: ValueId,
    pub source_ty: Type<'a>,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept copy_accept_0 {
            input: r#"func.func @self_copy(%m1: memref<?xf32>) {
  memref.copy %m1, %m1 : memref<?xf32> to memref<?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @self_copy(%arg0: memref<?xf32>) {
    memref.copy %arg0, %arg0 : memref<?xf32> to memref<?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> (), sym_name = "self_copy"}> ({
  ^bb0(%arg0: memref<?xf32>):
    "memref.copy"(%arg0, %arg0) : (memref<?xf32>, memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept copy_accept_1 {
            input: r#"func.func @copying_rank0(%arg0 : memref<i32>, %arg1 : memref<i32>) {
  memref.copy %arg0, %arg1 : memref<i32> to memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @copying_rank0(%arg0: memref<i32>, %arg1: memref<i32>) {
    memref.copy %arg0, %arg1 : memref<i32> to memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "copying_rank0"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    "memref.copy"(%arg0, %arg1) : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept copy_accept_2 {
            input: r#"func.func @self_copy(%arg0 : memref<2x3x?x4xf32>) {

  memref.copy %arg0, %arg0 : memref<2x3x?x4xf32> to memref<2x3x?x4xf32>

  return
}
"#,
            custom: r#"module {
  func.func @self_copy(%arg0: memref<2x3x?x4xf32>) {
    memref.copy %arg0, %arg0 : memref<2x3x?x4xf32> to memref<2x3x?x4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3x?x4xf32>) -> (), sym_name = "self_copy"}> ({
  ^bb0(%arg0: memref<2x3x?x4xf32>):
    "memref.copy"(%arg0, %arg0) : (memref<2x3x?x4xf32>, memref<2x3x?x4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
