#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.annotate`: Annotates the target operation with an attribute by name
///
/// Adds an attribute with the given `name` to the `target` operation. An
/// optional `param` handle can be provided to give the attribute a specific
/// value, else a UnitAttr is added. A single attribute will be broadcasted to
/// all target operations, otherwise the attributes will be mapped 1:1 based on
/// the order within the handles.
///
/// Produces a silenceable failure if the length of the parameter payload does
/// not match the length of the target payload. Does not consume the provided
/// handles.
#[mlir::op(
    "transform.annotate",
    format = "$target $name attr-dict (`=` $param^)?`:` type($target) (`,` type($param)^)?",
    effects(custom),
    ods("name" = C::Str)
)]
pub struct AnnotateOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(param_ty)]
    pub param: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub param_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept annotate_hand {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %p = transform.param.constant 2 -> !transform.param<i64>
    transform.annotate %arg0 "new_attr" = %p : !transform.any_op, !transform.param<i64>
    transform.annotate %arg0 "unit_attr" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.param.constant 2 : i64 -> !transform.param<i64>
    transform.annotate %arg0 "new_attr" = %0 : !transform.any_op, !transform.param<i64>
    transform.annotate %arg0 "unit_attr" : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 2 : i64}> : () -> !transform.param<i64>
    "transform.annotate"(%arg0, %0) <{name = "new_attr"}> : (!transform.any_op, !transform.param<i64>) -> ()
    "transform.annotate"(%arg0) <{name = "unit_attr"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
