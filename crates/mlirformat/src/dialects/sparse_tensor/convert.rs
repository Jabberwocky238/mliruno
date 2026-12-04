#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.convert`: Converts between different tensor types
///
/// Converts one sparse or dense tensor type to another tensor type. The rank
/// of the source and destination types must match exactly, and the dimension
/// sizes must either match exactly or relax from a static to a dynamic size.
/// The sparse encoding of the two types can obviously be completely different.
/// The name `convert` was preferred over `cast`, since the operation may incur
/// a non-trivial cost.
///
/// When converting between two different sparse tensor types, only explicitly
/// stored values are moved from one underlying sparse storage format to
/// the other. When converting from an unannotated dense tensor type to a
/// sparse tensor type, an explicit test for nonzero values is used. When
/// converting to an unannotated dense tensor type, implicit zeroes in the
/// sparse storage format are made explicit. Note that the conversions can have
/// non-trivial costs associated with them, since they may involve elaborate
/// data structure transformations. Also, conversions from sparse tensor types
/// into dense tensor types may be infeasible in terms of storage requirements.
///
/// Trivial dense-to-dense convert will be removed by canonicalization while
/// trivial sparse-to-sparse convert will be removed by the sparse codegen. This
/// is because we use trivial sparse-to-sparse convert to tell bufferization
/// that the sparse codegen will expand the tensor buffer into sparse tensor
/// storage.
///
/// Examples:
///
/// ```mlir
/// %0 = sparse_tensor.convert %a : tensor<32x32xf32> to tensor<32x32xf32, #CSR>
/// %1 = sparse_tensor.convert %a : tensor<32x32xf32> to tensor<?x?xf32, #CSR>
/// %2 = sparse_tensor.convert %b : tensor<8x8xi32, #CSC> to tensor<8x8xi32, #CSR>
/// %3 = sparse_tensor.convert %c : tensor<4x8xf64, #CSR> to tensor<4x?xf64, #CSC>
///
/// // The following conversion is not allowed (since it would require a
/// // runtime assertion that the source's dimension size is actually 100).
/// %4 = sparse_tensor.convert %d : tensor<?xf64> to tensor<100xf64, #SV>
/// ```
#[mlir::op(
    "sparse_tensor.convert",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        StageWithSortSparseOp
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "source" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ConvertOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_accept_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
func.func @sparse_in(%arg0: tensor<64x64xf32, #sparse>) -> tensor<64x64xf32> {
  %0 = sparse_tensor.convert %arg0 : tensor<64x64xf32, #sparse> to tensor<64x64xf32>
  return %0 : tensor<64x64xf32>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_in(%arg0: tensor<64x64xf32, #sparse>) -> tensor<64x64xf32> {
    %0 = sparse_tensor.convert %arg0 : tensor<64x64xf32, #sparse> to tensor<64x64xf32>
    return %0 : tensor<64x64xf32>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64x64xf32, #sparse>) -> tensor<64x64xf32>, sym_name = "sparse_in"}> ({
  ^bb0(%arg0: tensor<64x64xf32, #sparse>):
    %0 = "sparse_tensor.convert"(%arg0) : (tensor<64x64xf32, #sparse>) -> tensor<64x64xf32>
    "func.return"(%0) : (tensor<64x64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_accept_1 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
func.func @sparse_out(%arg0: tensor<64x64xf32>) -> tensor<64x64xf32, #sparse> {
  %0 = sparse_tensor.convert %arg0 : tensor<64x64xf32> to tensor<64x64xf32, #sparse>
  return %0 : tensor<64x64xf32, #sparse>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_out(%arg0: tensor<64x64xf32>) -> tensor<64x64xf32, #sparse> {
    %0 = sparse_tensor.convert %arg0 : tensor<64x64xf32> to tensor<64x64xf32, #sparse>
    return %0 : tensor<64x64xf32, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64x64xf32>) -> tensor<64x64xf32, #sparse>, sym_name = "sparse_out"}> ({
  ^bb0(%arg0: tensor<64x64xf32>):
    %0 = "sparse_tensor.convert"(%arg0) : (tensor<64x64xf32>) -> tensor<64x64xf32, #sparse>
    "func.return"(%0) : (tensor<64x64xf32, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_accept_2 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_convert_1d_to_sparse(%arg0: tensor<64xf32>) -> tensor<64xf32, #SparseVector> {
  %0 = sparse_tensor.convert %arg0 : tensor<64xf32> to tensor<64xf32, #SparseVector>
  return %0 : tensor<64xf32, #SparseVector>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_convert_1d_to_sparse(%arg0: tensor<64xf32>) -> tensor<64xf32, #sparse> {
    %0 = sparse_tensor.convert %arg0 : tensor<64xf32> to tensor<64xf32, #sparse>
    return %0 : tensor<64xf32, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>) -> tensor<64xf32, #sparse>, sym_name = "sparse_convert_1d_to_sparse"}> ({
  ^bb0(%arg0: tensor<64xf32>):
    %0 = "sparse_tensor.convert"(%arg0) : (tensor<64xf32>) -> tensor<64xf32, #sparse>
    "func.return"(%0) : (tensor<64xf32, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
