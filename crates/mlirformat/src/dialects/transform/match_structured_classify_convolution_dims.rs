#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.classify_convolution_dims`: Checks if an operation has convolution-like dimensions and returns them
///
/// Checks if the structured payload op has convolution-like dimensions as
/// follows:
///
///   C(batch, depth, oi, oc) += A(batch, depth, oi, ic) * B(fl, depth, ic, oc)
///
/// That is:
///
///   - 'batch' are parallel dimensions used in the input and result;
///   - 'output_image' ('oi') are parallel dimensions used in the input and result;
///   - 'output_channel' ('oc') are parallel dimensions used in the filter and result;
///   - 'filter_loop' ('fl') are reduction dimensions representing the dimensions of the sliding window;
///   - 'input_channel' ('ic') are reduction dimensions present only in the input and filter.
///   - 'depth' ('ic') are parallel dimensions present in the input, filter, and output.
///
/// Additionally this will match stride and dilation information for the convolution:
///   - 'strides' are the static strides per convolution window dimension;
///   - 'dilations' are the static dilations per convolution window dimension.
///
/// Note that this doesn't check the operation in the body.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operation has the convolution-like dimensions, produces a
/// silenceable failure otherwise.
#[mlir::op(
    "transform.match.structured.classify_convolution_dims",
    format = "$operand_handle attr-dict `:` functional-type($operand_handle, $batch $output_image $output_channel $filter_loop $input_channel $depth $strides $dilations)",
    results(
        batch,
        output_image,
        output_channel,
        filter_loop,
        input_channel,
        depth,
        strides,
        dilations
    )
)]
pub struct MatchStructuredClassifyConvolutionDimsOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub batch: Type<'a>,
    pub output_image: Type<'a>,
    pub output_channel: Type<'a>,
    pub filter_loop: Type<'a>,
    pub input_channel: Type<'a>,
    pub depth: Type<'a>,
    pub strides: Type<'a>,
    pub dilations: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_classify_convolution_dims_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_convolution(%arg0: !transform.any_op {transform.readonly})
    -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %1:8 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%struct: !transform.any_op):
      %0:8 = transform.match.structured.classify_convolution_dims %struct
        : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    }
    transform.yield %arg0, %1#0, %1#1, %1#2, %1#3, %1#4, %1#5, %1#6, %1#7 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }
  transform.named_sequence @print_convolution(
      %dilations: !transform.param<i64> {transform.readonly}) {
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_convolution(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %0:8 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%arg1: !transform.any_op):
      %batch, %output_image, %output_channel, %filter_loop, %input_channel, %depth, %strides, %dilations = transform.match.structured.classify_convolution_dims %arg1 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    }
    transform.yield %arg0, %0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }
  transform.named_sequence @print_convolution(%arg0: !transform.param<i64> {transform.readonly}) {
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>), sym_name = "match_convolution"}> ({
  ^bb0(%arg1: !transform.any_op):
    %0:8 = "transform.match.structured"(%arg1) ({
    ^bb0(%arg2: !transform.any_op):
      %1:8 = "transform.match.structured.classify_convolution_dims"(%arg2) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    "transform.yield"(%arg1, %0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.param<i64>) -> (), sym_name = "print_convolution"}> ({
  ^bb0(%arg0: !transform.param<i64>):
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
