#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.get_global`: get the memref pointing to a global variable
///
/// The `memref.get_global` operation retrieves the memref pointing to a
/// named global variable. If the global variable is marked constant, writing
/// to the result memref (such as through a `memref.store` operation) is
/// undefined.
///
/// Example:
///
/// ```mlir
/// %x = memref.get_global @foo : memref<2xf32>
/// ```
#[mlir::op("memref.get_global", format = "$name `:` type($result) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("name" = C::FlatSymbolRef), kinds(results = [K::MemRef]))]
pub struct GetGlobalOp<'a> {
    pub name: Attribute<'a>,
    pub result: Type<'a>,
}
