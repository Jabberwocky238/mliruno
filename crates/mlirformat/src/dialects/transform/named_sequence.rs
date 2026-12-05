#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Attribute;

/// `transform.named_sequence`: Named transform sequence that can be included elsewhere
///
/// Defines a named (callable, function-like) sequence of other Transform
/// dialect operations that can be included using `transform.include` as part of
/// another Transform dialect construct. This sequence is not processed
/// immediately but rather dispatched to when the inclusion is processed. The
/// arguments and results can be used to communicate a subset of mapping into
/// the named sequence. The sequence must consist of a single block and end with
/// a `transform.yield` terminator. The operands of the terminator become the
/// results of the `transform.include`.
///
/// When dispatched to, the operations in the named sequence are executed one by
/// one, similarly to the regular unnamed sequence. The failure propagation mode
/// is specified on the `transform.include`. Different inclusions may use
/// different failure propagation modes. This transform operation always
/// succeeds by itself, but the inclusion may fail if any of the operations
/// fail.
///
/// Named sequences can only appear at the top-level of the Transform dialect
/// nesting structure. That is, they cannot be nested in other Transform dialect
/// operations. Furthermore, one of the ancestors must have the `SymbolTable`
/// trait and have the `transform.with_named_sequence` attribute attached.
///
/// Named sequences may include other named sequences via `transform.include`,
/// but recursion is *not* allowed.
///
/// Its custom form a function's (`function_interface_impl`).
#[mlir::op(
    "transform.named_sequence",
    custom,
    traits(IsIsolatedFromAbove),
    effects(custom),
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str
    ),
    verifier
)]
pub struct NamedSequenceOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}

impl<'a> crate::Parse<'a> for NamedSequenceOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        crate::op::parse_func::<NamedSequenceOp<'a>, O>(p, None, &[], &mut crate::op::NoExtra)
    }
}

impl<'a> crate::Print<'a> for NamedSequenceOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        crate::op::print_func(self, op, p, None, &[], &[], |_| Ok(()))
    }
}

impl<'a> crate::VerifyOp<'a> for NamedSequenceOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __function_type = crate::Op::prop(self, "function_type");

            let Some(Attribute::Type(crate::Type::Function(ft))) = __function_type.as_ref() else { return Ok(()) };
            if let Some((Some(t), _)) = body(v.ssa(), op, 0)
                && v.ssa().name(t) == "transform.yield"
                && v.ssa().operands(t).len() != ft.results.len()
            {
                return Err(YIELD_COUNT.into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept named_sequence_accept_0 {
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
        accept named_sequence_accept_1 {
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
        accept named_sequence_accept_2 {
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
        accept named_sequence_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main", sym_visibility = "private", res_attrs = []}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.print"(%arg0) <{name = "in self-contained"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence private @__transform_main(%arg0: !transform.any_op) {
    transform.print %arg0 {name = "in self-contained"} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), res_attrs = [], sym_name = "__transform_main", sym_visibility = "private"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.print"(%arg0) <{name = "in self-contained"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for NamedSequenceOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for NamedSequenceOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for NamedSequenceOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for NamedSequenceOp<'a> {}
