#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.func`: Shape function
///
/// An operation with a name containing a single `SSACFG` region which
/// represents a shape transfer function or helper function for shape transfer
/// function.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("shape.func", default_dialect = "shape", traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "function_type" = C::Type(Some(TypeOf::Function)), "sym_visibility" = C::Str))]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub body: RegionId,
}
