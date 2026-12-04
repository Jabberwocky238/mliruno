#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.store`: store data to scattered memory locations.
///
/// It (aka. store) stores data to scattered memory locations. The value is
/// typically a 1D vector. But when the chunk size of the TensorDesc is larger than 1, it will be
/// a 2D vector instead. For the later case, dim-1 of the value correspods to the simd lanes
/// and the dim-0 of the value corresponds to the chunk size stored per lane. So `store_scatter`
/// has transpose effect, which is similar to `load_gather`. Therefore, a transpose attribute is
/// introduced on purpose, making sure users are aware of this implicit transformation.
///
/// In lane level, the result is a 1D vector that represents the data to be stored by
/// each lane. If size is not 1, size should be equal to the chunk size.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
///   Arguments:
///
///   - `value`: represents the data to be stored.
///
///   - `dest`: represents the memory region to be stored to, which can be either a
///       1D memref or pointer (ui64, ui32, i64 or i32).
///
///   - `offsets`: represents offsets from dest.
///       offsets is a vector of `index` type and vector length is either the subgroup size
///       or 1 at lane level. scalar offset is also valid for lane level.
///
///   - `mask`: is a vector of `i1` type, which is used to mask out the memory access.
///       mask is a vector of size equal to the subgroup size, or 1 at lane level.
///       scalar mask is also valid for lane level.
///
///   - `chunk_size`: [optional] represents contiguous number of elements to store to per work item.
///
///   - `l1_hint`, `l2_hint`, `l3_hint`: [optional] cache hints for each level of cache.
///
///   - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand or the value
///     to be stored. Only valid at workgroup and subgroup levels.
///
///
/// Example 1 (Subgroup level):
/// A variant accepts memref as base pointer and an offset.
/// The dest operand could be a raw pointer (uint64_t).
/// ```mlir
///   %a = memref.alloc() : memref<1024xf32>
///   %val = arith.constant dense<0.0> : vector<16xf32>
///   %offsets = vector.step : vector<16xindex>
///   %mask = vector.constant_mask [16]: vector<16xi1>
///   xegpu.store %val, %a[%offsets], %mask {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>,
///                          layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}
///     : vector<16xf32>, memref<1024xf32>, vector<16xi1>, vector<16xindex>
/// ```
///
/// Example 2 (Lane level):
/// Lane level IR only accepts the offsets variant. chunk_size can be inferred from value
/// type. In this example, chunk_size is 8.
/// ```mlir
///   xegpu.store %0, %1[%2], %3 <{l1_hint = #xegpu.cache_hint<uncached>,
///                            l2_hint = #xegpu.cache_hint<write_back>,
///                            l3_hint = #xegpu.cache_hint<write_through>}>
///         : vector<8xf32>, memref<256xf32>, vector<1xindex>, vector<1xi1>
/// ```
#[mlir::op("xegpu.store", format = "$value `,` $dest `[` $offsets `]` `,` $mask prop-dict attr-dict `:` qualified(type($value)) `,` qualified(type($dest)) `,` qualified(type($offsets)) `,` qualified(type($mask))", effects(write(op)), ods("chunk_size" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "l1_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l2_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l3_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "contiguity" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct StoreScatterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(offsets_ty)]
    pub offsets: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i64")]
    pub chunk_size: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'a>>,
    pub layout: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub contiguity: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    pub offsets_ty: Type<'a>,
    pub mask_ty: Type<'a>,
}
