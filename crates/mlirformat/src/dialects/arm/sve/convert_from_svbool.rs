use super::*;

/// `arm.sve.convert_from_svbool`（上游 `arm_sve.convert_from_svbool`）：把 svbool（末维 `[16]` 的 i1）转成较窄的谓词掩码
#[mlir::op(
    "arm.sve.convert_from_svbool",
    format = "$source attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<SVBoolMask>(source), AnyTypeOf<SVEPredicateMask>(result), FromSvbool(source, result))
)]
pub struct SveConvertFromSvboolOp {
    #[dtype(map(result, svbool))]
    pub source: ValueId,
    pub result: Type<'static>,
}
