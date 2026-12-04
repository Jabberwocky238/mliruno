#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Transform as Rules;
use super::_verify::YIELD_COUNT;

/// `transform.tune.alternatives`: Represents a choice among its regions, i.e. sub-schedules
///
/// This op represents a choice over which of its regions is to be used.
///
/// When `selected_region` is provided, the semantics are that this op is to be
/// substituted for by the selected region, meaning the region's results become
/// the results of this op. Without a provided `selected_region`, the semantics
/// are that this non-deterministic choice is yet to be resolved -- which in
/// terms of the op's interpreted semantics is a failure.
///
/// The `selected_region` argument is either an `IntegerAttr` or a param holding
/// an `IntegerAttr`, which should provide a valid zero-based index with respect
/// to the number of alternatives, i.e. regions.
#[mlir::op(
    "transform.tune.alternatives",
    format = "`<` $name `>` (`selected_region` `=` custom<AlternativesOpSelectedRegion>($selected_region_attr, $selected_region_param)^)? attr-dict-with-keyword (`:` type($selected_region_param)^)? (`->` type($results)^)? $alternatives",
    results(results),
    verifier
)]
pub struct TuneAlternativesOp<'a> {
    #[slot(selected_region_param_ty)]
    pub selected_region_param: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub selected_region_attr: Option<Attribute<'a>>,
    pub alternatives: Vec<RegionId>,
    pub selected_region_param_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for TuneAlternativesOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            for r in 0..v.ssa().regions(op).len() {
                if let Some((Some(t), _)) = Rules::body(v, op, r)
                    && t.name == "transform.yield"
                    && t.operands.len() != v.ssa().results(op).len()
                {
                    return Err(YIELD_COUNT.into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tune_alternatives_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op

    %tiled_matmul = transform.tune.alternatives<"4way"> selected_region = 3 -> !transform.any_param
    { // First alternative/region, with index = 0
      %out = transform.param.constant "eeny" -> !transform.any_param
      transform.yield %out : !transform.any_param
    }, { // Second alternative/region, with index = 1
      %out = transform.param.constant "meeny" -> !transform.any_param
      transform.yield %out : !transform.any_param
    }, { // Third alternative/region, with index = 2
      %out = transform.param.constant "miny" -> !transform.any_param
      transform.yield %out : !transform.any_param
    }, { // Fourth alternative/region, with index = 3
      %out = transform.param.constant "moe" -> !transform.any_param
      transform.yield %out : !transform.any_param
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.tune.alternatives<"4way"> selected_region = 3 -> !transform.any_param {
      %2 = transform.param.constant "eeny" -> !transform.any_param
      transform.yield %2 : !transform.any_param
    }, {
      %2 = transform.param.constant "meeny" -> !transform.any_param
      transform.yield %2 : !transform.any_param
    }, {
      %2 = transform.param.constant "miny" -> !transform.any_param
      transform.yield %2 : !transform.any_param
    }, {
      %2 = transform.param.constant "moe" -> !transform.any_param
      transform.yield %2 : !transform.any_param
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.tune.alternatives"() <{name = "4way", selected_region_attr = 3 : index}> ({
      %5 = "transform.param.constant"() <{value = "eeny"}> : () -> !transform.any_param
      "transform.yield"(%5) : (!transform.any_param) -> ()
    }, {
      %4 = "transform.param.constant"() <{value = "meeny"}> : () -> !transform.any_param
      "transform.yield"(%4) : (!transform.any_param) -> ()
    }, {
      %3 = "transform.param.constant"() <{value = "miny"}> : () -> !transform.any_param
      "transform.yield"(%3) : (!transform.any_param) -> ()
    }, {
      %2 = "transform.param.constant"() <{value = "moe"}> : () -> !transform.any_param
      "transform.yield"(%2) : (!transform.any_param) -> ()
    }) : () -> !transform.any_param
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept tune_alternatives_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @subschedule_with_embedded_choice(%matmul: !transform.any_op {transform.readonly},
                                                             %par_or_seq: !transform.param<i64> {transform.readonly},
                                                             %tile_size: !transform.param<i64> {transform.readonly}) -> !transform.any_op {
    %tiled_matmul = transform.tune.alternatives<"par_or_seq_tiling"> selected_region = %par_or_seq : !transform.param<i64> -> !transform.any_op {
      %contained_matmul, %loop = transform.structured.tile_using_for %matmul tile_sizes [%tile_size] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      transform.yield %contained_matmul : !transform.any_op
    }, {
      %contained_matmul, %loop = transform.structured.tile_using_forall %matmul tile_sizes [%tile_size] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      transform.yield %contained_matmul : !transform.any_op
    }
    transform.yield %tiled_matmul : !transform.any_op
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %outer_par = transform.param.constant 1 -> !transform.param<i64>
    %outer_tile_size = transform.param.constant 32 -> !transform.param<i64>
    %inner_seq = transform.tune.knob<"inner_par_or_seq"> = 0 from options = [0, 1] -> !transform.param<i64>
    %inner_tile_size = transform.param.constant 8 -> !transform.param<i64>
    %tiled_matmul = transform.include @subschedule_with_embedded_choice failures(propagate) (%matmul, %outer_par, %outer_tile_size) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    %tiled_tiled_matmul = transform.include @subschedule_with_embedded_choice failures(propagate) (%tiled_matmul, %inner_seq, %inner_tile_size) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @subschedule_with_embedded_choice(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}, %arg2: !transform.param<i64> {transform.readonly}) -> !transform.any_op {
    %0 = transform.tune.alternatives<"par_or_seq_tiling"> selected_region = %arg1 : !transform.param<i64> -> !transform.any_op {
      %tiled_linalg_op, %loops = transform.structured.tile_using_for %arg0 tile_sizes [%arg2] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      transform.yield %tiled_linalg_op : !transform.any_op
    }, {
      %tiled_op, %forall_op = transform.structured.tile_using_forall %arg0 tile_sizes [%arg2] : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      transform.yield %tiled_op : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.param.constant 1 : i64 -> !transform.param<i64>
    %2 = transform.param.constant 32 : i64 -> !transform.param<i64>
    %3 = transform.tune.knob<"inner_par_or_seq"> = 0 : i64 from options = [0, 1] -> !transform.param<i64>
    %4 = transform.param.constant 8 : i64 -> !transform.param<i64>
    %5 = transform.include @subschedule_with_embedded_choice failures(propagate) (%0, %1, %2) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    %6 = transform.include @subschedule_with_embedded_choice failures(propagate) (%5, %3, %4) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op, sym_name = "subschedule_with_embedded_choice"}> ({
  ^bb0(%arg1: !transform.any_op, %arg2: !transform.param<i64>, %arg3: !transform.param<i64>):
    %7 = "transform.tune.alternatives"(%arg2) <{name = "par_or_seq_tiling"}> ({
      %9:2 = "transform.structured.tile_using_for"(%arg1, %arg3) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      "transform.yield"(%9#0) : (!transform.any_op) -> ()
    }, {
      %8:2 = "transform.structured.tile_using_forall"(%arg1, %arg3) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0>, static_tile_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op)
      "transform.yield"(%8#0) : (!transform.any_op) -> ()
    }) : (!transform.param<i64>) -> !transform.any_op
    "transform.yield"(%7) : (!transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.param.constant"() <{value = 1 : i64}> : () -> !transform.param<i64>
    %2 = "transform.param.constant"() <{value = 32 : i64}> : () -> !transform.param<i64>
    %3 = "transform.tune.knob"() <{name = "inner_par_or_seq", options = [0, 1], selected = 0 : i64}> : () -> !transform.param<i64>
    %4 = "transform.param.constant"() <{value = 8 : i64}> : () -> !transform.param<i64>
    %5 = "transform.include"(%0, %1, %2) <{failure_propagation_mode = 1 : i32, target = @subschedule_with_embedded_choice}> : (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    %6 = "transform.include"(%5, %3, %4) <{failure_propagation_mode = 1 : i32, target = @subschedule_with_embedded_choice}> : (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        reject_verify tune_alternatives_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    "transform.tune.alternatives"() <{name = "4way", selected_region_attr = 3 : index}> ({
      %5 = "transform.param.constant"() <{value = "eeny"}> : () -> !transform.any_param
      "transform.yield"(%5) : (!transform.any_param) -> ()
    }, {
      %4 = "transform.param.constant"() <{value = "meeny"}> : () -> !transform.any_param
      "transform.yield"(%4) : (!transform.any_param) -> ()
    }, {
      %3 = "transform.param.constant"() <{value = "miny"}> : () -> !transform.any_param
      "transform.yield"(%3) : (!transform.any_param) -> ()
    }, {
      %2 = "transform.param.constant"() <{value = "moe"}> : () -> !transform.any_param
      "transform.yield"(%2) : (!transform.any_param) -> ()
    }) : () -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'transform.yield' op expected terminator to have as many operands as the parent op has results"#,
        }
    }
}
