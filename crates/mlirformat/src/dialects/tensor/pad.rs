use super::*;

#[mlir::op(
    "tensor.pad",
    asm_name = "padded",
    format = "$source (`nofold` $nofold^)? `low` `` index_list($low, $static_low) `high` `` index_list($high, $static_high) $region attr-dict `:` type($source) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, SingleBlock, Pad(source, static_low, static_high, result), PadBody(region, result))
)]
pub struct PadOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub low: Vec<ValueId>,
    #[dtype(is = index)]
    pub high: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_low: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_high: Attribute<'static>,
    pub nofold: bool,
    pub region: RegionId,
    pub result: Type<'static>,
}
