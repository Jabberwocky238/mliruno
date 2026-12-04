#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.binary`: Binary set operation utilized within linalg.generic
///
/// Defines a computation within a `linalg.generic` operation that takes two
/// operands and executes one of the regions depending on whether both operands
/// or either operand is nonzero (i.e. stored explicitly in the sparse storage
/// format).
///
/// Three regions are defined for the operation and must appear in this order:
/// - overlap (elements present in both sparse tensors)
/// - left (elements only present in the left sparse tensor)
/// - right (element only present in the right sparse tensor)
///
/// Each region contains a single block describing the computation and result.
/// Every non-empty block must end with a sparse_tensor.yield and the return
/// type must match the type of `output`. The primary region's block has two
/// arguments, while the left and right region's block has only one argument.
///
/// A region may also be declared empty (i.e. `left={}`), indicating that the
/// region does not contribute to the output. For example, setting both
/// `left={}` and `right={}` is equivalent to the intersection of the two
/// inputs as only the overlap region will contribute values to the output.
///
/// As a convenience, there is also a special token `identity` which can be
/// used in place of the left or right region. This token indicates that
/// the return value is the input value (i.e. func(%x) => return %x).
/// As a practical example, setting `left=identity` and `right=identity`
/// would be equivalent to a union operation where non-overlapping values
/// in the inputs are copied to the output unchanged.
///
/// Due to the possibility of empty regions, i.e. lack of a value for certain
/// cases, the result of this operation may only feed directly into the output
/// of the `linalg.generic` operation or into into a custom reduction
/// `sparse_tensor.reduce` operation that follows in the same region.
///
/// Example of isEqual applied to intersecting elements only:
///
/// ```mlir
/// %C = tensor.empty(...)
/// %0 = linalg.generic #trait
///   ins(%A: tensor<?xf64, #SparseVector>,
///       %B: tensor<?xf64, #SparseVector>)
///   outs(%C: tensor<?xi8, #SparseVector>) {
///   ^bb0(%a: f64, %b: f64, %c: i8) :
///     %result = sparse_tensor.binary %a, %b : f64, f64 to i8
///       overlap={
///         ^bb0(%arg0: f64, %arg1: f64):
///           %cmp = arith.cmpf "oeq", %arg0, %arg1 : f64
///           %ret_i8 = arith.extui %cmp : i1 to i8
///           sparse_tensor.yield %ret_i8 : i8
///       }
///       left={}
///       right={}
///     linalg.yield %result : i8
/// } -> tensor<?xi8, #SparseVector>
/// ```
///
/// Example of A+B in upper triangle, A-B in lower triangle:
///
/// ```mlir
/// %C = tensor.empty(...)
/// %1 = linalg.generic #trait
///   ins(%A: tensor<?x?xf64, #CSR>, %B: tensor<?x?xf64, #CSR>
///   outs(%C: tensor<?x?xf64, #CSR> {
///   ^bb0(%a: f64, %b: f64, %c: f64) :
///     %row = linalg.index 0 : index
///     %col = linalg.index 1 : index
///     %result = sparse_tensor.binary %a, %b : f64, f64 to f64
///       overlap={
///         ^bb0(%x: f64, %y: f64):
///           %cmp = arith.cmpi "uge", %col, %row : index
///           %upperTriangleResult = arith.addf %x, %y : f64
///           %lowerTriangleResult = arith.subf %x, %y : f64
///           %ret = arith.select %cmp, %upperTriangleResult, %lowerTriangleResult : f64
///           sparse_tensor.yield %ret : f64
///       }
///       left=identity
///       right={
///         ^bb0(%y: f64):
///           %cmp = arith.cmpi "uge", %col, %row : index
///           %lowerTriangleResult = arith.negf %y : f64
///           %ret = arith.select %cmp, %y, %lowerTriangleResult : f64
///           sparse_tensor.yield %ret : f64
///       }
///     linalg.yield %result : f64
/// } -> tensor<?x?xf64, #CSR>
/// ```
///
/// Example of set difference. Returns a copy of A where its sparse structure
/// is *not* overlapped by B. The element type of B can be different than A
/// because we never use its values, only its sparse structure:
///
/// ```mlir
/// %C = tensor.empty(...)
/// %2 = linalg.generic #trait
///   ins(%A: tensor<?x?xf64, #CSR>, %B: tensor<?x?xi32, #CSR>
///   outs(%C: tensor<?x?xf64, #CSR> {
///   ^bb0(%a: f64, %b: i32, %c: f64) :
///     %result = sparse_tensor.binary %a, %b : f64, i32 to f64
///       overlap={}
///       left=identity
///       right={}
///     linalg.yield %result : f64
/// } -> tensor<?x?xf64, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.binary",
    format = "$x `,` $y `:` attr-dict type($x) `,` type($y) `to` type($output) `\\n` `overlap` `=` $overlapRegion `\\n` `left` `=` (`identity` $left_identity^):($leftRegion)? `\\n` `right` `=` (`identity` $right_identity^):($rightRegion)?",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "left_identity" = C::Unit,
        "right_identity" = C::Unit
    ),
    types(
        "x" = Tp::Not(&Tp::Token),
        "y" = Tp::Not(&Tp::Token),
        "output" = Tp::Not(&Tp::Token)
    )
)]
pub struct BinaryOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub left_identity: bool,
    pub right_identity: bool,
    #[region(name = "overlapRegion")]
    pub overlap_region: RegionId,
    #[region(name = "leftRegion")]
    pub left_region: RegionId,
    #[region(name = "rightRegion")]
    pub right_region: RegionId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept binary_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_binary(%arg0: f64, %arg1: i64) -> f64 {
  %cf0 = arith.constant 0.0 : f64
  %r = sparse_tensor.binary %arg0, %arg1 : f64, i64 to f64
    overlap={
      ^bb0(%x: f64, %y: i64):
        sparse_tensor.yield %x : f64
    }
    left=identity
    right={
      ^bb0(%y: i64):
        sparse_tensor.yield %cf0 : f64
    }
  return %r : f64
}
"#,
            custom: r#"module {
  func.func @sparse_binary(%arg0: f64, %arg1: i64) -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = sparse_tensor.binary %arg0, %arg1 : f64, i64 to f64
     overlap = {
    ^bb0(%arg2: f64, %arg3: i64):
      sparse_tensor.yield %arg2 : f64
    }
     left = identity
     right = {
    ^bb0(%arg2: i64):
      sparse_tensor.yield %cst : f64
    }
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, i64) -> f64, sym_name = "sparse_binary"}> ({
  ^bb0(%arg0: f64, %arg1: i64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.binary"(%arg0, %arg1) <{left_identity}> ({
    ^bb0(%arg3: f64, %arg4: i64):
      "sparse_tensor.yield"(%arg3) : (f64) -> ()
    }, {
    }, {
    ^bb0(%arg2: i64):
      "sparse_tensor.yield"(%0) : (f64) -> ()
    }) : (f64, i64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept binary_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, i64) -> f64, sym_name = "sparse_binary"}> ({
  ^bb0(%arg0: f64, %arg1: i64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.binary"(%arg0, %arg1) ({
    ^bb0(%arg3: f64, %arg4: i64):
      "sparse_tensor.yield"(%arg3) : (f64) -> ()
    }, {
    }, {
    ^bb0(%arg2: i64):
      "sparse_tensor.yield"(%0) : (f64) -> ()
    }) : (f64, i64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @sparse_binary(%arg0: f64, %arg1: i64) -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = sparse_tensor.binary %arg0, %arg1 : f64, i64 to f64
     overlap = {
    ^bb0(%arg2: f64, %arg3: i64):
      sparse_tensor.yield %arg2 : f64
    }
     left = {
    }
     right = {
    ^bb0(%arg2: i64):
      sparse_tensor.yield %cst : f64
    }
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, i64) -> f64, sym_name = "sparse_binary"}> ({
  ^bb0(%arg0: f64, %arg1: i64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.binary"(%arg0, %arg1) ({
    ^bb0(%arg3: f64, %arg4: i64):
      "sparse_tensor.yield"(%arg3) : (f64) -> ()
    }, {
    }, {
    ^bb0(%arg2: i64):
      "sparse_tensor.yield"(%0) : (f64) -> ()
    }) : (f64, i64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept binary_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, i64) -> f64, sym_name = "sparse_binary"}> ({
  ^bb0(%arg0: f64, %arg1: i64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.binary"(%arg0, %arg1) <{left_identity, right_identity = unit}> ({
    ^bb0(%arg3: f64, %arg4: i64):
      "sparse_tensor.yield"(%arg3) : (f64) -> ()
    }, {
    }, {
    ^bb0(%arg2: i64):
      "sparse_tensor.yield"(%0) : (f64) -> ()
    }) : (f64, i64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @sparse_binary(%arg0: f64, %arg1: i64) -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = sparse_tensor.binary %arg0, %arg1 : f64, i64 to f64
     overlap = {
    ^bb0(%arg2: f64, %arg3: i64):
      sparse_tensor.yield %arg2 : f64
    }
     left = identity
     right = identity
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, i64) -> f64, sym_name = "sparse_binary"}> ({
  ^bb0(%arg0: f64, %arg1: i64):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "sparse_tensor.binary"(%arg0, %arg1) <{left_identity, right_identity}> ({
    ^bb0(%arg3: f64, %arg4: i64):
      "sparse_tensor.yield"(%arg3) : (f64) -> ()
    }, {
    }, {
    ^bb0(%arg2: i64):
      "sparse_tensor.yield"(%0) : (f64) -> ()
    }) : (f64, i64) -> f64
    "func.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
