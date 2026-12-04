#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.declare_mapper`: declare mapper directive
///
/// The declare mapper directive declares a user-defined mapper for a given
/// type, and defines a mapper-identifier that can be used in a map clause.
#[mlir::op("omp.declare_mapper", format = "$sym_name `:` $type $body attr-dict", traits(IsIsolatedFromAbove, SingleBlock), ods("sym_name" = C::Str, "type" = C::Type(None)))]
pub struct DeclareMapperOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub body: RegionId,
}
