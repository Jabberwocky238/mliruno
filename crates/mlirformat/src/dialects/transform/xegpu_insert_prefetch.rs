#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.insert_prefetch`: Adds xegpu prefetch ops to a load op.
///
/// Inserts `xegpu.prefetch_nd` operations for the given `xegpu.load_nd` op.
/// The load op must reside within the `scf.for` loop. Number of prefetch steps
/// is set by the `nb_prefetch` argument (default value is 1). Returns a handle
/// to the created `xegpu.create_nd_desc` op.
#[mlir::op(
    "transform.xegpu.insert_prefetch",
    format = "$target `nb_prefetch` `=` ($dynamic_nb_prefetch^):($static_nb_prefetch)? attr-dict `:` functional-type($target $dynamic_nb_prefetch, $desc_op)",
    results(desc_op)
)]
pub struct InsertPrefetchOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_nb_prefetch_ty)]
    pub dynamic_nb_prefetch: Vec<ValueId>,
    #[attr(int = "i64", default = "1", optional)]
    pub static_nb_prefetch: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub dynamic_nb_prefetch_ty: Vec<Type<'a>>,
    pub desc_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xegpu_insert_prefetch_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %func : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.get_load_op %1 : (!transform.any_value) -> !transform.any_op
    %3 = transform.xegpu.insert_prefetch %2 nb_prefetch = 1 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.canonicalization
    } : !transform.any_op

    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["xegpu.dpas"]} in %0 : (!transform.any_op) -> !transform.any_op
    %2 = transform.get_operand %1[0] : (!transform.any_op) -> !transform.any_value
    %3 = transform.xegpu.get_load_op %2 : (!transform.any_value) -> !transform.any_op
    %4 = transform.xegpu.insert_prefetch %3 nb_prefetch = 1 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.get_operand"(%1) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %3 = "transform.xegpu.get_load_op"(%2) : (!transform.any_value) -> !transform.any_op
    %4 = "transform.xegpu.insert_prefetch"(%3) <{static_nb_prefetch = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.canonicalization"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_insert_prefetch_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %func : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.get_load_op %1 : (!transform.any_value) -> !transform.any_op
    %nb = transform.param.constant 2 : i64 -> !transform.param<i64>
    %3 = transform.xegpu.insert_prefetch %2 nb_prefetch = %nb :  (!transform.any_op, !transform.param<i64>) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["xegpu.dpas"]} in %0 : (!transform.any_op) -> !transform.any_op
    %2 = transform.get_operand %1[0] : (!transform.any_op) -> !transform.any_value
    %3 = transform.xegpu.get_load_op %2 : (!transform.any_value) -> !transform.any_op
    %4 = transform.param.constant 2 : i64 -> !transform.param<i64>
    %5 = transform.xegpu.insert_prefetch %3 nb_prefetch = %4 : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.get_operand"(%1) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %3 = "transform.xegpu.get_load_op"(%2) : (!transform.any_value) -> !transform.any_op
    %4 = "transform.param.constant"() <{value = 2 : i64}> : () -> !transform.param<i64>
    %5 = "transform.xegpu.insert_prefetch"(%3, %4) : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.canonicalization"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
