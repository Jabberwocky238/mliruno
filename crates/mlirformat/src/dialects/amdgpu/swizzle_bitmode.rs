#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.swizzle_bitmode`: AMDGPU ds_swizzle op, bitmode variant
///
/// High-level wrapper on bitmode `rocdl.ds_swizzle` op, masks are represented
/// as separate fields so user won't need to do manual bitpacking.
///
/// Supports arbitrary int/float/vector types, which will be repacked to i32 and
/// one or more `rocdl.ds_swizzle` ops during lowering.
#[mlir::op("amdgpu.swizzle_bitmode", format = "$src $and_mask $or_mask $xor_mask attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("and_mask" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "or_mask" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "xor_mask" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct SwizzleBitModeOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[attr(int = "i32")]
    pub and_mask: Attribute<'a>,
    #[attr(int = "i32")]
    pub or_mask: Attribute<'a>,
    #[attr(int = "i32")]
    pub xor_mask: Attribute<'a>,
    pub result: Type<'a>,
}
