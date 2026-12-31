use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tensor.pad",
    format = "$source (`nofold` $nofold^)? `low` `` index_list($low, $static_low) `high` `` index_list($high, $static_high) $region attr-dict `:` type($source) `to` type($result)",
    traits(Pure, SingleBlock, TensorPad(source, static_low, static_high, result), DynamicMarkers(low, static_low), DynamicMarkers(high, static_high)),
    verify(PadBody(region, result))
)]
pub struct PadOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub low: Vec<ValueId>,
    #[dtype(is = index)]
    pub high: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_low: Attr,
    #[attr(dense = "i64")]
    pub static_high: Attr,
    pub nofold: bool,
    pub region: RegionId,
    pub result: Ty,
}

impl PadOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("padded".into())]);
}
