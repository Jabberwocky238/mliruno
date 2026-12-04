#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.file`: A file container operation
///
/// A `file` represents a single C/C++ file.
///
/// `mlir-translate` ignores the body of all `emitc.file` ops
/// unless the `-file-id=id` flag is used. With that flag, all `emitc.file` ops
/// with matching id are emitted.
///
/// Example:
///
/// ```mlir
/// emitc.file "main" {
///   emitc.func @func_one() {
///     emitc.return
///   }
/// }
/// ```
#[mlir::op("emitc.file", format = "$id attr-dict-with-keyword $bodyRegion", traits(HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable))]
pub struct FileOp<'a> {
    pub id: Attribute<'a>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}
