#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.func`: An operation with a name containing a single `SSACFG` region
///
/// Operations within the function cannot implicitly capture values defined
/// outside of the function, i.e. Functions are `IsolatedFromAbove`. All
/// external references must use function arguments or attributes that establish
/// a symbolic connection (e.g. symbols referenced by name via a string
/// attribute like SymbolRefAttr). While the MLIR textual form provides a nice
/// inline syntax for function arguments, they are internally represented as
/// “block arguments” to the first block in the region.
///
/// Only dialect attribute names may be specified in the attribute dictionaries
/// for function arguments, results, or the function itself.
///
/// Example:
///
/// ```mlir
/// // A function with no results:
/// emitc.func @foo(%arg0 : i32) {
///   emitc.call_opaque "bar" (%arg0) : (i32) -> ()
///   emitc.return
/// }
///
/// // A function with its argument as single result:
/// emitc.func @foo(%arg0 : i32) -> i32 {
///   emitc.return %arg0 : i32
/// }
///
/// // A function with specifiers attribute:
/// emitc.func @example_specifiers_fn_attr() -> i32
///             attributes {specifiers = ["static","inline"]} {
///   %0 = emitc.call_opaque "foo" (): () -> i32
///   emitc.return %0 : i32
/// }
///
/// // An external function definition:
/// emitc.func private @extern_func(i32)
///                     attributes {specifiers = ["extern"]}
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("emitc.func", traits(AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "function_type" = C::Type(Some(TypeOf::Function))))]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub specifiers: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}
