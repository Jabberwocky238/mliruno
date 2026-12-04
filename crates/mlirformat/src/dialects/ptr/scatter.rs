#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.scatter`: Scatter operation
///
/// The `scatter` operation performs a conditional store of a value `value` to
/// multiple memory locations specified by `ptrs` based on a mask `mask`.
///
/// Only elements corresponding to set bits in the mask are written to memory.
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the value being stored.
///
/// Examples:
/// ```mlir
/// // Scatter values to multiple memory locations
/// ptr.scatter %value, %ptrs, %mask :
///   vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
///
/// // Scatter with alignment
/// ptr.scatter %value, %ptrs, %mask alignment = 8 :
///   vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
/// ```
#[mlir::op("ptr.scatter", format = "$value `,` $ptrs `,` $mask (`alignment` `=` $alignment^)? attr-dict `:` type($value) `,` type($ptrs)", effects(custom))]
pub struct ScatterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    pub ptrs_ty: Type<'a>,
    #[dtype(i1 = value_ty)]
    pub mask_ty: Type<'a>,
}
