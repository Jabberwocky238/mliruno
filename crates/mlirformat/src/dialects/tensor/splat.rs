#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.splat`: tensor splat or broadcast operation
///
/// Broadcast the operand to all elements of the result tensor.
///
/// An additional argument of type `index` must be provided for each dynamic
/// dimension present in the result type.
///
/// Example for a statically shaped tensor:
///
/// ```mlir
/// %s = arith.constant 1.0 : f32
/// %t = tensor.splat %s : tensor<8x16xf32>
/// ```
///
/// Example for a tensor containing dynamic dimensions:
///
/// ```mlir
/// // Broadcasts %s to a 3D dynamically shaped tensor, with %m and %n binding
/// // to dimensions 0 and 2 of the resulting tensor, respectively.
/// %m = arith.constant 10 : index
/// %n = arith.constant 30 : index
/// %t = tensor.splat %s[%m, %n] : tensor<?x20x?xf32>
/// ```
#[mlir::op(
    "tensor.splat",
    asm_name = "splat",
    format = "$input (`[` $dynamicSizes^ `]`)? attr-dict `:` type($aggregate)",
    results(aggregate),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "input" = Tp::Not(&Tp::Token),
        "dynamicSizes" = Tp::Index,
        "aggregate" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("operand type matches element type of result" = With(
        "aggregate",
        "input",
        Xf::Elem
    ))
)]
pub struct SplatOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(el = aggregate)]
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub aggregate: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept splat_accept_0 {
            input: r#"func.func @tensor.splat(%f: f32) -> tensor<10x2x4xf32> {
  %t = tensor.splat %f : tensor<10x2x4xf32>
  return %t : tensor<10x2x4xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.splat(%arg0: f32) -> tensor<10x2x4xf32> {
    %splat = tensor.splat %arg0 : tensor<10x2x4xf32>
    return %splat : tensor<10x2x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> tensor<10x2x4xf32>, sym_name = "tensor.splat"}> ({
  ^bb0(%arg0: f32):
    %0 = "tensor.splat"(%arg0) : (f32) -> tensor<10x2x4xf32>
    "func.return"(%0) : (tensor<10x2x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept splat_accept_1 {
            input: r#"func.func @splat_fold() -> tensor<4xf32> {
  %c = arith.constant 1.0 : f32
  %t = tensor.splat %c : tensor<4xf32>
  return %t : tensor<4xf32>

}
"#,
            custom: r#"module {
  func.func @splat_fold() -> tensor<4xf32> {
    %cst = arith.constant 1.000000e+00 : f32
    %splat = tensor.splat %cst : tensor<4xf32>
    return %splat : tensor<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<4xf32>, sym_name = "splat_fold"}> ({
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "tensor.splat"(%0) : (f32) -> tensor<4xf32>
    "func.return"(%1) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept splat_accept_2 {
            input: r#"func.func @tensor.splat_dynamic(%f: f32, %m: index, %n: index) -> tensor<?x3x?xf32> {
  %0 = tensor.splat %f[%m, %n] : tensor<?x3x?xf32>
  return %0 : tensor<?x3x?xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.splat_dynamic(%arg0: f32, %arg1: index, %arg2: index) -> tensor<?x3x?xf32> {
    %splat = tensor.splat %arg0[%arg1, %arg2] : tensor<?x3x?xf32>
    return %splat : tensor<?x3x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, index, index) -> tensor<?x3x?xf32>, sym_name = "tensor.splat_dynamic"}> ({
  ^bb0(%arg0: f32, %arg1: index, %arg2: index):
    %0 = "tensor.splat"(%arg0, %arg1, %arg2) : (f32, index, index) -> tensor<?x3x?xf32>
    "func.return"(%0) : (tensor<?x3x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
