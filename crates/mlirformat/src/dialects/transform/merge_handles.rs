#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.merge_handles`: Merges handles into one pointing to the union of payload ops
///
/// Creates a new Transform IR handle value that points to the same Payload IR
/// operations/values/parameters as the operand handles. The Payload IR elements
/// are listed in the same order as they are in the operand handles, grouped by
/// operand handle, e.g., all Payload IR associated with the first handle comes
/// first, then all Payload IR associated with the second handle and so on. If
/// `deduplicate` is set, do not add the given Payload IR operation, value, or
/// parameter more than once to the final list regardless of it coming from the
/// same or different handles. Consumes the operands and produces a new handle.
#[mlir::op(
    "transform.merge_handles",
    format = "(`deduplicate` $deduplicate^)? $handles attr-dict `:` type($result)",
    results(result),
    traits(SameOperandsAndResultType),
    effects(custom),
    ods("deduplicate" = C::Unit)
)]
pub struct MergeHandlesOp<'a> {
    #[slot(result)]
    pub handles: Vec<ValueId>,
    pub deduplicate: bool,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept merge_handles_accept_0 {
            input: r#"func.func @fuse_no_tiling_packed_tile_sizes(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {

  %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  return %1 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.add"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %c0 = transform.param.constant 0 : i64 -> !transform.any_param
    %tiles = transform.merge_handles %c0, %c0 : !transform.any_param
    %1, %loops = transform.structured.fuse %0 tile_sizes *(%tiles)
      : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @fuse_no_tiling_packed_tile_sizes(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %1 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.param.constant 0 : i64 -> !transform.any_param
      %2 = transform.merge_handles %1, %1 : !transform.any_param
      %transformed, %loops = transform.structured.fuse %0 tile_sizes *(%2) : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "fuse_no_tiling_packed_tile_sizes"}> ({
  ^bb0(%arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %4 = "linalg.exp"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %7 = "math.exp"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %5 = "linalg.add"(%4, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %6 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%5) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.param.constant"() <{value = 0 : i64}> : () -> !transform.any_param
      %2 = "transform.merge_handles"(%1, %1) : (!transform.any_param, !transform.any_param) -> !transform.any_param
      %3:2 = "transform.structured.fuse"(%0, %2) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_tile_sizes = array<i64>}> : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept merge_handles_accept_1 {
            input: r#"func.func @fuse_unary_packed_tile_sizes(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {

  %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  return %1 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.add"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %c32 = transform.param.constant 32 : i64 -> !transform.any_param
    %c64 = transform.param.constant 64 : i64 -> !transform.any_param
    %tiles = transform.merge_handles %c32, %c64 : !transform.any_param
    %1, %loops = transform.structured.fuse %0 tile_sizes *(%tiles)
      : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
    %loop:2 = transform.split_handle %loops : (!transform.any_op)
      -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @fuse_unary_packed_tile_sizes(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %1 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.param.constant 32 : i64 -> !transform.any_param
      %2 = transform.param.constant 64 : i64 -> !transform.any_param
      %3 = transform.merge_handles %1, %2 : !transform.any_param
      %transformed, %loops = transform.structured.fuse %0 tile_sizes *(%3) : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      %4:2 = transform.split_handle %loops : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "fuse_unary_packed_tile_sizes"}> ({
  ^bb0(%arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %6 = "linalg.exp"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %9 = "math.exp"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %7 = "linalg.add"(%6, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %8 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%7) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.param.constant"() <{value = 32 : i64}> : () -> !transform.any_param
      %2 = "transform.param.constant"() <{value = 64 : i64}> : () -> !transform.any_param
      %3 = "transform.merge_handles"(%1, %2) : (!transform.any_param, !transform.any_param) -> !transform.any_param
      %4:2 = "transform.structured.fuse"(%0, %3) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_tile_sizes = array<i64>}> : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      %5:2 = "transform.split_handle"(%4#1) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept merge_handles_accept_2 {
            input: r#"func.func @fuse_unary_packed_tile_sizes_forall(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {

  %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  return %1 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.add"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %c32 = transform.param.constant 32 : i64 -> !transform.any_param
    %c64 = transform.param.constant 64 : i64 -> !transform.any_param
    %tiles = transform.merge_handles %c32, %c64 : !transform.any_param
    %1, %loops = transform.structured.fuse %0 tile_sizes *(%tiles) {use_forall}
      : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
    %loop:1 = transform.split_handle %loops : (!transform.any_op)
      -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @fuse_unary_packed_tile_sizes_forall(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %1 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.param.constant 32 : i64 -> !transform.any_param
      %2 = transform.param.constant 64 : i64 -> !transform.any_param
      %3 = transform.merge_handles %1, %2 : !transform.any_param
      %transformed, %loops = transform.structured.fuse %0 tile_sizes *(%3) {use_forall} : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      %4 = transform.split_handle %loops : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "fuse_unary_packed_tile_sizes_forall"}> ({
  ^bb0(%arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %6 = "linalg.exp"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %9 = "math.exp"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %7 = "linalg.add"(%6, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %8 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%7) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.param.constant"() <{value = 32 : i64}> : () -> !transform.any_param
      %2 = "transform.param.constant"() <{value = 64 : i64}> : () -> !transform.any_param
      %3 = "transform.merge_handles"(%1, %2) : (!transform.any_param, !transform.any_param) -> !transform.any_param
      %4:2 = "transform.structured.fuse"(%0, %3) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_tile_sizes = array<i64>, use_forall}> : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      %5 = "transform.split_handle"(%4#1) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept merge_handles_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {

  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %1 = transform.param.constant 1 -> !transform.param<i64>
    %2 = transform.param.constant 1 -> !transform.param<i64>
    %3 = transform.param.constant 2 -> !transform.param<i64>
    %4 = transform.merge_handles %1, %2 { deduplicate } : !transform.param<i64>
    %p = transform.num_associations %4 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %p : !transform.param<i64>

    %5 = transform.merge_handles %1, %1 { deduplicate } : !transform.param<i64>
    %p2 = transform.num_associations %5 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %p2 : !transform.param<i64>

    %6 = transform.merge_handles %1, %3 { deduplicate } : !transform.param<i64>
    %p3 = transform.num_associations %6 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %p3 : !transform.param<i64>

    %7 = transform.merge_handles %1, %1, %2, %3 : !transform.param<i64>
    %p4 = transform.num_associations %7 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %p4 : !transform.param<i64>
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.param.constant 1 : i64 -> !transform.param<i64>
    %1 = transform.param.constant 1 : i64 -> !transform.param<i64>
    %2 = transform.param.constant 2 : i64 -> !transform.param<i64>
    %3 = transform.merge_handles deduplicate %0, %1 : !transform.param<i64>
    %4 = transform.num_associations %3 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %4 : !transform.param<i64>
    %5 = transform.merge_handles deduplicate %0, %0 : !transform.param<i64>
    %6 = transform.num_associations %5 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %6 : !transform.param<i64>
    %7 = transform.merge_handles deduplicate %0, %2 : !transform.param<i64>
    %8 = transform.num_associations %7 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %8 : !transform.param<i64>
    %9 = transform.merge_handles %0, %0, %1, %2 : !transform.param<i64>
    %10 = transform.num_associations %9 : (!transform.param<i64>) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %10 : !transform.param<i64>
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 1 : i64}> : () -> !transform.param<i64>
    %1 = "transform.param.constant"() <{value = 1 : i64}> : () -> !transform.param<i64>
    %2 = "transform.param.constant"() <{value = 2 : i64}> : () -> !transform.param<i64>
    %3 = "transform.merge_handles"(%0, %1) <{deduplicate}> : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    %4 = "transform.num_associations"(%3) : (!transform.param<i64>) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%4) : (!transform.param<i64>) -> ()
    %5 = "transform.merge_handles"(%0, %0) <{deduplicate}> : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    %6 = "transform.num_associations"(%5) : (!transform.param<i64>) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%6) : (!transform.param<i64>) -> ()
    %7 = "transform.merge_handles"(%0, %2) <{deduplicate}> : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    %8 = "transform.num_associations"(%7) : (!transform.param<i64>) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%8) : (!transform.param<i64>) -> ()
    %9 = "transform.merge_handles"(%0, %0, %1, %2) : (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    %10 = "transform.num_associations"(%9) : (!transform.param<i64>) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%10) : (!transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        reject_verify merge_handles_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "fuse_no_tiling_packed_tile_sizes"}> ({
  ^bb0(%arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %4 = "linalg.exp"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %7 = "math.exp"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %5 = "linalg.add"(%4, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %6 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%5) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.param.constant"() <{value = 0 : i64}> : () -> !transform.any_param
      %2 = "transform.merge_handles"() : () -> !transform.any_param
      %3:2 = "transform.structured.fuse"(%0, %2) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_tile_sizes = array<i64>}> : (!transform.any_op, !transform.any_param) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
            error: r#"'transform.merge_handles' op expected 1 or more operands, but found 0"#,
        }
    }
}
