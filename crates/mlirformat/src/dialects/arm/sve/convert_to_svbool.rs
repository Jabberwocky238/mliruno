use super::*;

/// `arm.sve.convert_to_svbool`（上游 `arm_sve.convert_to_svbool`）：把谓词掩码转成 svbool（末维 `[16]` 的 i1）
#[mlir::op(
    "arm.sve.convert_to_svbool",
    format = "$source attr-dict `:` type($source)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<SVEPredicateMask>(source), AnyTypeOf<SVBoolMask>(result), ToSvbool(source, result))
)]
pub struct SveConvertToSvboolOp {
    pub source: ValueId,
    #[dtype(map(source, svbool))]
    pub result: Type<'static>,
}
