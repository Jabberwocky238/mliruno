#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.rewrite`: Specify the rewrite of a matched pattern
///
/// `pdl.rewrite` operations terminate the region of a `pdl.pattern` and specify
/// the main rewrite of a `pdl.pattern`, on the optional root operation. The
/// rewrite is specified either via a string name (`name`) to a native
/// rewrite function, or via the region body. The rewrite region, if specified,
/// must contain a single block. If the rewrite is external it functions
/// similarly to `pdl.apply_native_rewrite`, and takes a set of additional
/// positional values defined within the matcher as arguments. If the rewrite is
/// external, the root operation is passed to the native function as the leading
/// arguments. The root operation, if provided, specifies the starting point in
/// the pattern for the subgraph isomorphism search. Pattern matching will proceed
/// from this node downward (towards the defining operation) or upward
/// (towards the users) until all the operations in the pattern have been matched.
/// If the root is omitted, the pdl_interp lowering will automatically select
/// the best root of the pdl.rewrite among all the operations in the pattern.
///
/// Example:
///
/// ```mlir
/// // Specify an external rewrite function:
/// pdl.rewrite %root with "myExternalRewriter"(%value : !pdl.value)
///
/// // Specify a rewrite inline using PDL with the given root:
/// pdl.rewrite %root {
///   %op = pdl.operation "foo.op"(%arg0, %arg1)
///   pdl.replace %root with %op
/// }
///
/// // Specify a rewrite inline using PDL, automatically selecting root:
/// pdl.rewrite {
///   %op1 = pdl.operation "foo.op"(%arg0, %arg1)
///   %op2 = pdl.operation "bar.op"(%arg0, %arg1)
///   pdl.replace %root1 with %op1
///   pdl.replace %root2 with %op2
/// }
/// ```
#[mlir::op(
    "pdl.rewrite",
    default_dialect = "pdl",
    format = "($root^)? (`with` $name^ (`(` $externalArgs^ `:` type($externalArgs) `)`)?)? ($bodyRegion^)? attr-dict-with-keyword",
    traits(
        AttrSizedOperandSegments,
        HasParent = [PatternOp],
        IsTerminator,
        NoRegionArguments,
        NoTerminator,
        SingleBlock
    ),
    ods("name" = C::Str),
    types("root" = Tp::Dialect("pdl.operation")),
    verifier
)]
pub struct RewriteOp<'a> {
    #[slot(root_ty)]
    pub root: Vec<ValueId>,
    #[slot(external_args_ty, name = "externalArgs")]
    pub external_args: Vec<ValueId>,
    pub name: Option<Attribute<'a>>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    #[dtype(is = "!pdl.operation")]
    pub root_ty: Type<'a>,
    pub external_args_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for RewriteOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let empty = match (Some(v.ssa()), v.ssa().regions(op).first()) {
                (Some(ir), Some(r)) => ir.blocks(*r).is_empty(),
                (_, None) => true,
                (None, _) => false,
            };
            if crate::Op::prop(self, "name").as_ref().is_none() && empty {
                return Err("expected rewrite region to be non-empty if external name is not specified".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rewrite_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.with_pdl_patterns %root : !transform.any_op {
    ^bb0(%arg0: !transform.any_op):
      pdl.pattern @func_return : benefit(1) {
        %0 = pdl.operation "func.return"
        pdl.rewrite %0 with "transform.dialect"
      }

      sequence %arg0 : !transform.any_op failures(propagate) {
      ^bb1(%arg1: !transform.any_op):
        %0 = pdl_match @func_return in %arg1 : (!transform.any_op) -> !transform.op<"func.return">
        transform.debug.emit_remark_at %0, "matched" : !transform.op<"func.return">
      }
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.with_pdl_patterns %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      pdl.pattern @func_return : benefit(1) {
        %0 = operation "func.return" 
        rewrite %0 with "transform.dialect"
      }
      sequence %arg1 : !transform.any_op failures(propagate) {
      ^bb0(%arg2: !transform.any_op):
        %0 = pdl_match @func_return in %arg2 : (!transform.any_op) -> !transform.op<"func.return">
        transform.debug.emit_remark_at %0, "matched" : !transform.op<"func.return">
      }
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "func_return"}> ({
        %1 = "pdl.operation"() <{attributeValueNames = [], opName = "func.return", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
        "pdl.rewrite"(%1) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
        }) : (!pdl.operation) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @func_return}> : (!transform.any_op) -> !transform.op<"func.return">
        "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.op<"func.return">) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        reject_verify rewrite_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "func_return"}> ({
        %1 = "pdl.operation"() <{attributeValueNames = [], opName = "func.return", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
        "pdl.rewrite"(%1, %arg1) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 1>}> ({
        }) : (!pdl.operation, !transform.any_op) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @func_return}> : (!transform.any_op) -> !transform.op<"func.return">
        "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.op<"func.return">) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'pdl.rewrite' op operand #1 must be variadic of pdl type, but got '!transform.any_op'"#,
        }
        reject_verify rewrite_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "func_return"}> ({
        %1 = "pdl.operation"() <{attributeValueNames = [], opName = "func.return", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
        "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
        }) : (!pdl.operation) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @func_return}> : (!transform.any_op) -> !transform.op<"func.return">
        "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.op<"func.return">) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'pdl.rewrite' op expected rewrite region to be non-empty if external name is not specified"#,
        }
        reject_verify rewrite_cover_2 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "func_return"}> ({
        %1 = "pdl.operation"() <{attributeValueNames = [], opName = "func.return", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
        "pdl.rewrite"() <{name = "transform.dialect", operandSegmentSizes = array<i32: 0, 0>}> ({
        }) : () -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @func_return}> : (!transform.any_op) -> !transform.op<"func.return">
        "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.op<"func.return">) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'pdl.operation' op expected a bindable user when defined in the matcher body of a `pdl.pattern`"#,
        }
    }
}
