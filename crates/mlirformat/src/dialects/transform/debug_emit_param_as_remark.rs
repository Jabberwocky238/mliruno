#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.debug.emit_param_as_remark`: Prints the parameter as a diagnostic remark
///
/// This operation emits a diagnostic remark containing the string form of the
/// attributes associated with the parameter provided as attribute. It takes
/// as optional arguments:
///   - an additional message text to prepend;
///   - a handle pointing to operations the location of which will be used to
///     emit the diagnostic; if multiple operations are associated, the
///     diagnostic is emitted for all of their respective locations.
///
/// This operation always succeeds.
#[mlir::op("transform.debug.emit_param_as_remark", format = "$param (`,` $message^)? (`at` $anchor^)?attr-dict `:` type($param) (`,` type($anchor)^)?")]
pub struct EmitParamAsRemarkOp<'a> {
    #[slot(param_ty)]
    pub param: ValueId,
    #[slot(anchor_ty)]
    pub anchor: Vec<ValueId>,
    pub message: Option<Attribute<'a>>,
    pub param_ty: Type<'a>,
    pub anchor_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept debug_emit_param_as_remark_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(
      %arg0: !transform.any_op, %arg1: !transform.param<i64>,
      %arg2: !transform.param<i64>) {
    transform.debug.emit_param_as_remark %arg1 : !transform.param<i64>
    transform.debug.emit_param_as_remark %arg2 : !transform.param<i64>
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op, %arg1: !transform.param<i64>, %arg2: !transform.param<i64>) {
    transform.debug.emit_param_as_remark %arg1 : !transform.param<i64>
    transform.debug.emit_param_as_remark %arg2 : !transform.param<i64>
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op, !transform.param<i64>, !transform.param<i64>) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op, %arg1: !transform.param<i64>, %arg2: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg1) : (!transform.param<i64>) -> ()
    "transform.debug.emit_param_as_remark"(%arg2) : (!transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
