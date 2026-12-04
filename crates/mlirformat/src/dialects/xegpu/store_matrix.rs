#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation stores a `data` fragment into the shared local memory region
/// specified by a `mem_desc`. Memory descriptors of any rank (1D or higher) are supported.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///  - `mem_desc`: the memory descriptor specifying the SLM region.
///  - `offsets`: the coordinates within the memory descriptor where the data will be written.
///  - `data`: the values to be stored.
///  - `subgroup_block_io`: [optional] An attribute indicating that the operation can be lowered
///     to a subgroup block store. When this attribute is present, the offsets are subgroup-uniform
///     across all lanes. Only used on subgroup and lane level.
///  - `layout`: [optional] Describes the expected layout of the `mem_desc` operand as well as
///     the value to be stored (they are identical). Only valid at workgroup and subgroup levels.
///
/// Example (1D):
/// ```mlir
///     xegpu.store_matrix %1, %0[%c0] : vector<16xf16>, !xegpu.mem_desc<64xf16>, index
/// ```
///
/// Example (Workgroup level, 2D):
/// ```mlir
///     %c0 = arith.constant 0 : index
///     xegpu.store_matrix %1, %0[%c0, %c0] <{
///             layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [32, 16]> }>
///       : vector<128x128xf16>, !xegpu.mem_desc<128x128xf16>>, index, index
/// ```
#[mlir::op("xegpu.store_matrix", format = "$data `,` $mem_desc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `` `:` type($data, $mem_desc, $offsets)", effects(write(op)), ods("const_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "subgroup_block_io" = C::Unit))]
pub struct StoreMatrixOp<'a> {
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mem_desc_ty)]
    pub mem_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    pub subgroup_block_io: bool,
    pub layout: Option<Attribute<'a>>,
    pub data_ty: Type<'a>,
    #[dtype(strip = "xegpu.mem_desc")]
    pub mem_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
}
