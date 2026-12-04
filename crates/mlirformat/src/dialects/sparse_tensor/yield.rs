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
#[mlir::op(
    "sparse_tensor.yield",
    format = "$results attr-dict `:` type($results)",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            BinaryOp,
            UnaryOp,
            ReduceOp,
            SelectOp,
            ForeachOp,
            crate::dialects::sparse_tensor::IterateOp,
            crate::dialects::sparse_tensor::CoIterateOp
        ],
        IsTerminator
    ),
    effects(),
    types("results" = Tp::Not(&Tp::Token))
)]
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
        accept yield_cover_0 {
            input: r#"// Regression test for https://github.com/llvm/llvm-project/issues/177856:
// sparse_tensor.foreach over a rank-0 (scalar) dense tensor must not crash.
// The LoopEmitter called getValPosits() which invoked std::vector::back()
// on an empty container because no loop levels were entered for rank-0.

func.func @foreach_scalar_no_reduc(%arg0: tensor<i32>) {
  sparse_tensor.foreach in %arg0 : tensor<i32> do {
    ^bb0(%v: i32):
  }
  return
}

func.func @foreach_scalar_with_reduc(%arg0: tensor<i32>, %arg1: i32) -> i32 {
  %ret = sparse_tensor.foreach in %arg0 init(%arg1): tensor<i32>, i32 -> i32
  do {
    ^bb0(%v: i32, %r: i32):
      sparse_tensor.yield %v : i32
  }
  return %ret : i32
}
"#,
            custom: r#"module {
  func.func @foreach_scalar_no_reduc(%arg0: tensor<i32>) {
    sparse_tensor.foreach in %arg0 : tensor<i32> do {
    ^bb0(%arg1: i32):
    }
    return
  }
  func.func @foreach_scalar_with_reduc(%arg0: tensor<i32>, %arg1: i32) -> i32 {
    %0 = sparse_tensor.foreach in %arg0 init(%arg1) : tensor<i32>, i32 -> i32 do {
    ^bb0(%arg2: i32, %arg3: i32):
      sparse_tensor.yield %arg2 : i32
    }
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<i32>) -> (), sym_name = "foreach_scalar_no_reduc"}> ({
  ^bb0(%arg4: tensor<i32>):
    "sparse_tensor.foreach"(%arg4) ({
    ^bb0(%arg5: i32):
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<i32>, i32) -> i32, sym_name = "foreach_scalar_with_reduc"}> ({
  ^bb0(%arg0: tensor<i32>, %arg1: i32):
    %0 = "sparse_tensor.foreach"(%arg0, %arg1) ({
    ^bb0(%arg2: i32, %arg3: i32):
      "sparse_tensor.yield"(%arg2) : (i32) -> ()
    }) : (tensor<i32>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
