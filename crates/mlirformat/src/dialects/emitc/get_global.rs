#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.get_global`: Obtain access to a global variable
///
/// The `emitc.get_global` operation retrieves the lvalue of a
/// named global variable. If the global variable is marked constant, assigning
/// to that lvalue is undefined.
///
/// Example:
///
/// ```mlir
/// %x = emitc.get_global @foo : !emitc.array<2xf32>
/// %y = emitc.get_global @bar : !emitc.lvalue<i32>
/// ```
#[mlir::op("emitc.get_global", format = "$name `:` type($result) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("name" = C::FlatSymbolRef))]
pub struct GetGlobalOp<'a> {
    pub name: Attribute<'a>,
    pub result: Type<'a>,
}
