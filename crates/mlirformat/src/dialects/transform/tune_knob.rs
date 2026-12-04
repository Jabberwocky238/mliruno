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
