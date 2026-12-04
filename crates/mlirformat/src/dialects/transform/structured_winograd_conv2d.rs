#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Winograd Conv2D algorithm will convert linalg Conv2D operation into batched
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
/// #### Return modes:
///
/// This operation produces a silenceable failure if `target` is unsupported.
/// Otherwise, the operation succeeds and returns a handle of the sequence that
/// replaces the original convolution.
#[mlir::op(
    "transform.structured.winograd_conv2d",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct WinogradConv2DOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_winograd_conv2d_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_2d_nhwc_fhwc"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.winograd_conv2d %0 { fmr = 1: i32 } : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_2d_nhwc_fhwc"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.winograd_conv2d %0 {fmr = 1 : i32} : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.conv_2d_nhwc_fhwc"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.winograd_conv2d"(%0) <{fmr = 1 : i32}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
