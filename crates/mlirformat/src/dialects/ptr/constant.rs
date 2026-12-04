#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.constant`: Pointer constant operation
///
/// The `constant` operation produces a pointer constant. The attribute must be
/// a typed attribute of pointer type.
///
/// Example:
///
/// ```mlir
/// // Create a null pointer
/// %null = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
/// ```
#[mlir::op("ptr.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value, strip = "ptr.ptr")]
    pub result: Type<'a>,
}
