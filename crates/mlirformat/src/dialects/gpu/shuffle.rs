#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.shuffle`: Shuffles values within a subgroup.
///
/// The "shuffle" op moves values across lanes in a subgroup (a.k.a., local
/// invocation) within the same subgroup. The `width` argument specifies the
/// number of lanes that participate in the shuffle, and must be uniform
/// across all lanes. Further, the first `width` lanes of the subgroup must
/// be active.
///
/// The intepretation of the `offset` arguments depends on the selected
/// `mode`.
///
/// Returns the `shuffleResult` and `true` if the current lane id is smaller
/// than `width`, and an unspecified value and `false` otherwise.
///
/// `xor` example:
///
/// ```mlir
/// %1, %2 = gpu.shuffle xor %0, %offset, %width : f32
/// ```
///
/// For lane `k`, returns the value `%0` from lane `k ^ offset`. Every lane
/// trades value with exactly one other lane.
///
/// `down` example:
///
/// ```mlir
/// %cst1 = arith.constant 1 : i32
/// %3, %4 = gpu.shuffle down %0, %cst1, %width : f32
/// ```
///
/// For lane `k`, returns the value from lane `(k + cst1)`. If `(k + cst1)` is
/// bigger than or equal to `width`, the value is poison and `valid` is `false`.
///
/// `up` example:
///
/// ```mlir
/// %cst1 = arith.constant 1 : i32
/// %5, %6 = gpu.shuffle up %0, %cst1, %width : f32
/// ```
///
/// For lane `k`, returns the value from lane `(k - cst1)`. If `(k - cst1)` is
/// smaller than `0`, the value is poison and `valid` is `false`.
///
/// `idx` example:
///
/// ```mlir
/// %cst0 = arith.constant 0 : i32
/// %7, %8 = gpu.shuffle idx %0, %cst0, %width : f32
/// ```
///
/// Broadcasts the value from lane 0 to all lanes.
#[mlir::op("gpu.shuffle", format = "$mode $value `,` $offset `,` $width attr-dict `:` type($value)", results(shuffle_result, valid), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("mode" = C::DialectCases("gpu.shuffle_mode", Pick::OneOf(&["xor", "up", "down", "idx"]))), kinds(operands = [K::Any, K::Integer, K::Integer], results = [K::Any, K::Integer]))]
pub struct ShuffleOp<'a> {
    #[slot(shuffle_result)]
    pub value: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(width_ty)]
    pub width: ValueId,
    #[attr(dialect = "gpu<shuffle_mode")]
    pub mode: Attribute<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub width_ty: Type<'a>,
    pub shuffle_result: Type<'a>,
    #[dtype(is = i1)]
    pub valid: Type<'a>,
}
