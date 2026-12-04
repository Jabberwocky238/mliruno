#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.load`: load a set of scattered data points from memory.
///
/// It (aka. load) load data per each lane. The output
///   describes the data being loaded at the subgroup level, so its size is
///   consistent with the number of lanes in a subgroup. When the chunk size
///   is larger than 2, the output vector is a 2D vector, with dim-0 correspoding
///   to lanes, and dim-1 corresponding to the chunk size loaded by each lane.
///   The mask operand masks out memory access so that it is safe to pass out-of-boundary
///   addresses/offsets as long as they are masked. Each mask element applies to one lane.
///
///   In lane level, the result is a 1D vector that represents the data to be loaded by
///   each lane. If size is not 1, size should be equal to the chunk size.
///
///   This operation serves as an anchor through which users assign a layout attribute
///   to govern computation distribution.
///
///   Arguments:
///
///   - `source`: represents the memory region to be loaded from, which can be either a
///       1D memref or pointer (ui64, ui32, i64 or i32).
///
///   - `offsets`: represents offsets from source.
///       offsets is a vector of `index` type and vector length is either the subgroup size
///       or 1 at lane level. scalar offset is also valid for lane level.
///
///   - `mask`: is a vector of `i1` type, which is used to mask out the memory access.
///       mask is a vector of size equal to the subgroup size, or 1 at lane level.
///       scalar mask is also valid for lane level.
///
///   - `chunk_size`: [optional] represents contiguous number of elements to load from per work item.
///
///   - `l1_hint`, `l2_hint`, `l3_hint`: [optional] cache hints for each level of cache.
///
///   - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand or the result
///     of load. Only valid at workgroup and subgroup levels.
///
///   Results:
///   - `res`: represents loaded data
///
/// Example 1 (Subgroup level):
/// A variant accepts memref as base pointer or the source operand
/// could be a raw pointer (ui64, ui32, i64, i32).
/// ```mlir
///   %a = memref.alloc() : memref<1024xf32>
///   %offsets = vector.step : vector<16xindex>
///   %mask = vector.constant_mask [16]: vector<16xi1>
///   %val = xegpu.load %a[%offsets], %mask {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>,
///                          layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}
///     : memref<1024xf32>, vector<16xi1>, vector<16xindex> -> vector<16xf32>
/// ```
///
/// Example 2 (lane level):
/// lane level only accepts the offsets variant. chunk_size can be inferred from result
/// type. In this example, chunk_size is 8.
/// ```mlir
///   %2 = xegpu.load %1[%2], %0 <{l1_hint = #xegpu.cache_hint<cached>,
///                            l2_hint = #xegpu.cache_hint<uncached>,
///                            l3_hint = #xegpu.cache_hint<uncached>}>
///         : memref<128xf32>, vector<1xindex>, vector<1xi1> -> vector<8xf32>
/// ```
#[mlir::op("xegpu.load", format = "$source `[` $offsets `]` `,` $mask prop-dict attr-dict `:` qualified(type($source)) `,` qualified(type($offsets)) `,` qualified(type($mask)) `->` type($value)", results(value), effects(read(op)), ods("chunk_size" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "l1_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l2_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l3_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "contiguity" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct LoadGatherOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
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
    pub source_ty: Type<'a>,
    pub offsets_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value: Type<'a>,
}
