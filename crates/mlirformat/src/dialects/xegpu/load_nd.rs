#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.load_nd`: loads a n-D block from memory (represented by TensorDesc)to registers (represented by vector)
///
/// LoadNdOp essentially mimics the hardware block read instruction to read
/// a block of data from memory to register. It takes a set of optional cache
/// hints for each level of cache, L1, L2 and L3. If hardware does not have a
/// correspoding cache, Corresponding cache hint attribute will be masked.
///
/// The tensor descriptor can be 1D, 2D, 3D, or higher dimensional. When the
/// tensor descriptor has more than 2 dimensions, the leading dimensions are
/// treated as **batch dimensions** that are unrolled to unit dimensions during
/// lowering. At the subgroup level, the load_nd operation executes at 2D
/// granularity to match the 2D block IO hardware support. The result vector
/// has the same shape as the tensor descriptor. The number of offset indices
/// must match the rank of the tensor descriptor.
///
/// On Intel GPUs, hardware-supported packing rearranges data elements during
/// the load of the B operand when the element bit-width is less than 32 bits
/// (for example, fp16). The transpose feature reorders data during the load
/// when the element type is fp32 or fp64. These two features are mutually
/// exclusive and shall not be enabled simultaneously. Both features support only
/// 2D blocked tensor_desc.
///
/// At lane level, result vector represents the data to be loaded by each lane.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `TensorDesc`: A tensor descriptor specifying the base nd-region of memory
///   and the tensor tile to be loaded. Can be 1D, 2D, 3D, or higher dimensional
///   where leading dimensions are batch dimensions.
///
/// - `offsets`: Index values representing per-dimension offsets from the base position
///   encoded in `TensorDesc`. They are encoded via `offsets` and `const_offsets`.
///   The number of offsets must match the tensor descriptor rank.
///
/// - `packed`: [optional] A unit attribute indicating that packing is applied
///   during the load when supported by the hardware. Only valid at lane level.
///
/// - `transpose`: [optional] An attribute describing a hardware-supported transpose
///   to be applied during the load. Only valid at Lane level.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] Cache-hint attributes indicating the
///   desired behavior at the L1, L2, and L3 cache levels.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand as well as the result of the load (they are identical). Only valid at workgroup and subgroup levels.
///
/// Example 1 (Workgroup level, 2D):
/// ```mlir
///   xegpu.load_nd %1 {transpose = [1, 0],
///                     l1_hint = #xegpu.cache_hint<cached>,
///                     l2_hint = #xegpu.cache_hint<uncached>,
///                     l3_hint = #xegpu.cache_hint<streaming>,
///                     layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32]>}
///           : !xegpu.tensor_desc<32x256xf32> -> vector<32x256xf32>
/// ```
///
/// Example 2 (lane level, 2D):
/// ```mlir
///   xegpu.load_nd %1 {l1_hint = #xegpu.cache_hint<cached>,
///                     l2_hint = #xegpu.cache_hint<uncached>}>
///     : !xegpu.tensor_desc<8x16xf32> -> vector<8xf32>
/// ```
///
/// Example 3 (3D with batch dimension):
/// ```mlir
///   // Load 4 independent 8x16 blocks
///   %result = xegpu.load_nd %tdesc[0, 0, 0] <{l1_hint = #xegpu.cache_hint<cached>}>
///     : !xegpu.tensor_desc<4x8x16xf16> -> vector<4x8x16xf16>
/// ```
#[mlir::op("xegpu.load_nd", format = "$TensorDesc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `:` qualified(type($TensorDesc)) `->` type($value)", results(value), effects(read(op)), ods("const_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "packed" = C::Unit, "transpose" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "l1_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l2_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"])), "l3_hint" = C::DialectCases("xegpu.cache_hint", Pick::OneOf(&["cached", "uncached", "streaming", "read_invalidate", "write_back", "write_through"]))), kinds(results = [K::Vector]))]
pub struct LoadNdOp<'a> {
    #[slot(tensor_desc_ty, name = "TensorDesc")]
    pub tensor_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    pub packed: bool,
    #[attr(dense = "i64")]
    pub transpose: Option<Attribute<'a>>,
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
    pub value: Type<'a>,
}
