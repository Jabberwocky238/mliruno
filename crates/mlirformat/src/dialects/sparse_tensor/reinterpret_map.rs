#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.reinterpret_map`: Reinterprets the dimension/level maps of the source tensor
///
/// Reinterprets the dimension-to-level and level-to-dimension map specified in
/// `source` according to the type of `dest`.
/// `reinterpret_map` is a no-op and is introduced merely to resolve type conflicts.
/// It does not make any modification to the source tensor and source/dest tensors
/// are considered to be aliases.
///
/// `source` and `dest` tensors are "reinterpretable" if and only if they have
/// the exactly same storage at a low level.
/// That is, both `source` and `dest` has the same number of levels and level types,
/// and their shape is consistent before and after `reinterpret_map`.
///
/// Example:
/// ```mlir
/// #CSC = #sparse_tensor.encoding<{
///   map = (d0, d1) -> (d1: dense, d0: compressed)
/// }>
/// #CSR = #sparse_tensor.encoding<{
///   map = (d0, d1) -> (d0: dense, d1: compressed)
/// }>
/// %t1 = sparse_tensor.reinterpret_map %t0 : tensor<3x4xi32, #CSC> to tensor<4x3xi32, #CSR>
///
/// #BSR = #sparse_tensor.encoding<{
///   map = ( i, j ) -> ( i floordiv 2 : dense,
///                       j floordiv 3 : compressed,
///                       i mod 2      : dense,
///                       j mod 3      : dense
///   )
/// }>
/// #DSDD = #sparse_tensor.encoding<{
///   map = (i, j, k, l) -> (i: dense, j: compressed, k: dense, l: dense)
/// }>
/// %t1 = sparse_tensor.reinterpret_map %t0 : tensor<6x12xi32, #BSR> to tensor<3x4x2x3xi32, #DSDD>
/// ```
#[mlir::op(
    "sparse_tensor.reinterpret_map",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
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
pub struct ReinterpretMapOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reinterpret_map_accept_0 {
            input: r#"#BSR = #sparse_tensor.encoding<{
  map = ( i, j ) -> ( i floordiv 2 : dense,
                      j floordiv 3 : compressed,
                      i mod 2      : dense,
                      j mod 3      : dense
  )
}>

#DSDD = #sparse_tensor.encoding<{
  map = (i, j, k, l) -> (i: dense, j: compressed, k: dense, l: dense)
}>

func.func @sparse_reinterpret_map(%t0 : tensor<6x12xi32, #BSR>) -> tensor<3x4x2x3xi32, #DSDD> {
  %t1 = sparse_tensor.reinterpret_map %t0 : tensor<6x12xi32, #BSR>
                                         to tensor<3x4x2x3xi32, #DSDD>
  return %t1 : tensor<3x4x2x3xi32, #DSDD>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1, d2, d3) -> (d0 : dense, d1 : compressed, d2 : dense, d3 : dense) }>
module {
  func.func @sparse_reinterpret_map(%arg0: tensor<6x12xi32, #sparse>) -> tensor<3x4x2x3xi32, #sparse1> {
    %0 = sparse_tensor.reinterpret_map %arg0 : tensor<6x12xi32, #sparse> to tensor<3x4x2x3xi32, #sparse1>
    return %0 : tensor<3x4x2x3xi32, #sparse1>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1, d2, d3) -> (d0 : dense, d1 : compressed, d2 : dense, d3 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<6x12xi32, #sparse>) -> tensor<3x4x2x3xi32, #sparse1>, sym_name = "sparse_reinterpret_map"}> ({
  ^bb0(%arg0: tensor<6x12xi32, #sparse>):
    %0 = "sparse_tensor.reinterpret_map"(%arg0) : (tensor<6x12xi32, #sparse>) -> tensor<3x4x2x3xi32, #sparse1>
    "func.return"(%0) : (tensor<3x4x2x3xi32, #sparse1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
