#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.tune.knob`: Represents a tunable parameter with a set of options
///
/// Provides a representation for "tunables" within schedules.
///
/// Each op represents a single tunable, which has a `name` and a set
/// of valid `options` described by an attribute. Without a specified
/// `selected` option, this op represents a non-deterministic choice
/// that has yet to be resolved -- as such, the interpreter runtime
/// semantics is to raise a failure.
///
/// The non-deterministic choice is resolved through providing a
/// `selected` attribute. When provided, the interpreter runtime
/// semantics are to return the `selected` attribute as a param through
/// the op's result.
///
/// -----
///
/// In case the `options` attribute is an `ArrayAttr`, the verifier
/// checks that the provided `selected` attribute occurs in `options`.
#[mlir::op("transform.tune.knob", format = "`<` $name `>` (`=` $selected^ `from`)? `options` `=` $options attr-dict `->` qualified(type($result))", results(result))]
pub struct KnobOp<'a> {
    pub name: Attribute<'a>,
    pub options: Attribute<'a>,
    pub selected: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tune_knob_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %value_in_half_range = transform.tune.knob<"bounded"> = 4242 from options = affine_set<(d0) : (d0 - 2 >= 0)>  -> !transform.any_param
    transform.yield
  }
}
"#,
            custom: r#"#set = affine_set<(d0) : (d0 - 2 >= 0)>
module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.tune.knob<"bounded"> = 4242 : i64 from options = #set -> !transform.any_param
    transform.yield 
  }
}

"#,
            generic: r#"#set = affine_set<(d0) : (d0 - 2 >= 0)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.tune.knob"() <{name = "bounded", options = #set, selected = 4242 : i64}> : () -> !transform.any_param
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
