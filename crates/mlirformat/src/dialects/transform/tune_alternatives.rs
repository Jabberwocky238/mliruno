#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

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
#[mlir::op("transform.tune.alternatives", format = "`<` $name `>` (`selected_region` `=` custom<AlternativesOpSelectedRegion>( $selected_region_attr, $selected_region_param)^)? attr-dict-with-keyword (`:` type($selected_region_param)^)? (`->` type($results)^)? $alternatives", results(results))]
pub struct TuneAlternativesOp<'a> {
    #[slot(selected_region_param_ty)]
    pub selected_region_param: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub selected_region_attr: Option<Attribute<'a>>,
    pub alternatives: Vec<RegionId>,
    pub selected_region_param_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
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
    }
}
