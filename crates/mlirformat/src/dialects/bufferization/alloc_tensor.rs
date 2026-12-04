#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from bufferization.gen.rs ----

/// `bufferization.alloc_tensor`: allocate buffer for a tensor
///
/// `bufferization.alloc_tensor` materializes an uninitialized tensor with a
/// given shape (dynamic or static). It always bufferizes to a new buffer
/// allocation of the given shape. The optional `copy` operand specifies the
/// contents of the tensors. If no `copy` operand is specified, reading from the
/// result of an `alloc_tensor` op yields an undefined value.
///
/// If `copy` is specified, no dynamic sizes should be passed, since they are
/// the same as the dynamic sizes of the `copy` operand.
///
/// `alloc_tensor` is a helper op for bufferization. The operation is provided
/// as an anchor that marks the beginning of a new tensor SSA use-def chain. It
/// can be used to control in-place bufferization decisions during One-Shot
/// Bufferize: The bufferized result of a `bufferization.alloc_tensor` does not
/// alias with any other buffer, so it can be used to resolve read-after-write
/// conflicts that would have been introduced by the in-place bufferization of
/// another op.
///
/// The optional `memory_space` attribute specifies the memory space when
/// bufferizing this op. The memory space is inferred from `copy` if specified.
/// If neither `copy` nor `memory_space` is specified, the default memory space
/// is used during bufferization.
///
/// The optional `size_hint` operand specifies the number of non-zero elements
/// for sparse tensors. The value of `size_hint` should be not less than 1 and
/// not larger than the linear size of the corresponding dense tensor type. If
/// this requirement is not met, the behavior of the operator is undefined.
///
/// Both dense and sparse tensor types are supported. The result of a
/// `bufferization.alloc_tensor` is a tensor value that can be used like any
/// other tensor value. In practice, it is often used as the "out" operand of
/// another op. Sparse tensor allocations should always be used in a local
/// construction operation and never escape the function boundary directly.
///
/// Example:
///
/// ```mlir
/// %c = bufferization.alloc_tensor(%d1, %d2) : tensor<?x?xf32, #SparseMatrix>
/// %0 = linalg.matmul
///   ins(%a, %b: tensor<?x?xf32, #SparseMatrix>, tensor<?x?xf32, #SparseMatrix>)
///   outs(%c: tensor<?x?xf32, #SparseMatrix>) -> tensor<?x?xf32, #SparseMatrix>
/// return %0 : tensor<?x?xf32, #SparseMatrix>
/// ```
///
/// ```mlir
/// %c = bufferization.alloc_tensor(%d1, %d2) size_hint = %noe
///   : tensor<?x?xf32, #SparseMatrix>
/// ```
///
/// Note: An `alloc_tensor` with a `copy` should also be expressed as an
/// `alloc_tensor` without `copy`, followed by a `copy_tensor`.
#[mlir::op(
    "bufferization.alloc_tensor",
    format = "`(` $dynamic_sizes `)` (`copy` `(` $copy^ `)`)? (`size_hint` `` `=` `` $size_hint^)? attr-dict `:` type($result)",
    results(result),
    traits(AttrSizedOperandSegments),
    kinds(results = [K::Tensor]),
    types(
        "dynamic_sizes" = Tp::Index,
        "copy" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "size_hint" = Tp::Index,
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct AllocTensorOp<'a> {
    #[slot(dynamic_sizes_ty)]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(result)]
    pub copy: Vec<ValueId>,
    #[slot(size_hint_ty)]
    pub size_hint: Vec<ValueId>,
    pub memory_space: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub size_hint_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloc_tensor_accept_0 {
            input: r#"func.func @return_alloc_tensor() -> (tensor<5xf32>) {
  %0 = bufferization.alloc_tensor() : tensor<5xf32>
  return %0 : tensor<5xf32>
}
"#,
            custom: r#"module {
  func.func @return_alloc_tensor() -> tensor<5xf32> {
    %0 = bufferization.alloc_tensor() : tensor<5xf32>
    return %0 : tensor<5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<5xf32>, sym_name = "return_alloc_tensor"}> ({
    %0 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<5xf32>
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_tensor_accept_1 {
            input: r#"func.func @alloc_tesor_with_space_no_encoding() -> tensor<128xf32> {
  %0 = bufferization.alloc_tensor() {memory_space = 1 : i64} : tensor<128xf32>
  return %0 : tensor<128xf32>
}
"#,
            custom: r#"module {
  func.func @alloc_tesor_with_space_no_encoding() -> tensor<128xf32> {
    %0 = bufferization.alloc_tensor() {memory_space = 1 : i64} : tensor<128xf32>
    return %0 : tensor<128xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<128xf32>, sym_name = "alloc_tesor_with_space_no_encoding"}> ({
    %0 = "bufferization.alloc_tensor"() <{memory_space = 1 : i64, operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<128xf32>
    "func.return"(%0) : (tensor<128xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_tensor_accept_2 {
            input: r#"func.func @alloc_tensor_canonicalize() -> (tensor<4x5x?xf32>) {
  %c6 = arith.constant 6 : index
  %0 = bufferization.alloc_tensor(%c6) : tensor<4x5x?xf32>
  return %0 : tensor<4x5x?xf32>
}
"#,
            custom: r#"module {
  func.func @alloc_tensor_canonicalize() -> tensor<4x5x?xf32> {
    %c6 = arith.constant 6 : index
    %0 = bufferization.alloc_tensor(%c6) : tensor<4x5x?xf32>
    return %0 : tensor<4x5x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<4x5x?xf32>, sym_name = "alloc_tensor_canonicalize"}> ({
    %0 = "arith.constant"() <{value = 6 : index}> : () -> index
    %1 = "bufferization.alloc_tensor"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (index) -> tensor<4x5x?xf32>
    "func.return"(%1) : (tensor<4x5x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_tensor_cover_0 {
            input: r#"func.func @alloc_tensor_with_copy(%t: tensor<5xf32>) -> tensor<5xf32> {
  %0 = bufferization.alloc_tensor() copy(%t) : tensor<5xf32>
  return %0 : tensor<5xf32>
}
"#,
            custom: r#"module {
  func.func @alloc_tensor_with_copy(%arg0: tensor<5xf32>) -> tensor<5xf32> {
    %0 = bufferization.alloc_tensor() copy(%arg0) : tensor<5xf32>
    return %0 : tensor<5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>) -> tensor<5xf32>, sym_name = "alloc_tensor_with_copy"}> ({
  ^bb0(%arg0: tensor<5xf32>):
    %0 = "bufferization.alloc_tensor"(%arg0) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (tensor<5xf32>) -> tensor<5xf32>
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify alloc_tensor_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>) -> tensor<5xf32>, sym_name = "alloc_tensor_with_copy"}> ({
  ^bb0(%arg0: tensor<5xf32>):
    %0 = "bufferization.alloc_tensor"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1>}> : (tensor<5xf32>, tensor<5xf32>) -> tensor<5xf32>
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'bufferization.alloc_tensor' op operand #1 must be index, but got 'tensor<5xf32>'"#,
        }
    }
}
