#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.store_nd`: stores a n-D block register region back to memory
///
/// StoreNdOp essentially mimics the hardware block write instruction io
/// write a block of data from register into the memory region as described
/// by the TensorDesc. It takes a set of optional cache hints for each level
/// of cache, L1, L2 and L3. If hardware does not have a correspoding cache,
/// Corresponding cache hint attribute will be masked.
///
/// The tensor descriptor can be 1D, 2D, 3D, or higher dimensional. When the
/// tensor descriptor has more than 2 dimensions, the leading dimensions are
/// treated as **batch dimensions** that are unrolled to unit dimensions during
/// lowering. At the subgroup level, the store_nd operation executes at 2D
/// granularity to match the 2D block IO hardware support. The value vector
/// must have the same shape as the tensor descriptor. The number of offset
/// indices must match the rank of the tensor descriptor.
///
/// At lane level, the input vector represents the data to be stored by each lane.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `value`: A vector value representing the tensor tile to be stored. Can be
///   1D, 2D, 3D, or higher dimensional where leading dimensions are batch dimensions.
///
/// - `TensorDesc`: A tensor descriptor specifying the base nd-region of memory and
///   the tensor tile to be stored. Can be 1D, 2D, 3D, or higher dimensional
///   where leading dimensions are batch dimensions.
///
/// - `offsets`: Index values representing per-dimension offsets from the base position
///   encoded in `TensorDesc`. They are encoded via `offsets` and `const_offsets`.
///   The number of offsets must match the tensor descriptor rank.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] Cache-hint attributes indicating the
///   desired behavior at the L1, L2, and L3 cache levels.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand as well as
///   the value to be stored (they are identical). Only valid at workgroup and subgroup levels.
///
/// Example 1 (Workgroup level, 2D):
/// ```mlir
///   xegpu.store_nd %3, %2 {l1_hint = #xegpu.cache_hint<uncached>,
///                          l2_hint = #xegpu.cache_hint<write_back>,
///                          l3_hint = #xegpu.cache_hint<write_through>,
///                          layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32]>}
///                          : vector<32x256xf16>, !xegpu.tensor_desc<32x256xf16>
/// ```
///
/// Example 2 (lane level, 2D):
/// ```mlir
///   xegpu.store_nd %3, %2 {l1_hint = #xegpu.cache_hint<uncached>,
///                          l2_hint = #xegpu.cache_hint<write_back>,
///                          l3_hint = #xegpu.cache_hint<write_through>}
///                          : vector<8xf16>, !xegpu.tensor_desc<8x16xf16>
/// ```
///
/// Example 3 (3D with batch dimension):
/// ```mlir
///   // Store 4 independent 8x16 blocks
///   xegpu.store_nd %value, %tdesc[0, 0, 0] <{l1_hint = #xegpu.cache_hint<write_back>}>
///     : vector<4x8x16xf16>, !xegpu.tensor_desc<4x8x16xf16>
/// ```
#[mlir::op("xegpu.store_nd", format = "$value `,` $TensorDesc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `:` type($value) `,` qualified(type($TensorDesc))", effects(write(op)), ods("const_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "l1_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l2_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l3_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"]))))]
pub struct StoreNdOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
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
    pub value_ty: Type<'a>,
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
}
