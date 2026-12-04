#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from pdl.gen.rs ----

/// `pdl.apply_native_constraint`: Apply a native constraint to a set of provided entities
///
/// `pdl.apply_native_constraint` operations apply a native C++ constraint, that
/// has been registered externally with the consumer of PDL, to a given set of
/// entities and optionally return a number of values.
///
/// Example:
///
/// ```mlir
/// // Apply `myConstraint` to the entities defined by `input`, `attr`, and `op`.
/// pdl.apply_native_constraint "myConstraint"(%input, %attr, %op : !pdl.value, !pdl.attribute, !pdl.operation)
/// // Apply constraint `with_result` to `root`. This constraint returns an attribute.
/// %attr = pdl.apply_native_constraint "with_result"(%root : !pdl.operation) : !pdl.attribute
/// ```
#[mlir::op(
    "pdl.apply_native_constraint",
    format = "$name `(` $args `:` type($args) `)` (`:` type($results)^)? attr-dict",
    results(results),
    traits(HasParent = [PatternOp]),
    ods(
        "name" = C::Str,
        "isNegated" = C::Bool
    ),
    verifier
)]
pub struct ApplyNativeConstraintOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    #[attr(name = "isNegated", default = "false")]
    pub is_negated: Option<Attribute<'a>>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for ApplyNativeConstraintOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if v.ssa().operands(op).is_empty() {
                return {
                    Err("expected at least one argument".into())
                };
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_native_constraint_accept_0 {
            input: r#"module @negated_constraint {
  pdl.pattern : benefit(1) {
    %root = operation
    pdl.apply_native_constraint "constraint"(%root : !pdl.operation) {isNegated = true}
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @negated_constraint {
  pdl.pattern : benefit(1) {
    %0 = operation 
    apply_native_constraint "constraint"(%0 : !pdl.operation) {isNegated = true}
    rewrite %0 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "negated_constraint"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.apply_native_constraint"(%0) <{isNegated = true, name = "constraint"}> : (!pdl.operation) -> ()
    "pdl.rewrite"(%0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_native_constraint_accept_1 {
            input: r#"module @attribute_literal {

  pdl.pattern : benefit(1) {
    %attr = attribute = 10
    pdl.apply_native_constraint "constraint"(%attr: !pdl.attribute)

    %root = operation
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @attribute_literal {
  pdl.pattern : benefit(1) {
    %0 = attribute = 10 : i64
    apply_native_constraint "constraint"(%0 : !pdl.attribute)
    %1 = operation 
    rewrite %1 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "attribute_literal"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.attribute"() <{value = 10 : i64}> : () -> !pdl.attribute
    "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "constraint"}> : (!pdl.attribute) -> ()
    %1 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%1) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_native_constraint_accept_2 {
            input: r#"pdl.pattern : benefit(1) {
    %attr = attribute = 10
    %type = pdl.apply_native_constraint "return_type_constr"(%attr: !pdl.attribute) : !pdl.type
    %root = operation -> (%type : !pdl.type)
    rewrite %root with "rewriter"
}
"#,
            custom: r#"module {
  pdl.pattern : benefit(1) {
    %0 = attribute = 10 : i64
    %1 = apply_native_constraint "return_type_constr"(%0 : !pdl.attribute) : !pdl.type
    %2 = operation  -> (%1 : !pdl.type)
    rewrite %2 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.attribute"() <{value = 10 : i64}> : () -> !pdl.attribute
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "return_type_constr"}> : (!pdl.attribute) -> !pdl.type
    %2 = "pdl.operation"(%1) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    "pdl.rewrite"(%2) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify apply_native_constraint_cover_0 {
            input: r#""builtin.module"() <{sym_name = "negated_constraint"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.apply_native_constraint"() <{isNegated = true, name = "constraint"}> : () -> ()
    "pdl.rewrite"(%0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'pdl.apply_native_constraint' op expected at least one argument"#,
        }
    }
}
