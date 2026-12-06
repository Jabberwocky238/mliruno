use super::*;

#[mlir::op(
    "vector.extract",
    format = "$source `` index_list($dynamic_position, $static_position) attr-dict `:` type($result) `from` type($source)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExtractOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dynamic_position_ty)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attribute<'static>,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub dynamic_position_ty: Type<'static>,
    pub result: Type<'static>,
}
