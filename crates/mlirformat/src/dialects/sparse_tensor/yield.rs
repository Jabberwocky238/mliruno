#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.yield`: Yield from sparse_tensor set-like operations
///
/// Yields a value from within a `binary`, `unary`, `reduce`,
/// `select` or `foreach` block.
///
/// Example:
///
/// ```mlir
/// %0 = sparse_tensor.unary %a : i64 to i64 {
///   present={
///     ^bb0(%arg0: i64):
///       %cst = arith.constant 1 : i64
///       %ret = arith.addi %arg0, %cst : i64
///       sparse_tensor.yield %ret : i64
///   }
/// }
/// ```
#[mlir::op("sparse_tensor.yield", format = "$results attr-dict `:` type($results)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [BinaryOp, UnaryOp, ReduceOp, SelectOp, ForeachOp, crate::dialects::sparse_tensor::IterateOp, crate::dialects::sparse_tensor::CoIterateOp], IsTerminator), effects())]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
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
        accept yield_accept_1 {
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
        accept yield_accept_2 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_select(%arg0: f64) -> f64 {
  %cf0 = arith.constant 0.0 : f64
  %r = sparse_tensor.select %arg0 : f64 {
      ^bb0(%x: f64):
        %cmp = arith.cmpf "ogt", %x, %cf0 : f64
        sparse_tensor.yield %cmp : i1
    }
  return %r : f64
}
"#,
            custom: r#"module {
  func.func @sparse_select(%arg0: f64) -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = sparse_tensor.select %arg0 : f64 {
    ^bb0(%arg1: f64):
      %1 = arith.cmpf ogt, %arg1, %cst : f64
      sparse_tensor.yield %1 : i1
    }
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> f64, sym_name = "sparse_select"}> ({
  ^bb0(%arg0: f64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.select"(%arg0) ({
    ^bb0(%arg1: f64):
      %2 = "arith.cmpf"(%arg1, %0) <{fastmath = #arith.fastmath<none>, predicate = 2 : i64}> : (f64, f64) -> i1
      "sparse_tensor.yield"(%2) : (i1) -> ()
    }) : (f64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
