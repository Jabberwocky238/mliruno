#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.func`: PDL Interpreter Function Operation
///
/// `pdl_interp.func` operations act as interpreter functions. These are
/// callable SSA-region operations that contain other interpreter operations.
/// Interpreter functions are used for both the matching and the rewriting
/// portion of the interpreter.
///
/// Example:
///
/// ```mlir
/// pdl_interp.func @rewriter(%root: !pdl.operation) {
///   %op = pdl_interp.create_operation "foo.new_operation"
///   pdl_interp.erase %root
///   pdl_interp.finalize
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("pdl_interp.func", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str, "function_type" = C::Type(Some(TypeOf::Function))))]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}
