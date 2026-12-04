#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.dupq_lane`: Broadcast indexed 128-bit segment to vector
///
/// This operation fills each 128-bit segment of a vector with the elements
/// from the indexed 128-bit segment of the source vector. If the VL is
/// 128 bits the operation is a NOP. If the index exceeds the number of
/// 128-bit segments in a vector the result is an all-zeroes vector.
///
/// Example:
/// ```mlir
/// // VL == 256
/// // %X = [A B C D x x x x]
/// %Y = arm_sve.dupq_lane %X[0] : vector<[4]xi32>
/// // Y = [A B C D A B C D]
///
/// // %U = [x x x x x x x x A B C D E F G H]
/// %V = arm_sve.dupq_lane %U[1] : vector<[8]xf16>
/// // %V = [A B C D E F H A B C D E F H]
/// ```
///
/// Note: The semantics of the operation match those of the `svdupq_lane` intrinsics.
/// [Source](https://developer.arm.com/architectures/instruction-sets/intrinsics/#q=svdupq_lane)
#[mlir::op("arm_sve.dupq_lane", format = "$src `[` $lane `]` attr-dict `:` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("lane" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct DupQLaneOp<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[attr(int = "i64")]
    pub lane: Attribute<'a>,
    pub dst: Type<'a>,
}
