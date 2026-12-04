#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitFieldUExtract`: Extract a bit field from an object, without sign extension.
///
/// The semantics are the same as with OpBitFieldSExtract with the exception
/// that there is no sign extension. The remaining bits of the result will
/// all be 0.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.BitFieldUExtract %base, %offset, %count : vector<3xi32>, i8, i8
/// ```
#[mlir::op("spirv.BitFieldUExtract", format = "$base `,` $offset `,` $count attr-dict `:` type($base) `,` type($offset) `,` type($count)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UnsignedOp), effects(), kinds(operands = [K::Any, K::Integer, K::Integer]))]
pub struct BitFieldUExtractOp<'a> {
    #[slot(result)]
    pub base: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    pub offset_ty: Type<'a>,
    pub count_ty: Type<'a>,
    pub result: Type<'a>,
}
