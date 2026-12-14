use super::*;

/// `arm.sve.dupq_lane`（上游 `arm_sve.dupq_lane`）：把第 `lane` 个 128 位段广播到整个可伸缩向量（`dup` 的 Q 段形式）
#[mlir::op(
    "arm.sve.dupq_lane",
    format = "$src `[` $lane `]` attr-dict `:` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src, dst), I64Attr(lane), AnyTypeOf<SVEVector>(src, dst))
)]
pub struct SveDupqLaneOp {
    pub src: ValueId,
    #[attr(int = "i64")]
    pub lane: Attribute<'static>,
    pub dst: Type<'static>,
}
