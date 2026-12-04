#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.concatenate`: Concatenates a list of tensors into a single tensor.
///
/// Concatenates a list input tensors and the output tensor with the same
/// dimension-rank.  The concatenation happens on the specified `dimension`
/// (0 <= dimension < dimRank).  The resulting `dimension` size is the
/// sum of all the input sizes for that dimension, while all the other
/// dimensions should have the same size in the input and output tensors.
///
/// Only statically-sized input tensors are accepted, while the output tensor
/// can be dynamically-sized.
///
/// Example:
///
/// ```mlir
/// %0 = sparse_tensor.concatenate %1, %2 { dimension = 0 : index }
///   : tensor<64x64xf64, #CSR>, tensor<64x64xf64, #CSR> to tensor<128x64xf64, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.concatenate",
    format = "$inputs attr-dict `:` type($inputs) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        StageWithSortSparseOp
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "inputs" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    verifier
)]
pub struct ConcatenateOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(int = "index")]
    pub dimension: Attribute<'a>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ConcatenateOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if v.ssa().operands(op).len() < 2 {
                return {
                    Err("Need at least two tensors to concatenate.".into())
                };
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept concatenate_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @concat_sparse_sparse(%arg0: tensor<2x4xf64, #SparseMatrix>,
                                %arg1: tensor<3x4xf64, #SparseMatrix>,
                                %arg2: tensor<4x4xf64, #SparseMatrix>) -> tensor<9x4xf64, #SparseMatrix> {
  %0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
       : tensor<2x4xf64, #SparseMatrix>,
         tensor<3x4xf64, #SparseMatrix>,
         tensor<4x4xf64, #SparseMatrix> to tensor<9x4xf64, #SparseMatrix>
  return %0 : tensor<9x4xf64, #SparseMatrix>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @concat_sparse_sparse(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<3x4xf64, #sparse>, %arg2: tensor<4x4xf64, #sparse>) -> tensor<9x4xf64, #sparse> {
    %0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index} : tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse>, tensor<4x4xf64, #sparse> to tensor<9x4xf64, #sparse>
    return %0 : tensor<9x4xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse>, tensor<4x4xf64, #sparse>) -> tensor<9x4xf64, #sparse>, sym_name = "concat_sparse_sparse"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<3x4xf64, #sparse>, %arg2: tensor<4x4xf64, #sparse>):
    %0 = "sparse_tensor.concatenate"(%arg0, %arg1, %arg2) <{dimension = 0 : index}> : (tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse>, tensor<4x4xf64, #sparse>) -> tensor<9x4xf64, #sparse>
    "func.return"(%0) : (tensor<9x4xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concatenate_accept_1 {
            input: r#"#MAT_D_C = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed)
}>

#MAT_C_C_P = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : compressed, d0 : compressed)
}>

#MAT_C_D_P = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : compressed, d0 : dense)
}>

func.func @foo(%arg0: tensor<2x4xf64, #MAT_C_C_P>,
               %arg1: tensor<3x4xf64, #MAT_C_D_P>,
           %arg2: tensor<4x4xf64, #MAT_D_C>) -> tensor<9x4xf64> {
  %0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
       : tensor<2x4xf64, #MAT_C_C_P>, tensor<3x4xf64, #MAT_C_D_P>, tensor<4x4xf64, #MAT_D_C> to tensor<9x4xf64>
  return %0 : tensor<9x4xf64>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : compressed, d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : compressed, d0 : dense) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @foo(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<3x4xf64, #sparse1>, %arg2: tensor<4x4xf64, #sparse2>) -> tensor<9x4xf64> {
    %0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index} : tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse1>, tensor<4x4xf64, #sparse2> to tensor<9x4xf64>
    return %0 : tensor<9x4xf64>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : compressed, d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : compressed, d0 : dense) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse1>, tensor<4x4xf64, #sparse2>) -> tensor<9x4xf64>, sym_name = "foo"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<3x4xf64, #sparse1>, %arg2: tensor<4x4xf64, #sparse2>):
    %0 = "sparse_tensor.concatenate"(%arg0, %arg1, %arg2) <{dimension = 0 : index}> : (tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse1>, tensor<4x4xf64, #sparse2>) -> tensor<9x4xf64>
    "func.return"(%0) : (tensor<9x4xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify concatenate_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>, tensor<3x4xf64, #sparse>, tensor<4x4xf64, #sparse>) -> tensor<9x4xf64, #sparse>, sym_name = "concat_sparse_sparse"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<3x4xf64, #sparse>, %arg2: tensor<4x4xf64, #sparse>):
    %0 = "sparse_tensor.concatenate"() <{dimension = 0 : index}> : () -> tensor<9x4xf64, #sparse>
    "func.return"(%0) : (tensor<9x4xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"Need at least two tensors to concatenate."#,
        }
    }
}
