#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Pads the operations pointed to by the target handle using the options
/// provides as operation attributes. The operation returns a handle to the
/// padded operation and to the padding operation ("tensor.pad").
///
/// To preserve tensor SSA use-def chains, the unpadded result is copied back to
/// the original destination tensor of the targeted op. The op that copies back
/// the result can be customized with `copy_back_op`:
///
/// * "bufferization.materialize_in_destination" (default)
/// * "linalg.copy"
/// * "none" (no copy back)
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return.
/// This operation may produce a definite failure if the padding fails for any
/// reason.
///
/// If all the operations referred to by the `target` handle pad
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.
/// The return handle points to only the subset of successfully produced
/// padded operations, which can be empty.
#[mlir::op("transform.structured.pad", format = "$target (`pad_to_multiple_of` custom<DynamicIndexList>($pad_to_multiple_of, $static_pad_to_multiple_of)^)? (`use_prescribed_tensor_shapes` $use_prescribed_tensor_shapes^)? attr-dict `:` functional-type($target $pad_to_multiple_of, $padded $pad $copy)", results(padded, pad, copy))]
pub struct PadOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(pad_to_multiple_of_ty)]
    pub pad_to_multiple_of: Vec<ValueId>,
    #[attr(default = "[]")]
    pub padding_values: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub padding_dimensions: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_pad_to_multiple_of: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub nofold_flags: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub transpose_paddings: Option<Attribute<'a>>,
    #[attr(default = "\"bufferization.materialize_in_destination\"")]
    pub copy_back_op: Option<Attribute<'a>>,
    pub use_prescribed_tensor_shapes: bool,
    pub target_ty: Type<'a>,
    pub pad_to_multiple_of_ty: Vec<Type<'a>>,
    pub padded: Type<'a>,
    pub pad: Type<'a>,
    pub copy: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_pad_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %padded, %pad, %copy_back = transform.structured.pad %0 {
      padding_values=[0.0 : f32, 0.0 : f32, 0.0 : f32],
      padding_dimensions=[0, 1, 2],
      nofold_flags=[1, 1, 0]
    } : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %padded, %pad, %copy = transform.structured.pad %0 {nofold_flags = [1, 1, 0], padding_dimensions = [0, 1, 2], padding_values = [0.000000e+00 : f32, 0.000000e+00 : f32, 0.000000e+00 : f32]} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.pad"(%0) <{copy_back_op = "bufferization.materialize_in_destination", nofold_flags = [1, 1, 0], padding_dimensions = [0, 1, 2], padding_values = [0.000000e+00 : f32, 0.000000e+00 : f32, 0.000000e+00 : f32], transpose_paddings = []}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
