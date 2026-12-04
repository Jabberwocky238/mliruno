#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.prefetch_nd`: prefetches a n-D block to cache
///
/// It issues an instruction to prefetch a block of data from continuous
/// memory regions to each level of the cache based on their cache policy.
///
/// The tensor descriptor can be n-dimensional. When the
/// tensor descriptor has more than 2 dimensions, the leading dimensions are
/// treated as **batch dimensions** that are unrolled to unit dimensions during
/// lowering. At the subgroup level, the prefetch_nd operation executes at 2D
/// granularity to match the 2D block IO hardware support. The number of offset
/// indices must match the rank of the tensor descriptor.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
/// - `TensorDesc`: A tensor descriptor specifying the base nd-region of
///   memory and tensor tile to be prefetched. Can be 1D, 2D, 3D, or higher
///   dimensional where leading dimensions are batch dimensions.
///
/// - `offsets`: index values representing per-dimension offsets from the
///   base position encoded in `TensorDesc`. It is encoded via "offsets"
///   and "const_offsets". The number of offsets must match the tensor descriptor rank.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] An cache-hint attribute
///   indicating the desired behavior at the L1, L2, and L3 cache levels.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand.
///    Only valid at the workgroup and subgroup levels.
///
/// Example 1 (Workgroup level, 2D):
/// ```mlir
///   %c0 = arith.constant 0 : index
///   %c1 = arith.constant 1 : index
///   xegpu.prefetch_nd %tdesc[%c0, %c1] {l1_hint = #xegpu.cache_hint<cached>,
///                             l2_hint = #xegpu.cache_hint<cached>,
///                             l3_hint = #xegpu.cache_hint<cached>,
///                             layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32]> }
///     : !xegpu.tensor_desc<32x256xf16>
/// ```
///
/// Example 2 (3D with batch dimension):
/// ```mlir
///   // Prefetch 4 independent 8x16 blocks
///   xegpu.prefetch_nd %tdesc[0, 0, 0] <{l1_hint = #xegpu.cache_hint<cached>}>
///     : !xegpu.tensor_desc<4x8x16xf16>
/// ```
#[mlir::op("xegpu.prefetch_nd", format = "$TensorDesc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `:` qualified(type($TensorDesc))", ods("const_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "l1_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l2_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l3_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"]))))]
pub struct PrefetchNdOp<'a> {
    #[slot(tensor_desc_ty, name = "TensorDesc")]
    pub tensor_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'a>>,
    pub layout: Option<Attribute<'a>>,
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
}
