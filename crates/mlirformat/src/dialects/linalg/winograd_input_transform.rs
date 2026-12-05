#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.winograd_input_transform`: Winograd input transform operator
///
/// Winograd Conv2D algorithm will convert linalg Conv2D operator into batched
/// matrix multiply. Before the matrix multiply, it will convert filter and
/// input into a format suitable for batched matrix multiply. After the matrix
/// multiply, it will convert output to the final result tensor.
///
/// The algorithm F(m x m, r x r) is
///
/// Y = A^T x [(G x g x G^T) @ (B^T x d x B)] x A
///
/// The size of output Y is m x m. The size of filter g is r x r. The size of
/// input d is (m + r - 1) x (m + r - 1). A^T, A, G^T, G, B^T, and B are
/// transformation matrices.
///
/// This operator is defined to represent the high level concept of input
/// transformation (B^T x d x B) in the Winograd Conv2D algorithm.
#[mlir::op(
    "linalg.winograd_input_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    results(result),
    ods("fmr" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2
        ])
    }),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                4
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "output" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                6
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                6
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {input, output} have same element type" = Same(
        What::Elem,
        &[
            "input",
            "output"
        ]
    ))
)]
pub struct WinogradInputTransformOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub input_ty: Type<'a>,
    pub output_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::DestinationStyleOpInterface<'a> for WinogradInputTransformOp<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept winograd_input_transform_accept_0 {
            input: r#"func.func @winograd_input_dyn(%arg0: tensor<?x?x?x?xf32>, %arg1: tensor<6x6x?x?x?x?xf32>) -> tensor<6x6x?x?x?x?xf32> {
  %0 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<?x?x?x?xf32>) outs(%arg1 : tensor<6x6x?x?x?x?xf32>) -> tensor<6x6x?x?x?x?xf32>
  return %0 : tensor<6x6x?x?x?x?xf32>
}
"#,
            custom: r#"module {
  func.func @winograd_input_dyn(%arg0: tensor<?x?x?x?xf32>, %arg1: tensor<6x6x?x?x?x?xf32>) -> tensor<6x6x?x?x?x?xf32> {
    %0 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<?x?x?x?xf32>) outs(%arg1 : tensor<6x6x?x?x?x?xf32>) -> tensor<6x6x?x?x?x?xf32>
    return %0 : tensor<6x6x?x?x?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xf32>, tensor<6x6x?x?x?x?xf32>) -> tensor<6x6x?x?x?x?xf32>, sym_name = "winograd_input_dyn"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xf32>, %arg1: tensor<6x6x?x?x?x?xf32>):
    %0 = "linalg.winograd_input_transform"(%arg0, %arg1) <{fmr = 1 : i32}> : (tensor<?x?x?x?xf32>, tensor<6x6x?x?x?x?xf32>) -> tensor<6x6x?x?x?x?xf32>
    "func.return"(%0) : (tensor<6x6x?x?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept winograd_input_transform_accept_1 {
            input: r#"func.func @tile_winograd_input(%arg0: tensor<2x10x10x5xf32>, %arg1: tensor<6x6x2x2x2x5xf32>) -> tensor<6x6x2x2x2x5xf32> {
  %0 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<2x10x10x5xf32>) outs(%arg1 : tensor<6x6x2x2x2x5xf32>) -> tensor<6x6x2x2x2x5xf32>
  return %0 : tensor<6x6x2x2x2x5xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1, %loop3:2 = transform.structured.tile_using_for %0 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @tile_winograd_input(%arg0: tensor<2x10x10x5xf32>, %arg1: tensor<6x6x2x2x2x5xf32>) -> tensor<6x6x2x2x2x5xf32> {
    %0 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<2x10x10x5xf32>) outs(%arg1 : tensor<6x6x2x2x2x5xf32>) -> tensor<6x6x2x2x2x5xf32>
    return %0 : tensor<6x6x2x2x2x5xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_linalg_op, %loops:2 = transform.structured.tile_using_for %0 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x10x10x5xf32>, tensor<6x6x2x2x2x5xf32>) -> tensor<6x6x2x2x2x5xf32>, sym_name = "tile_winograd_input"}> ({
  ^bb0(%arg1: tensor<2x10x10x5xf32>, %arg2: tensor<6x6x2x2x2x5xf32>):
    %2 = "linalg.winograd_input_transform"(%arg1, %arg2) <{fmr = 1 : i32}> : (tensor<2x10x10x5xf32>, tensor<6x6x2x2x2x5xf32>) -> tensor<6x6x2x2x2x5xf32>
    "func.return"(%2) : (tensor<6x6x2x2x2x5xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_input_transform"]}> : (!transform.any_op) -> !transform.any_op
      %1:3 = "transform.structured.tile_using_for"(%0) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 1, 0, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept winograd_input_transform_accept_2 {
            input: r#"func.func @tile_winograd_input(%arg0: tensor<2x1x10x5xf32>, %arg1: tensor<1x6x1x2x2x5xf32>) -> tensor<1x6x1x2x2x5xf32> {
  %0 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<2x1x10x5xf32>) outs(%arg1 : tensor<1x6x1x2x2x5xf32>) -> tensor<1x6x1x2x2x5xf32>
  return %0 : tensor<1x6x1x2x2x5xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1, %loop3:4 = transform.structured.tile_using_for %0 tile_sizes [0, 0, 1, 1, 1, 1] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @tile_winograd_input(%arg0: tensor<2x1x10x5xf32>, %arg1: tensor<1x6x1x2x2x5xf32>) -> tensor<1x6x1x2x2x5xf32> {
    %0 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<2x1x10x5xf32>) outs(%arg1 : tensor<1x6x1x2x2x5xf32>) -> tensor<1x6x1x2x2x5xf32>
    return %0 : tensor<1x6x1x2x2x5xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_linalg_op, %loops:4 = transform.structured.tile_using_for %0 tile_sizes [0, 0, 1, 1, 1, 1] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x1x10x5xf32>, tensor<1x6x1x2x2x5xf32>) -> tensor<1x6x1x2x2x5xf32>, sym_name = "tile_winograd_input"}> ({
  ^bb0(%arg1: tensor<2x1x10x5xf32>, %arg2: tensor<1x6x1x2x2x5xf32>):
    %2 = "linalg.winograd_input_transform"(%arg1, %arg2) <{fmr = 1 : i32}> : (tensor<2x1x10x5xf32>, tensor<1x6x1x2x2x5xf32>) -> tensor<1x6x1x2x2x5xf32>
    "func.return"(%2) : (tensor<1x6x1x2x2x5xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_input_transform"]}> : (!transform.any_op) -> !transform.any_op
      %1:5 = "transform.structured.tile_using_for"(%0) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 1, 1, 1>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
