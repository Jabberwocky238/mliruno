#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.lvl`: level index operation
///
/// The `sparse_tensor.lvl` behaves similar to `tensor.dim` operation.
/// It takes a sparse tensor and a level operand of type `index` and returns
/// the size of the requested level of the given sparse tensor.
/// If the sparse tensor has an identity dimension to level mapping, it returns
/// the same result as `tensor.dim`.
/// If the level index is out of bounds, the behavior is undefined.
///
/// Example:
///
/// ```mlir
/// #BSR = #sparse_tensor.encoding<{
///   map = ( i, j ) ->
///     ( i floordiv 2 : dense,
///       j floordiv 3 : compressed,
///       i mod 2      : dense,
///       j mod 3      : dense
///     )
/// }>
///
/// // Always returns 2 (4 floordiv 2), can be constant folded:
/// %c0 = arith.constant 0 : index
/// %x = sparse_tensor.lvl %A, %c0 : tensor<4x?xf32, #BSR>
///
/// // Return the dynamic dimension of %A computed by %j mod 3.
/// %c1 = arith.constant 1 : index
/// %y = sparse_tensor.lvl %A, %c1 : tensor<4x?xf32, #BSR>
///
/// // Always return 3 (since j mod 3 < 3), can be constant fold
/// %c3 = arith.constant 3 : index
/// %y = sparse_tensor.lvl %A, %c3 : tensor<4x?xf32, #BSR>
/// ```
#[mlir::op(
    "sparse_tensor.lvl",
    format = "attr-dict $source `,` $index `:` type($source)",
    results(result),
    traits(ConditionallySpeculatable),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Index
        ],
        results = [K::Index]
    ),
    types(
        "source" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "index" = Tp::Index,
        "result" = Tp::Index
    )
)]
pub struct LvlOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for LvlOp<'a> {
    /// `LvlOp::getSpeculatability` (SparseTensorDialect.cpp): a constant level
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if crate::interfaces::constant_int(ssa, LvlOp::index(ssa, op)).is_some() { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept lvl_accept_0 {
            input: r#"#BSR = #sparse_tensor.encoding<{
  map = ( i, j ) ->
  ( i floordiv 2 : dense,
    j floordiv 3 : compressed,
    i mod 2      : dense,
    j mod 3      : dense
  )
}>

func.func @sparse_lvl(%arg0: index, %t : tensor<?x?xi32, #BSR>) -> index {
  %l0 = sparse_tensor.lvl %t, %arg0 : tensor<?x?xi32, #BSR>
  return  %l0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
module {
  func.func @sparse_lvl(%arg0: index, %arg1: tensor<?x?xi32, #sparse>) -> index {
    %0 = sparse_tensor.lvl %arg1, %arg0 : tensor<?x?xi32, #sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (index, tensor<?x?xi32, #sparse>) -> index, sym_name = "sparse_lvl"}> ({
  ^bb0(%arg0: index, %arg1: tensor<?x?xi32, #sparse>):
    %0 = "sparse_tensor.lvl"(%arg1, %arg0) : (tensor<?x?xi32, #sparse>, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
