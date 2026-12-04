#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.masked_load`: Masked load operation
///
/// The `masked_load` operation performs a conditional load from memory based
/// on  a mask. Elements of the result corresponding to masked-off lanes are
/// taken from the passthrough operand.
///
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the result type.
///
/// Examples:
/// ```mlir
/// // Masked load with passthrough on vectors
/// %result = ptr.masked_load %ptr, %mask, %passthrough :
///   !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
///
/// // Masked load with passthrough on tensors
/// %result = ptr.masked_load %ptr, %mask, %passthrough :
///   !ptr.ptr<#ptr.generic_space> -> tensor<4xf32>
/// ```
#[mlir::op("ptr.masked_load", format = "$ptr `,` $mask `,` $passthrough (`alignment` `=` $alignment^)? attr-dict `:` qualified(type($ptr)) `->` type($result)", results(result), effects(custom))]
pub struct MaskedLoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub passthrough: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(i1 = result)]
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}
