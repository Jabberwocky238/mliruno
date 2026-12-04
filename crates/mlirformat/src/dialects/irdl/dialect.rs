#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.dialect`: Define a new dialect
///
/// The `irdl.dialect` operation defines a dialect. All operations, attributes,
/// and types defined inside its region will be part of the dialect.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   ...
/// }
/// ```
///
/// The above program defines a `cmath` dialect.
#[mlir::op("irdl.dialect", format = "$sym_name attr-dict-with-keyword custom<SingleBlockRegion>($body)", traits(IsIsolatedFromAbove, NoTerminator, SymbolTable), ods("sym_name" = C::Str))]
pub struct DialectOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}
