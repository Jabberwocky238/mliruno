#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.unary`: Unary set operation utilized within linalg.generic
///
/// Defines a computation with a `linalg.generic` operation that takes a single
/// operand and executes one of two regions depending on whether the operand is
/// nonzero (i.e. stored explicitly in the sparse storage format).
///
/// Two regions are defined for the operation must appear in this order:
/// - present (elements present in the sparse tensor)
/// - absent (elements not present in the sparse tensor)
///
/// Each region contains a single block describing the computation and result.
/// A non-empty block must end with a sparse_tensor.yield and the return type
/// must match the type of `output`. The primary region's block has one
/// argument, while the missing region's block has zero arguments. The
/// absent region may only generate constants or values already computed
/// on entry of the `linalg.generic` operation.
///
/// A region may also be declared empty (i.e. `absent={}`), indicating that the
/// region does not contribute to the output.
///
/// Due to the possibility of empty regions, i.e. lack of a value for certain
/// cases, the result of this operation may only feed directly into the output
/// of the `linalg.generic` operation or into into a custom reduction
/// `sparse_tensor.reduce` operation that follows in the same region.
///
/// Example of A+1, restricted to existing elements:
///
/// ```mlir
/// %C = tensor.empty(...) : tensor<?xf64, #SparseVector>
/// %0 = linalg.generic #trait
///    ins(%A: tensor<?xf64, #SparseVector>)
///   outs(%C: tensor<?xf64, #SparseVector>) {
///   ^bb0(%a: f64, %c: f64) :
///     %result = sparse_tensor.unary %a : f64 to f64
///       present={
///       ^bb0(%arg0: f64):
///         %cf1 = arith.constant 1.0 : f64
///         %ret = arith.addf %arg0, %cf1 : f64
///         sparse_tensor.yield %ret : f64
///       }
///       absent={}
///     linalg.yield %result : f64
/// } -> tensor<?xf64, #SparseVector>
/// ```
///
/// Example returning +1 for existing values and -1 for missing values:
///
/// ```mlir
/// %p1 = arith.constant  1 : i32
/// %m1 = arith.constant -1 : i32
/// %C = tensor.empty(...) : tensor<?xi32, #SparseVector>
/// %1 = linalg.generic #trait
///    ins(%A: tensor<?xf64, #SparseVector>)
///   outs(%C: tensor<?xi32, #SparseVector>) {
///   ^bb0(%a: f64, %c: i32) :
///     %result = sparse_tensor.unary %a : f64 to i32
///       present={
///       ^bb0(%x: f64):
///         sparse_tensor.yield %p1 : i32
///       }
///       absent={
///         sparse_tensor.yield %m1 : i32
///       }
///     linalg.yield %result : i32
/// } -> tensor<?xi32, #SparseVector>
/// ```
///
/// Example showing a structural inversion (existing values become missing in
/// the output, while missing values are filled with 1):
///
/// ```mlir
/// %c1 = arith.constant 1 : i64
/// %C = tensor.empty(...) : tensor<?xi64, #SparseVector>
/// %2 = linalg.generic #trait
///    ins(%A: tensor<?xf64, #SparseVector>)
///   outs(%C: tensor<?xi64, #SparseVector>) {
///   ^bb0(%a: f64, %c: i64) :
///     %result = sparse_tensor.unary %a : f64 to i64
///       present={}
///       absent={
///         sparse_tensor.yield %c1 : i64
///       }
///     linalg.yield %result : i64
/// } -> tensor<?xi64, #SparseVector>
/// ```
#[mlir::op(
    "sparse_tensor.unary",
    format = "$x attr-dict `:` type($x) `to` type($output) `\\n` `present` `=` $presentRegion `\\n` `absent` `=` $absentRegion",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "x" = Tp::Not(&Tp::Token),
        "output" = Tp::Not(&Tp::Token)
    )
)]
pub struct UnaryOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[region(name = "presentRegion")]
    pub present_region: RegionId,
    #[region(name = "absentRegion")]
    pub absent_region: RegionId,
    pub x_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unary_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_unary(%arg0: f64) -> i64 {
  %r = sparse_tensor.unary %arg0 : f64 to i64
    present={
      ^bb0(%x: f64):
        %ret = arith.fptosi %x : f64 to i64
        sparse_tensor.yield %ret : i64
    }
    absent={}
  return %r : i64
}
"#,
            custom: r#"module {
  func.func @sparse_unary(%arg0: f64) -> i64 {
    %0 = sparse_tensor.unary %arg0 : f64 to i64
     present = {
    ^bb0(%arg1: f64):
      %1 = arith.fptosi %arg1 : f64 to i64
      sparse_tensor.yield %1 : i64
    }
     absent = {
    }
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> i64, sym_name = "sparse_unary"}> ({
  ^bb0(%arg0: f64):
    %0 = "sparse_tensor.unary"(%arg0) ({
    ^bb0(%arg1: f64):
      %1 = "arith.fptosi"(%arg1) : (f64) -> i64
      "sparse_tensor.yield"(%1) : (i64) -> ()
    }, {
    }) : (f64) -> i64
    "func.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unary_accept_1 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_unary(%arg0: f64) -> f64 {
  %r = sparse_tensor.unary %arg0 : f64 to f64
    present={
      ^bb0(%x: f64):
        sparse_tensor.yield %x : f64
    } absent={
      ^bb0:
        %cf1 = arith.constant -1.0 : f64
        sparse_tensor.yield %cf1 : f64
    }
  return %r : f64
}
"#,
            custom: r#"module {
  func.func @sparse_unary(%arg0: f64) -> f64 {
    %0 = sparse_tensor.unary %arg0 : f64 to f64
     present = {
    ^bb0(%arg1: f64):
      sparse_tensor.yield %arg1 : f64
    }
     absent = {
      %cst = arith.constant -1.000000e+00 : f64
      sparse_tensor.yield %cst : f64
    }
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> f64, sym_name = "sparse_unary"}> ({
  ^bb0(%arg0: f64):
    %0 = "sparse_tensor.unary"(%arg0) ({
    ^bb0(%arg1: f64):
      "sparse_tensor.yield"(%arg1) : (f64) -> ()
    }, {
      %1 = "arith.constant"() <{value = -1.000000e+00 : f64}> : () -> f64
      "sparse_tensor.yield"(%1) : (f64) -> ()
    }) : (f64) -> f64
    "func.return"(%0) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unary_accept_2 {
            input: r#"#SM = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>

#trait = {
  indexing_maps = [
    affine_map<(i,j) -> (i,j)> // A
  ],
  iterator_types = ["parallel", "parallel"],
  doc = "A(i,j) += 2.0 where A(i,j) != 0"
}

module {
  func.func @add_only_where_nonzero(%argA: tensor<8x8xf64, #SM>) -> tensor<8x8xf64, #SM> {
    %c = arith.constant 2.0 : f64
    %result = linalg.generic #trait
      outs(%argA: tensor<8x8xf64, #SM>) {
        ^bb(%a: f64):
           %u = sparse_tensor.unary %a : f64 to f64
             present={
                ^bb0(%p: f64):
                  %add = arith.addf %p, %c : f64
                  sparse_tensor.yield %add : f64
             }
             absent={}
           linalg.yield %u : f64
    } -> tensor<8x8xf64, #SM>
    return %result : tensor<8x8xf64, #SM>
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @add_only_where_nonzero(%arg0: tensor<8x8xf64, #sparse>) -> tensor<8x8xf64, #sparse> {
    %cst = arith.constant 2.000000e+00 : f64
    %0 = linalg.generic {doc = "A(i,j) += 2.0 where A(i,j) != 0", indexing_maps = [#map], iterator_types = ["parallel", "parallel"]} outs(%arg0 : tensor<8x8xf64, #sparse>) {
    ^bb0(%out: f64):
      %1 = sparse_tensor.unary %out : f64 to f64
       present = {
      ^bb0(%arg1: f64):
        %2 = arith.addf %arg1, %cst : f64
        sparse_tensor.yield %2 : f64
      }
       absent = {
      }
      linalg.yield %1 : f64
    } -> tensor<8x8xf64, #sparse>
    return %0 : tensor<8x8xf64, #sparse>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x8xf64, #sparse>) -> tensor<8x8xf64, #sparse>, sym_name = "add_only_where_nonzero"}> ({
  ^bb0(%arg0: tensor<8x8xf64, #sparse>):
    %0 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %1 = "linalg.generic"(%arg0) <{doc = "A(i,j) += 2.0 where A(i,j) != 0", indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: f64):
      %2 = "sparse_tensor.unary"(%arg1) ({
      ^bb0(%arg2: f64):
        %3 = "arith.addf"(%arg2, %0) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "sparse_tensor.yield"(%3) : (f64) -> ()
      }, {
      }) : (f64) -> f64
      "linalg.yield"(%2) : (f64) -> ()
    }) : (tensor<8x8xf64, #sparse>) -> tensor<8x8xf64, #sparse>
    "func.return"(%1) : (tensor<8x8xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
