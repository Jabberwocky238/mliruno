#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.param.constant`: Produces a new transform dialect parameter value associated with the given attribute
///
/// Produces a new transform dialect parameter associated with the singleton
/// list containing the given attribute. The operation itself always succeeds,
/// but the general association check may fail if the parameter type does not
/// accept the given kind of attribute as valid.
#[mlir::op("transform.param.constant", format = "$value attr-dict `->` type($param)", results(param), traits(ParamProducerTransformOpTrait), effects(custom))]
pub struct ParamConstantOp<'a> {
    pub value: Attribute<'a>,
    pub param: Type<'a>,
}
