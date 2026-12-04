#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_broadcast`: Broadcasts a value from the specific lane across subgroup
///
/// Broadcasts a value from one lane to all active lanes in a subgroup. The
/// result is guaranteed to be uniform across the active lanes in subgroup.
///
/// The possible broadcast types are:
///
/// * `first_active_lane` - broadcasts the value from the first active lane
/// in the subgroup.
/// * `specific_lane` - broadcasts from the specified lane. The lane index
/// must be uniform and within the subgroup size. The result is poison if the
/// lane index is invalid, non subgroup-uniform, or if the source lane is not
/// active.
#[mlir::op("gpu.subgroup_broadcast", format = "$src `,` $broadcast_type ($lane^)? attr-dict `:` type($result)", results(result), traits(ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects(), ods("broadcast_type" = C::DialectCases("gpu.broadcast", Pick::OneOf(&["first_active_lane", "specific_lane"]))))]
pub struct SubgroupBroadcastOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[slot(lane_ty)]
    pub lane: Vec<ValueId>,
    #[attr(dialect = "gpu<broadcast")]
    pub broadcast_type: Attribute<'a>,
    #[dtype(is = i32)]
    pub lane_ty: Type<'a>,
    pub result: Type<'a>,
}
