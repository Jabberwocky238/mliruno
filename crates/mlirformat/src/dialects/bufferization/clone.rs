#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.clone`: clone a memref
///
/// Clones the data in the input view into an implicitly defined output view.
///
/// Usage:
///
/// ```mlir
/// %arg1 = bufferization.clone %arg0 : memref<?xf32> to memref<?xf32>
/// ```
///
/// Valid implementations of this operation may alias the input and output
/// views or create an actual copy. Mutating the source or result
/// of the clone operation after the clone operation thus leads to undefined
/// behavior.
#[mlir::op(
    "bufferization.clone",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    results(output),
    effects(
        read(operand = 0),
        write(result = 0),
        alloc(result = 0)
    ),
    kinds(operands = [K::MemRef]),
    types("input" = Tp::And(&[
        Tp::BaseMemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct CloneOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept clone_accept_0 {
            input: r#"func.func @clone_and_cast(%arg0: memref<?xf32>) -> memref<32xf32> {
  %0 = bufferization.clone %arg0 : memref<?xf32> to memref<32xf32>
  memref.dealloc %arg0 : memref<?xf32>
  return %0 : memref<32xf32>
}
"#,
            custom: r#"module {
  func.func @clone_and_cast(%arg0: memref<?xf32>) -> memref<32xf32> {
    %0 = bufferization.clone %arg0 : memref<?xf32> to memref<32xf32>
    memref.dealloc %arg0 : memref<?xf32>
    return %0 : memref<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<32xf32>, sym_name = "clone_and_cast"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "bufferization.clone"(%arg0) : (memref<?xf32>) -> memref<32xf32>
    "memref.dealloc"(%arg0) : (memref<?xf32>) -> ()
    "func.return"(%0) : (memref<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept clone_accept_1 {
            input: r#"func.func @clone_before_dealloc(%arg0: memref<?xf32>) -> memref<?xf32> {
  %0 = bufferization.clone %arg0 : memref<?xf32> to memref<?xf32>
  memref.dealloc %arg0 : memref<?xf32>
  return %0 : memref<?xf32>
}
"#,
            custom: r#"module {
  func.func @clone_before_dealloc(%arg0: memref<?xf32>) -> memref<?xf32> {
    %0 = bufferization.clone %arg0 : memref<?xf32> to memref<?xf32>
    memref.dealloc %arg0 : memref<?xf32>
    return %0 : memref<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<?xf32>, sym_name = "clone_before_dealloc"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "bufferization.clone"(%arg0) : (memref<?xf32>) -> memref<?xf32>
    "memref.dealloc"(%arg0) : (memref<?xf32>) -> ()
    "func.return"(%0) : (memref<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept clone_accept_2 {
            input: r#"func.func @clone_and_preceding_dealloc(%arg0: memref<?xf32>) -> memref<32xf32> {
  memref.dealloc %arg0 : memref<?xf32>
  %0 = bufferization.clone %arg0 : memref<?xf32> to memref<32xf32>
  return %0 : memref<32xf32>
}
"#,
            custom: r#"module {
  func.func @clone_and_preceding_dealloc(%arg0: memref<?xf32>) -> memref<32xf32> {
    memref.dealloc %arg0 : memref<?xf32>
    %0 = bufferization.clone %arg0 : memref<?xf32> to memref<32xf32>
    return %0 : memref<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<32xf32>, sym_name = "clone_and_preceding_dealloc"}> ({
  ^bb0(%arg0: memref<?xf32>):
    "memref.dealloc"(%arg0) : (memref<?xf32>) -> ()
    %0 = "bufferization.clone"(%arg0) : (memref<?xf32>) -> memref<32xf32>
    "func.return"(%0) : (memref<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
