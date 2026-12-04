#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.select`: Select operation utilized within linalg.generic
///
/// Defines an evaluation within a `linalg.generic` operation that takes a single
/// operand and decides whether or not to keep that operand in the output.
///
/// A single region must contain exactly one block taking one argument. The block
/// must end with a sparse_tensor.yield and the output type must be boolean.
///
/// Value threshold is an obvious usage of the select operation. However, by using
/// `linalg.index`, other useful selection can be achieved, such as selecting the
/// upper triangle of a matrix.
///
/// Example of selecting A >= 4.0:
///
/// ```mlir
/// %C = tensor.empty(...)
/// %0 = linalg.generic #trait
///    ins(%A: tensor<?xf64, #SparseVector>)
///   outs(%C: tensor<?xf64, #SparseVector>) {
///   ^bb0(%a: f64, %c: f64) :
///     %result = sparse_tensor.select %a : f64 {
///         ^bb0(%arg0: f64):
///           %cf4 = arith.constant 4.0 : f64
///           %keep = arith.cmpf "uge", %arg0, %cf4 : f64
///           sparse_tensor.yield %keep : i1
///       }
///     linalg.yield %result : f64
/// } -> tensor<?xf64, #SparseVector>
/// ```
///
/// Example of selecting lower triangle of a matrix:
///
/// ```mlir
/// %C = tensor.empty(...)
/// %1 = linalg.generic #trait
///    ins(%A: tensor<?x?xf64, #CSR>)
///   outs(%C: tensor<?x?xf64, #CSR>) {
///   ^bb0(%a: f64, %c: f64) :
///     %row = linalg.index 0 : index
///     %col = linalg.index 1 : index
///     %result = sparse_tensor.select %a : f64 {
///         ^bb0(%arg0: f64):
///           %keep = arith.cmpf "olt", %col, %row : f64
///           sparse_tensor.yield %keep : i1
///       }
///     linalg.yield %result : f64
/// } -> tensor<?x?xf64, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.select",
    format = "$x attr-dict `:` type($x) $region",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "x" = Tp::Not(&Tp::Token),
        "output" = Tp::Not(&Tp::Token)
    )
)]
pub struct SelectOp<'a> {
    #[slot(output)]
    pub x: ValueId,
    pub region: RegionId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept select_accept_0 {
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
