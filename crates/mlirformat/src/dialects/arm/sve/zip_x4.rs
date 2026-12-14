use super::*;

/// `arm.sve.zip.x4`（上游 `arm_sve.zip.x4`）：四个向量交错（`zip`，四路）
#[mlir::op(
    "arm.sve.zip.x4",
    format = "$sourceV1 `,` $sourceV2 `,` $sourceV3 `,` $sourceV4 attr-dict `:` type($sourceV1)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(source_v1, source_v2, source_v3, source_v4, result_v1, result_v2, result_v3, result_v4), AnyTypeOf<SVEVector>(source_v1, source_v2, source_v3, source_v4, result_v1, result_v2, result_v3, result_v4))
)]
pub struct SveZipX4Op {
    #[name = "sourceV1"]
    pub source_v1: ValueId,
    #[name = "sourceV2"]
    pub source_v2: ValueId,
    #[name = "sourceV3"]
    pub source_v3: ValueId,
    #[name = "sourceV4"]
    pub source_v4: ValueId,
    #[name = "resultV1"]
    pub result_v1: Type<'static>,
    #[name = "resultV2"]
    pub result_v2: Type<'static>,
    #[name = "resultV3"]
    pub result_v3: Type<'static>,
    #[name = "resultV4"]
    pub result_v4: Type<'static>,
}
