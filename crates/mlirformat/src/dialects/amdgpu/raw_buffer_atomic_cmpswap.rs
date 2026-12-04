#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_atomic_cmpswap`: Raw Buffer Atomic compare-and-swap
///
/// The `amdgpu.raw_buffer_atomic_cmpswap` op is a wrapper around the
/// buffer-based atomic compare-and-swap min available on AMD GPUs.
///
/// The index into the buffer is computed as for `memref.store` with the addition
/// of `indexOffset` (which is used to aid in emitting vectorized code) and,
/// if present `sgprOffset` (which is added after bounds checks and includes
/// any non-zero offset on the memref type).
///
/// All indexing components are given in terms of the memref's element size, not
/// the byte lengths required by the intrinsic.
///
/// Out of bounds atomic operations are ignored in hardware.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op("amdgpu.raw_buffer_atomic_cmpswap", format = "attr-dict $src `,` $cmp `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)", results(value), traits(AttrSizedOperandSegments), effects(read(operand = 2), write(operand = 2)), ods("boundsCheck" = C::Bool, "indexOffset" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct RawBufferAtomicCmpswapOp<'a> {
    #[slot(value)]
    pub src: ValueId,
    #[slot(value)]
    pub cmp: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(sgpr_offset_ty, name = "sgprOffset")]
    pub sgpr_offset: Vec<ValueId>,
    #[attr(name = "boundsCheck", default = "true")]
    pub bounds_check: Option<Attribute<'a>>,
    #[attr(name = "indexOffset", int = "i32")]
    pub index_offset: Option<Attribute<'a>>,
    pub memref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sgpr_offset_ty: Type<'a>,
    pub value: Type<'a>,
}
