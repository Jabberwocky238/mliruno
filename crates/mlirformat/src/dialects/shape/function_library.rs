#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.function_library`: Represents shape functions and corresponding ops
///
/// Represents a list of shape functions and the ops whose shape transfer
/// functions they represent.
///
/// Example:
///
/// ```mlir
/// shape.function_library {
///   func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {
///     %0 = shape_of %arg : !shape.value_shape -> !shape.shape
///     return %0 : !shape.shape
///   }
/// } mapping {
///   std.atan = @same_result_shape
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("shape.function_library", default_dialect = "shape", traits(AffineScope, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable), ods("sym_name" = C::Str, "sym_visibility" = C::Str))]
pub struct FunctionLibraryOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub mapping: Attribute<'a>,
    pub body: RegionId,
}
