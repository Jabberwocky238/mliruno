#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_store`: Raw Buffer Store, exposing GCN features
///
/// The `amdgpu.raw_buffer_store` op is a wrapper around the buffer store
/// intrinsics available on AMD GPUs, including extensions in newer GPUs.
///
/// The store index is computed as in `memref.store` with the addition of
/// `indexOffset` (which is included for uniformity with atomics and may be useful
/// when writing vectorized code) and `sgprOffset` (which is added after bounds
/// checks and implicitly includes the offset of the memref type if non-zero).
/// All index components are in terms of the elements of the memref, not bytes,
/// and are scaled up appropriately.
///
/// Out of bounds stores are ignored in hardware.
/// Wthether a vector write that includes some in-bounds and soeme out-of-bounds
/// components is partically completed is chipset-dependent.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op("amdgpu.raw_buffer_store", format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) (`,` type($indices)^)?", traits(AttrSizedOperandSegments), effects(write(operand = 1)), ods("boundsCheck" = C::Bool, "indexOffset" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct RawBufferStoreOp<'a> {
    #[slot(value_ty)]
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
    pub value_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sgpr_offset_ty: Type<'a>,
}
