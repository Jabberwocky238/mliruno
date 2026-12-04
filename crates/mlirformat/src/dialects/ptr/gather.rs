#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.gather`: Gather operation
///
/// The `gather` operation performs conditional loads from multiple memory
/// locations specified by `ptrs` based on a mask `mask`. Elements of the
/// result corresponding to masked-off lanes are taken from the passthrough
/// operand.
///
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the result type.
///
/// Examples:
/// ```mlir
/// // Gather values from multiple memory locations
/// %result = ptr.gather %ptrs, %mask, %passthrough :
///   vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
///
/// // Gather with alignment
/// %result = ptr.gather %ptrs, %mask, %passthrough alignment = 8 :
///   vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
/// ```
#[mlir::op("ptr.gather", format = "$ptrs `,` $mask `,` $passthrough (`alignment` `=` $alignment^)? attr-dict `:` type($ptrs) `->` type($result)", results(result), effects(custom))]
pub struct GatherOp<'a> {
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub passthrough: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    pub ptrs_ty: Type<'a>,
    #[dtype(i1 = result)]
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}
