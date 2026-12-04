#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_atomic_umin`: Raw Buffer Unsigned Integer Atomic Min
///
/// The `amdgpu.raw_buffer_atomic_umin` op is a wrapper around the
/// buffer-based atomic signed integer min available on AMD GPUs.
///
/// The index into the buffer is computed as for `memref.store` with the addition
/// of `indexOffset` (which is used to aid in emitting vectorized code) and,
/// if present `sgprOffset` (which is added after bounds checks and includes
/// any non-zero offset on the memref type).
///
/// All indexing components are given in terms of the memref's element size, not
/// the byte lengths required by the intrinsic.
///
/// The op returns the value observed before the atomic update. Out of bounds
/// atomic operations are ignored in hardware.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op("amdgpu.raw_buffer_atomic_umin", format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)", results(old_value), traits(AttrSizedOperandSegments), effects(read(operand = 1), write(operand = 1)), ods("boundsCheck" = C::Bool, "indexOffset" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(results = [K::Integer]))]
pub struct RawBufferAtomicUminOp<'a> {
    #[slot(old_value)]
    pub value: ValueId,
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
    #[dtype(is = i32)]
    pub old_value: Type<'a>,
}
