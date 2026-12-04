#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation loads a block of data from shared local memory (SLM) as specified
/// by the provided `mem_desc`. Memory descriptors of any rank (1D or higher) are supported.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///  - `mem_desc`: the memory descriptor identifying the SLM region.
///  - `offsets`: the coordinates within the memory descriptor to read from.
///  - `subgroup_block_io`: [optional] An attribute indicating that the operation can be lowered
///     to a subgroup block load. When this attribute is present, the offsets are subgroup-uniform
///     across all lanes. Only used on subgroup and lane level.
///  - `layout`: [optional] Describes the expected layout of the `mem_desc` operand as well as
///   the result of load (they are identical).
///     Only valid at workgroup and subgroup levels.
///
/// Results:
///  - `res`: the elements loaded from SLM.
///
/// Example (1D):
/// ```mlir
///     %1 = xegpu.load_matrix %0[%c0] : !xegpu.mem_desc<64xf16>, index -> vector<16xf16>
/// ```
///
/// Example (Workgroup level, 2D):
/// ```mlir
///     %c0 = arith.constant 0 : index
///     %1 = xegpu.load_matrix %0[%c0, %c0] <{
///             layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [32, 16]> }>
///       : !xegpu.mem_desc<128x128xf16, #xegpu.mem_layout<stride = [1, 128], block = [16, 16]>>
///       , index, index -> vector<128x128xf16>
/// ```
#[mlir::op("xegpu.load_matrix", format = "$mem_desc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `` `:` type($mem_desc, $offsets) `->` qualified(type($res))", results(res), effects(read(op)), ods("const_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "subgroup_block_io" = C::Unit))]
pub struct LoadMatrixOp<'a> {
    #[slot(mem_desc_ty)]
    pub mem_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    pub subgroup_block_io: bool,
    pub layout: Option<Attribute<'a>>,
    #[dtype(strip = "xegpu.mem_desc")]
    pub mem_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    pub res: Type<'a>,
}
