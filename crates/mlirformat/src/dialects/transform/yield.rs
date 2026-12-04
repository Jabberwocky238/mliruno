#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.yield`: Yields operation handles from a transform IR region
///
/// This terminator operation yields operation handles from regions of the
/// transform IR ops back to the containing op. It is not itself associated with
/// any transformation on the payload IR and is used for flow purposes only.
#[mlir::op(
    "transform.yield",
    format = "$operands attr-dict (`:` type($operands)^)?",
    traits(IsTerminator),
    effects(custom)
)]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence private @__transform_main(%root: !transform.any_op) {
    transform.print %root { name = "in self-contained" } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence private @__transform_main(%arg0: !transform.any_op) {
    transform.print %arg0 {name = "in self-contained"} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main", sym_visibility = "private"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.print"(%arg0) <{name = "in self-contained"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @external_def(%root: !transform.any_op {transform.readonly}) {
    transform.print %root { name = "external_def" } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @external_def(%arg0: !transform.any_op {transform.readonly}) {
    transform.print %arg0 {name = "external_def"} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "external_def"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.print"(%arg0) <{name = "external_def"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @print_message(%arg0: !transform.any_op {transform.readonly})

  transform.named_sequence @reference_other_module(%arg0: !transform.any_op) {
    transform.include @print_message failures(propagate) (%arg0) : (!transform.any_op) -> ()
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @print_message(!transform.any_op {transform.readonly})
  transform.named_sequence @reference_other_module(%arg0: !transform.any_op) {
    transform.include @print_message failures(propagate) (%arg0) : (!transform.any_op) -> ()
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "print_message"}> ({
  }) : () -> ()
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "reference_other_module"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.include"(%arg0) <{failure_propagation_mode = 1 : i32, target = @print_message}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        reject_verify yield_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main", sym_visibility = "private"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.print"(%arg0) <{name = "in self-contained"}> : (!transform.any_op) -> ()
    "transform.yield"(%arg0) : (!transform.any_op) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"expected terminator to have as many operands as the parent op has results"#,
        }
    }
}
