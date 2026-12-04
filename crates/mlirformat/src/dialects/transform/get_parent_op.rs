#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_parent_op`: Gets handles to the closest parent ops
///
/// The handle defined by this Transform op corresponds to the parents of the
/// targeted payload ops (in the same order).
///
/// Requirements that parent ops must fulfill can be optionally specified. In
/// that case for each target op, the closest parent op that fulfills all
/// requirements, is returned.
/// - `isolated_from_above`: the parent op must be isolated from above
/// - `allow_empty_results`: get_parent_op is allowed to return an empty list
///   and still succeeds. In such a case, if `get_parent_op` fails for any
///   operation in the list, the entire transform returns an empty handle.
/// - `op_name`: the parent op must have the specified name
/// - `nth_parent`: get the n-th parent of that satisfies the above requirements
///
/// If `deduplicate` is set, the result handle does not contain any duplicate
/// ops. For example, given the list
/// "(childof(A), childof(B), childof(B), childof(A), childof(B))", the
/// resulting list will be just "(A, B)". Note that no other semantic ordering
/// is applied, e.g., "B" may itself be a parent of "A". This may have an impact
/// on the further transformation applied to the handle produced here.
///
/// If any of the given Payload IR ops has no such suitable parent, then:
///   - if `allow_empty_results` is set, the result handle is empty
///   - otherwise, the transformation produces a silenceable failure.
#[mlir::op(
    "transform.get_parent_op",
    format = "$target attr-dict `:` functional-type($target, $parent)",
    results(parent),
    traits(NavigationTransformOpTrait),
    effects(custom),
    ods(
        "isolated_from_above" = C::Unit,
        "allow_empty_results" = C::Unit,
        "op_name" = C::Str,
        "deduplicate" = C::Unit,
        "nth_parent" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(1),
            cases: None
        }
    )
)]
pub struct GetParentOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub isolated_from_above: bool,
    pub allow_empty_results: bool,
    pub op_name: Option<Attribute<'a>>,
    pub deduplicate: bool,
    #[attr(int = "i64", default = "1")]
    pub nth_parent: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub parent: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_parent_op_accept_0 {
            input: r#"module @transforms attributes { transform.with_named_sequence } {
  transform.named_sequence @decompose_pack(%module: !transform.any_op {transform.readonly}) {
    %pack = transform.structured.match ops{["linalg.pack"]} in %module : (!transform.any_op) -> !transform.any_op

    %1 = transform.get_parent_op %pack {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %1 {
      transform.apply_patterns.linalg.decompose_pack_unpack
    } : !transform.any_op

    transform.yield
  }
}
"#,
            custom: r#"module @transforms attributes {transform.with_named_sequence} {
  transform.named_sequence @decompose_pack(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.pack"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %1 {
      transform.apply_patterns.linalg.decompose_pack_unpack
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "decompose_pack"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.pack"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%1) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.linalg.decompose_pack_unpack"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_parent_op_accept_1 {
            input: r#"module @transforms attributes { transform.with_named_sequence } {
  transform.named_sequence @decompose_unpack(%module: !transform.any_op {transform.readonly}) {
    %pack = transform.structured.match ops{["linalg.unpack"]} in %module : (!transform.any_op) -> !transform.any_op

    %1 = transform.get_parent_op %pack {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %1 {
      transform.apply_patterns.linalg.decompose_pack_unpack
    } : !transform.any_op

    transform.yield
  }
}
"#,
            custom: r#"module @transforms attributes {transform.with_named_sequence} {
  transform.named_sequence @decompose_unpack(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.unpack"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %1 {
      transform.apply_patterns.linalg.decompose_pack_unpack
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "decompose_unpack"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.unpack"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%1) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.linalg.decompose_pack_unpack"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_parent_op_accept_2 {
            input: r#"module @transforms attributes { transform.with_named_sequence } {
  transform.named_sequence @vectorize_with_patterns(%module: !transform.any_op {transform.readonly}) {

    %0 = transform.structured.match ops{["linalg.generic"]} in %module : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.vectorize_children_and_apply_patterns %1 { vectorize_nd_extract } : (!transform.any_op) -> !transform.any_op

    transform.yield
   }
}
"#,
            custom: r#"module @transforms attributes {transform.with_named_sequence} {
  transform.named_sequence @vectorize_with_patterns(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.vectorize_children_and_apply_patterns %1 {vectorize_nd_extract} : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "vectorize_with_patterns"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.structured.vectorize_children_and_apply_patterns"(%1) <{vectorize_nd_extract}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_parent_op_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.op<"scf.for">
    transform.loop.unroll %1 { factor = 4 } : !transform.op<"scf.for">
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.op<"scf.for">
    transform.loop.unroll %1 {factor = 4 : i64} : !transform.op<"scf.for">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{nth_parent = 1 : i64, op_name = "scf.for"}> : (!transform.any_op) -> !transform.op<"scf.for">
    "transform.loop.unroll"(%1) <{factor = 4 : i64}> : (!transform.op<"scf.for">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_parent_op_cover_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %1 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2 = transform.get_parent_op %1 { deduplicate } : (!transform.any_op) -> !transform.any_op
    transform.apply_registered_pass "symbol-privatize"
        with options = { exclude = ["a", "b"] } to %2
        : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {deduplicate} : (!transform.any_op) -> !transform.any_op
    %2 = transform.apply_registered_pass "symbol-privatize" with options = {"exclude" = ["a", "b"]} to %1 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{deduplicate, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.apply_registered_pass"(%1) <{options = {exclude = ["a", "b"]}, pass_name = "symbol-privatize"}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_parent_op_cover_2 {
            input: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "decompose_pack"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.pack"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64, allow_empty_results = unit}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%1) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.linalg.decompose_pack_unpack"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module @transforms attributes {transform.with_named_sequence} {
  transform.named_sequence @decompose_pack(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.pack"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {allow_empty_results, isolated_from_above} : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %1 {
      transform.apply_patterns.linalg.decompose_pack_unpack
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "decompose_pack"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.pack"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{allow_empty_results, isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%1) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.linalg.decompose_pack_unpack"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
