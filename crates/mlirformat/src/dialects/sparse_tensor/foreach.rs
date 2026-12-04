#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.foreach`: Iterates over elements in a tensor
///
/// Iterates over stored elements in a tensor (which are typically, but not always,
/// non-zero for sparse tensors) and executes the block.
///
/// `tensor`: the input tensor to iterate over.
/// `initArgs`: the initial loop argument to carry and update during each iteration.
/// `order`: an optional permutation affine map that specifies the order in which
/// the dimensions are visited (e.g., row first or column first). This is only
/// applicable when the input tensor is a non-annotated dense tensor.
///
/// For an input tensor with dim-rank `n`, the block must take `n + 1`
/// arguments (plus additional loop-carried variables as described below).
/// The first `n` arguments provide the dimension-coordinates of the element
/// being visited, and must all have `index` type.  The `(n+1)`-th argument
/// provides the element's value, and must have the tensor's element type.
///
/// `sparse_tensor.foreach` can also operate on loop-carried variables and returns
/// the final values after loop termination. The initial values of the variables are
/// passed as additional SSA operands to the "sparse_tensor.foreach" following the n + 1
/// SSA values mentioned above (n coordinates and 1 value).
///
/// The region must terminate with a "sparse_tensor.yield" that passes the current
/// values of all loop-carried variables to the next iteration, or to the
/// result, if at the last iteration. The number and static types of loop-carried
/// variables may not change with iterations.
///
/// For example:
/// ```mlir
/// %c0 = arith.constant 0 : i32
/// %ret = sparse_tensor.foreach in %0 init(%c0): tensor<?x?xi32, #DCSR>, i32 -> i32 do {
///  ^bb0(%arg1: index, %arg2: index, %arg3: i32, %iter: i32):
///    %sum = arith.add %iter, %arg3
///    sparse_tensor.yield %sum
/// }
/// ```
///
/// It is important to note that the generated loop iterates over
/// elements in their storage order.  However, regardless of the
/// storage scheme used by the tensor, the block is always given
/// the dimension-coordinates.
///
/// For example:
/// ```mlir
/// #COL_MAJOR = #sparse_tensor.encoding<{
///   map = (d0, d1) -> (d1 : compressed, d0 : compressed)
/// }>
///
/// // foreach on a column-major sparse tensor
/// sparse_tensor.foreach in %0 : tensor<2x3xf64, #COL_MAJOR> do {
///  ^bb0(%row: index, %col: index, %arg3: f64):
///     // [%row, %col] -> [0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1]
/// }
///
/// #ROW_MAJOR = #sparse_tensor.encoding<{
///   map = (d0, d1) -> (d0 : compressed, d1 : compressed)
/// }>
///
/// // foreach on a row-major sparse tensor
/// sparse_tensor.foreach in %0 : tensor<2x3xf64, #ROW_MAJOR> do {
///  ^bb0(%row: index, %col: index, %arg3: f64):
///     // [%row, %col] -> [0, 0], [0, 1], [1, 0], [1, 1], [2, 0], [2, 1]
/// }
///
/// // foreach on a row-major dense tensor but visit column first
/// sparse_tensor.foreach in %0 {order=affine_map<(i,j)->(j,i)>}: tensor<2x3xf64> do {
///  ^bb0(%row: index, %col: index, %arg3: f64):
///     // [%row, %col] -> [0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1]
/// }
///
/// ```
#[mlir::op(
    "sparse_tensor.foreach",
    format = "`in` $tensor (`init``(`$initArgs^`)`)? attr-dict `:` type($tensor) (`,` type($initArgs)^)? (`->` type($results)^)? `do` $region",
    results(results),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "initArgs" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct ForeachOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(init_args_ty, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    pub order: Option<Attribute<'a>>,
    pub region: RegionId,
    pub tensor_ty: Type<'a>,
    pub init_args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept foreach_accept_0 {
            input: r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>) -> () {
  sparse_tensor.foreach in %arg0 : tensor<2x4xf64, #DCSR> do {
    ^bb0(%1: index, %2: index, %v: f64) :
  }
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #sparse>) {
    sparse_tensor.foreach in %arg0 : tensor<2x4xf64, #sparse> do {
    ^bb0(%arg1: index, %arg2: index, %arg3: f64):
    }
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>) -> (), sym_name = "sparse_tensor_foreach"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>):
    "sparse_tensor.foreach"(%arg0) ({
    ^bb0(%arg1: index, %arg2: index, %arg3: f64):
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<2x4xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept foreach_accept_1 {
            input: r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>, %arg1: f32) -> () {
  %ret = sparse_tensor.foreach in %arg0 init(%arg1): tensor<2x4xf64, #DCSR>, f32 -> f32
  do {
    ^bb0(%1: index, %2: index, %v: f64, %r: f32) :
      sparse_tensor.yield %r : f32
  }
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #sparse>, %arg1: f32) {
    %0 = sparse_tensor.foreach in %arg0 init(%arg1) : tensor<2x4xf64, #sparse>, f32 -> f32 do {
    ^bb0(%arg2: index, %arg3: index, %arg4: f64, %arg5: f32):
      sparse_tensor.yield %arg5 : f32
    }
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>, f32) -> (), sym_name = "sparse_tensor_foreach"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>, %arg1: f32):
    %0 = "sparse_tensor.foreach"(%arg0, %arg1) ({
    ^bb0(%arg2: index, %arg3: index, %arg4: f64, %arg5: f32):
      "sparse_tensor.yield"(%arg5) : (f32) -> ()
    }) : (tensor<2x4xf64, #sparse>, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept foreach_accept_2 {
            input: r#"func.func @foreach_scalar_no_reduc(%arg0: tensor<i32>) {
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
        accept foreach_variant_hand_cover_0 {
            input: r#"#CSR = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
func.func @f(%t: tensor<4x4xf32, #CSR>) {
  sparse_tensor.foreach in %t {order = affine_map<(d0, d1) -> (d1, d0)>} : tensor<4x4xf32, #CSR> do {
  ^bb0(%i: index, %j: index, %v: f32):
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d1, d0)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @f(%arg0: tensor<4x4xf32, #sparse>) {
    sparse_tensor.foreach in %arg0 {order = #map} : tensor<4x4xf32, #sparse> do {
    ^bb0(%arg1: index, %arg2: index, %arg3: f32):
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d1, d0)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x4xf32, #sparse>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: tensor<4x4xf32, #sparse>):
    "sparse_tensor.foreach"(%arg0) <{order = #map}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: f32):
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<4x4xf32, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
