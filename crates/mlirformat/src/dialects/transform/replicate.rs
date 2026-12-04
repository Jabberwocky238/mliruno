#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.replicate`: Lists payload ops multiple times in the new handle
///
/// Produces a new handle associated with a list of payload IR ops that is
/// computed by repeating the list of payload IR ops associated with the
/// operand handle as many times as the "pattern" handle has associated
/// operations. For example, if pattern is associated with [op1, op2] and the
/// operand handle is associated with [op3, op4, op5], the resulting handle
/// will be associated with [op3, op4, op5, op3, op4, op5].
///
/// This transformation is useful to "align" the sizes of payload IR lists
/// before a transformation that expects, e.g., identically-sized lists. For
/// example, a transformation may be parameterized by same notional per-target
/// size computed at runtime and supplied as another handle, the replication
/// allows this size to be computed only once and used for every target instead
/// of replicating the computation itself.
///
/// Note that it is undesirable to pass a handle with duplicate operations to
/// an operation that consumes the handle. Handle consumption often indicates
/// that the associated payload IR ops are destroyed, so having the same op
/// listed more than once will lead to double-free. Single-operand
/// MergeHandlesOp may be used to deduplicate the associated list of payload IR
/// ops when necessary. Furthermore, a combination of ReplicateOp and
/// MergeHandlesOp can be used to construct arbitrary lists with repetitions.
#[mlir::op(
    "transform.replicate",
    format = "`num` `(` $pattern `)` $handles attr-dict `:` type($pattern) `,` type($handles)",
    results(replicated),
    effects(custom),
    matches("all of {handles, replicated} have same type" = Same(
        What::Type,
        &[
            "handles",
            "replicated"
        ]
    )),
    verifier
)]
pub struct ReplicateOp<'a> {
    #[slot(pattern_ty)]
    pub pattern: ValueId,
    #[slot(handles_ty)]
    pub handles: Vec<ValueId>,
    pub pattern_ty: Type<'a>,
    pub handles_ty: Vec<Type<'a>>,
    #[dtype(eq = handles_ty)]
    pub replicated: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for ReplicateOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let handles = __inputs.get(1..).unwrap_or(&[]);
            if __inputs.len() == v.ssa().operands(op).len() && handles != __outputs.as_slice() {
                return Err("failed to verify that all of {handles, replicated} have same type".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept replicate_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1:3 = transform.structured.multitile_sizes %0 { dimension = 0, target_size = 3} : (!transform.any_op) -> !transform.param<i64>
    %t:3 = transform.structured.multitile_sizes %0 { dimension = 1, target_size = 10} : (!transform.any_op) -> !transform.param<i64>
    %split = transform.structured.split %0 after %1#2 { dimension = 0 } : !transform.any_op, !transform.param<i64>
    %2:2 = transform.split_handle %split : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %3:2 = transform.structured.tile_using_for %2#0 tile_sizes [%1#0] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %4:2 = transform.structured.tile_using_for %2#1 tile_sizes [%1#1] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %5 = transform.merge_handles %3#0, %4#0 : !transform.any_op
    %tt:3 = transform.replicate num(%5) %t#0, %t#1, %t#2 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    transform.foreach %5, %tt#0, %tt#1, %tt#2 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64> {
    ^bb0(%inner_linalg: !transform.any_op, %low: !transform.param<i64>, %high: !transform.param<i64>, %split_point: !transform.param<i64>):
      %split2 = transform.structured.split %inner_linalg after %split_point { dimension = 1 } : !transform.any_op, !transform.param<i64>
      %inner_linalg_low, %inner_linalg_high = transform.split_handle %split2 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.structured.tile_using_for %inner_linalg_low tile_sizes [0, %low] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      transform.structured.tile_using_for %inner_linalg_high tile_sizes [0, %high] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %low_size, %high_size, %split_point = transform.structured.multitile_sizes %0 {dimension = 0 : i64, target_size = 3 : i64} : (!transform.any_op) -> !transform.param<i64>
    %low_size_0, %high_size_1, %split_point_2 = transform.structured.multitile_sizes %0 {dimension = 1 : i64, target_size = 10 : i64} : (!transform.any_op) -> !transform.param<i64>
    %1 = transform.structured.split %0 after %split_point  {dimension = 0 : i64} : !transform.any_op, !transform.param<i64>
    %2:2 = transform.split_handle %1 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %tiled_linalg_op, %loops = transform.structured.tile_using_for %2#0 tile_sizes [%low_size] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %tiled_linalg_op_3, %loops_4 = transform.structured.tile_using_for %2#1 tile_sizes [%high_size] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %3 = transform.merge_handles %tiled_linalg_op, %tiled_linalg_op_3 : !transform.any_op
    %4:3 = transform.replicate num(%3) %low_size_0, %high_size_1, %split_point_2 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    transform.foreach %3, %4#0, %4#1, %4#2 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64> {
    ^bb0(%arg1: !transform.any_op, %arg2: !transform.param<i64>, %arg3: !transform.param<i64>, %arg4: !transform.param<i64>):
      %5 = transform.structured.split %arg1 after %arg4  {dimension = 1 : i64} : !transform.any_op, !transform.param<i64>
      %6:2 = transform.split_handle %5 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %tiled_linalg_op_5, %loops_6 = transform.structured.tile_using_for %6#0 tile_sizes [0, %arg2] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      %tiled_linalg_op_7, %loops_8 = transform.structured.tile_using_for %6#1 tile_sizes [0, %arg3] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.multitile_sizes"(%0) <{dimension = 0 : i64, divisor = 1 : i64, target_size = 3 : i64}> : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    %2:3 = "transform.structured.multitile_sizes"(%0) <{dimension = 1 : i64, divisor = 1 : i64, target_size = 10 : i64}> : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    %3 = "transform.structured.split"(%0, %1#2) <{dimension = 0 : i64, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
    %4:2 = "transform.split_handle"(%3) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %5:2 = "transform.structured.tile_using_for"(%4#0, %1#0) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %6:2 = "transform.structured.tile_using_for"(%4#1, %1#1) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %7 = "transform.merge_handles"(%5#0, %6#0) : (!transform.any_op, !transform.any_op) -> !transform.any_op
    %8:3 = "transform.replicate"(%7, %2#0, %2#1, %2#2) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    "transform.foreach"(%7, %8#0, %8#1, %8#2) ({
    ^bb0(%arg1: !transform.any_op, %arg2: !transform.param<i64>, %arg3: !transform.param<i64>, %arg4: !transform.param<i64>):
      %9 = "transform.structured.split"(%arg1, %arg4) <{dimension = 1 : i64, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
      %10:2 = "transform.split_handle"(%9) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %11:2 = "transform.structured.tile_using_for"(%10#0, %arg2) <{scalable_sizes = array<i1: false, false>, static_sizes = array<i64: 0, -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      %12:2 = "transform.structured.tile_using_for"(%10#1, %arg3) <{scalable_sizes = array<i1: false, false>, static_sizes = array<i64: 0, -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        reject_verify replicate_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.multitile_sizes"(%0) <{dimension = 0 : i64, divisor = 1 : i64, target_size = 3 : i64}> : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    %2:3 = "transform.structured.multitile_sizes"(%0) <{dimension = 1 : i64, divisor = 1 : i64, target_size = 10 : i64}> : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    %3 = "transform.structured.split"(%0, %1#2) <{dimension = 0 : i64, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
    %4:2 = "transform.split_handle"(%3) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %5:2 = "transform.structured.tile_using_for"(%4#0, %1#0) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %6:2 = "transform.structured.tile_using_for"(%4#1, %1#1) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
    %7 = "transform.merge_handles"(%5#0, %6#0) : (!transform.any_op, !transform.any_op) -> !transform.any_op
    %8:3 = "transform.replicate"(%7) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    "transform.foreach"(%7, %8#0, %8#1, %8#2) ({
    ^bb0(%arg1: !transform.any_op, %arg2: !transform.param<i64>, %arg3: !transform.param<i64>, %arg4: !transform.param<i64>):
      %9 = "transform.structured.split"(%arg1, %arg4) <{dimension = 1 : i64, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
      %10:2 = "transform.split_handle"(%9) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %11:2 = "transform.structured.tile_using_for"(%10#0, %arg2) <{scalable_sizes = array<i1: false, false>, static_sizes = array<i64: 0, -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      %12:2 = "transform.structured.tile_using_for"(%10#1, %arg3) <{scalable_sizes = array<i1: false, false>, static_sizes = array<i64: 0, -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'transform.replicate' op failed to verify that all of {handles, replicated} have same type"#,
        }
        accept replicate_variant3_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.replicate num(%arg0) %arg0 : !transform.any_op, !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.replicate num(%arg0) %arg0 : !transform.any_op, !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.replicate"(%arg0, %arg0) : (!transform.any_op, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept replicate_variant5_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    "transform.replicate"(%arg0) : (!transform.any_op) -> ()
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.replicate num(%arg0)  : !transform.any_op, 
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.replicate"(%arg0) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
