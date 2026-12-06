use super::*;

#[mlir::op(
    "tensor.pad",
    asm_name = "padded",
    format = "$source (`nofold` $nofold^)? `low` `` index_list($low, $static_low) `high` `` index_list($high, $static_high) $region attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, SingleBlock)
)]
pub struct PadOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(low_ty)]
    pub low: Vec<ValueId>,
    #[slot(high_ty)]
    pub high: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_low: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_high: Attribute<'static>,
    pub nofold: bool,
    pub region: RegionId,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub low_ty: Type<'static>,
    #[dtype(is = index)]
    pub high_ty: Type<'static>,
    pub result: Type<'static>,
}
