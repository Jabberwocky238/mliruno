#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.reduce`: Custom reduction operation utilized within linalg.generic
///
/// Defines a computation with a `linalg.generic` operation that takes two
/// operands and an identity value and reduces all stored values down to a
/// single result based on the computation in the region.
///
/// The region must contain exactly one block taking two arguments. The block
/// must end with a sparse_tensor.yield and the output must match the input
/// argument types.
///
/// Note that this operation is only required for custom reductions beyond
/// the standard reduction operations (add, sub, or, xor) that can be
/// sparsified by merely reducing the stored values. More elaborate reduction
/// operations (mul, and, min, max, etc.) would need to account for implicit
/// zeros as well. They can still be handled using this custom reduction
/// operation. The `linalg.generic` `iterator_types` defines which indices
/// are being reduced. When the associated operands are used in an operation,
/// a reduction will occur. The use of this explicit `reduce` operation
/// is not required in most cases.
///
/// Example of Matrix->Vector reduction using max(product(x_i), 100):
///
/// ```mlir
/// %cf1 = arith.constant 1.0 : f64
/// %cf100 = arith.constant 100.0 : f64
/// %C = tensor.empty(...)
/// %0 = linalg.generic #trait
///    ins(%A: tensor<?x?xf64, #SparseMatrix>)
///   outs(%C: tensor<?xf64, #SparseVector>) {
///   ^bb0(%a: f64, %c: f64) :
///     %result = sparse_tensor.reduce %c, %a, %cf1 : f64 {
///         ^bb0(%arg0: f64, %arg1: f64):
///           %0 = arith.mulf %arg0, %arg1 : f64
///           %cmp = arith.cmpf "ogt", %0, %cf100 : f64
///           %ret = arith.select %cmp, %cf100, %0 : f64
///           sparse_tensor.yield %ret : f64
///       }
///     linalg.yield %result : f64
/// } -> tensor<?xf64, #SparseVector>
/// ```
#[mlir::op(
    "sparse_tensor.reduce",
    format = "$x `,` $y `,` $identity attr-dict `:` type($output) $region",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "x" = Tp::Not(&Tp::Token),
        "y" = Tp::Not(&Tp::Token),
        "identity" = Tp::Not(&Tp::Token),
        "output" = Tp::Not(&Tp::Token)
    )
)]
pub struct ReduceOp<'a> {
    #[slot(output)]
    pub x: ValueId,
    #[slot(output)]
    pub y: ValueId,
    #[slot(output)]
    pub identity: ValueId,
    pub region: RegionId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduce_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_reduce_2d_to_1d(%arg0: f64, %arg1: f64) -> f64 {
  %cf0 = arith.constant 0.0 : f64
  %r = sparse_tensor.reduce %arg0, %arg1, %cf0 : f64 {
      ^bb0(%x: f64, %y: f64):
        sparse_tensor.yield %x : f64
    }
  return %r : f64
}
"#,
            custom: r#"module {
  func.func @sparse_reduce_2d_to_1d(%arg0: f64, %arg1: f64) -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = sparse_tensor.reduce %arg0, %arg1, %cst : f64 {
    ^bb0(%arg2: f64, %arg3: f64):
      sparse_tensor.yield %arg2 : f64
    }
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, f64) -> f64, sym_name = "sparse_reduce_2d_to_1d"}> ({
  ^bb0(%arg0: f64, %arg1: f64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.reduce"(%arg0, %arg1, %0) ({
    ^bb0(%arg2: f64, %arg3: f64):
      "sparse_tensor.yield"(%arg2) : (f64) -> ()
    }) : (f64, f64, f64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_accept_1 {
            input: r#"#BSR = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i floordiv 2 : dense,
    j floordiv 2 : compressed,
    i mod 2 : dense,
    j mod 2 : dense)
}>

#trait_SDDMM = {
  indexing_maps = [
    affine_map<(i,j,k) -> (i,k)>,  // A
    affine_map<(i,j,k) -> (k,j)>,  // B
    affine_map<(i,j,k) -> (i,j)>   // S (in/out)
  ],
  iterator_types = ["parallel", "parallel", "reduction"],
  doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)"
}

