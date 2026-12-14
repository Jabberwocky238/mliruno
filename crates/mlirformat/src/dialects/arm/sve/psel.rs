use super::*;

/// `arm.sve.psel`（上游 `arm_sve.psel`）：`p2` 的第 `index` 位为真时结果是 `p1`，否则全假（`psel`）
#[mlir::op(
    "arm.sve.psel",
    format = "$p1 `,` $p2 `[` $index `]` attr-dict `:` type($p1) `,` type($p2)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(p1, result), AnyTypeOf<SVEPredicate>(p1, p2, result), Index(index))
)]
pub struct SvePselOp {
    pub p1: ValueId,
    pub p2: ValueId,
    #[dtype(is = index)]
    pub index: ValueId,
    pub result: Type<'static>,
}
