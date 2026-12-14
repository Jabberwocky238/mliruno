use super::*;

/// `arm.sve.zip.x2`（上游 `arm_sve.zip.x2`）：两个向量交错（`zip`，两路）
#[mlir::op(
    "arm.sve.zip.x2",
    format = "$sourceV1 `,` $sourceV2 attr-dict `:` type($sourceV1)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(source_v1, source_v2, result_v1, result_v2), AnyTypeOf<SVEVector>(source_v1, source_v2, result_v1, result_v2))
)]
pub struct SveZipX2Op {
    #[name = "sourceV1"]
    pub source_v1: ValueId,
    #[name = "sourceV2"]
    pub source_v2: ValueId,
    #[name = "resultV1"]
    pub result_v1: Type<'static>,
    #[name = "resultV2"]
    pub result_v2: Type<'static>,
}