func.func @SDDMM_block(%args: tensor<?x?xf32, #BSR>,
                       %arga: tensor<?x?xf32>,
                       %argb: tensor<?x?xf32>) -> tensor<?x?xf32, #BSR> {
  %result = linalg.generic #trait_SDDMM
      ins(%arga, %argb: tensor<?x?xf32>, tensor<?x?xf32>)
      outs(%args: tensor<?x?xf32, #BSR>) {
        ^bb(%a: f32, %b: f32, %s: f32):
           %f0 = arith.constant 0.0 : f32
           %u = sparse_tensor.unary %s : f32 to f32
             present={
                ^bb0(%p: f32):
                  %mul = arith.mulf %a, %b : f32
                  sparse_tensor.yield %mul : f32
             }
             absent={}
           %r = sparse_tensor.reduce %s, %u, %f0 : f32 {
              ^bb0(%p: f32, %q: f32):
                %add = arith.addf %p, %q : f32
                sparse_tensor.yield %add : f32
            }
           linalg.yield %r : f32
      } -> tensor<?x?xf32, #BSR>
  return %result : tensor<?x?xf32, #BSR>
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
module {
  func.func @SDDMM_block(%arg0: tensor<?x?xf32, #sparse>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32, #sparse> {
    %0 = linalg.generic {doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg1, %arg2 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg0 : tensor<?x?xf32, #sparse>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %cst = arith.constant 0.000000e+00 : f32
      %1 = sparse_tensor.unary %out : f32 to f32
       present = {
      ^bb0(%arg3: f32):
        %3 = arith.mulf %in, %in_0 : f32
        sparse_tensor.yield %3 : f32
      }
       absent = {
      }
      %2 = sparse_tensor.reduce %out, %1, %cst : f32 {
      ^bb0(%arg3: f32, %arg4: f32):
        %3 = arith.addf %arg3, %arg4 : f32
        sparse_tensor.yield %3 : f32
      }
      linalg.yield %2 : f32
    } -> tensor<?x?xf32, #sparse>
    return %0 : tensor<?x?xf32, #sparse>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>, sym_name = "SDDMM_block"}> ({
  ^bb0(%arg0: tensor<?x?xf32, #sparse>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %0 = "linalg.generic"(%arg1, %arg2, %arg0) <{doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %2 = "sparse_tensor.unary"(%arg5) ({
      ^bb0(%arg8: f32):
        %5 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "sparse_tensor.yield"(%5) : (f32) -> ()
      }, {
      }) : (f32) -> f32
      %3 = "sparse_tensor.reduce"(%arg5, %2, %1) ({
      ^bb0(%arg6: f32, %arg7: f32):
        %4 = "arith.addf"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "sparse_tensor.yield"(%4) : (f32) -> ()
      }) : (f32, f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32, #sparse>) -> tensor<?x?xf32, #sparse>
    "func.return"(%0) : (tensor<?x?xf32, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_accept_2 {
            input: r#"#BSR = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i floordiv 2 : dense,
    j floordiv 2 : compressed,
    i mod 2 : dense,
    j mod 2 : dense)
}>

#trait_SDDMM = {
  indexing_maps = [
    affine_map<(i,j,k) -> (i,k)>,  // A
    affine_map<(i,j,k) -> (k,j)>,  // B
    affine_map<(i,j,k) -> (i,j)>   // S (in/out)
  ],
  iterator_types = ["parallel", "parallel", "reduction"],
  doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)"
}

module {
  func.func @SDDMM_block(%args: tensor<?x?xf32, #BSR>,
                         %arga: tensor<?x?xf32>,
                         %argb: tensor<?x?xf32>) -> tensor<?x?xf32, #BSR> {
    %result = linalg.generic #trait_SDDMM
      ins(%arga, %argb: tensor<?x?xf32>, tensor<?x?xf32>)
      outs(%args: tensor<?x?xf32, #BSR>) {
        ^bb(%a: f32, %b: f32, %s: f32):
           %f0 = arith.constant 0.0 : f32
           %u = sparse_tensor.unary %s : f32 to f32
             present={
                ^bb0(%p: f32):
                  %mul = arith.mulf %a, %b : f32
                  sparse_tensor.yield %mul : f32
             }
             absent={}
           %r = sparse_tensor.reduce %s, %u, %f0 : f32 {
              ^bb0(%p: f32, %q: f32):
                %add = arith.addf %p, %q : f32
                sparse_tensor.yield %add : f32
            }
           linalg.yield %r : f32
      } -> tensor<?x?xf32, #BSR>
    return %result : tensor<?x?xf32, #BSR>
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
module {
  func.func @SDDMM_block(%arg0: tensor<?x?xf32, #sparse>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32, #sparse> {
    %0 = linalg.generic {doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg1, %arg2 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg0 : tensor<?x?xf32, #sparse>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %cst = arith.constant 0.000000e+00 : f32
      %1 = sparse_tensor.unary %out : f32 to f32
       present = {
      ^bb0(%arg3: f32):
        %3 = arith.mulf %in, %in_0 : f32
        sparse_tensor.yield %3 : f32
      }
       absent = {
      }
      %2 = sparse_tensor.reduce %out, %1, %cst : f32 {
      ^bb0(%arg3: f32, %arg4: f32):
        %3 = arith.addf %arg3, %arg4 : f32
        sparse_tensor.yield %3 : f32
      }
      linalg.yield %2 : f32
    } -> tensor<?x?xf32, #sparse>
    return %0 : tensor<?x?xf32, #sparse>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>, sym_name = "SDDMM_block"}> ({
  ^bb0(%arg0: tensor<?x?xf32, #sparse>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %0 = "linalg.generic"(%arg1, %arg2, %arg0) <{doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %2 = "sparse_tensor.unary"(%arg5) ({
      ^bb0(%arg8: f32):
        %5 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "sparse_tensor.yield"(%5) : (f32) -> ()
      }, {
      }) : (f32) -> f32
      %3 = "sparse_tensor.reduce"(%arg5, %2, %1) ({
      ^bb0(%arg6: f32, %arg7: f32):
        %4 = "arith.addf"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "sparse_tensor.yield"(%4) : (f32) -> ()
      }) : (f32, f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32, #sparse>) -> tensor<?x?xf32, #sparse>
    "func.return"(%0) : (tensor<?x?xf32, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
