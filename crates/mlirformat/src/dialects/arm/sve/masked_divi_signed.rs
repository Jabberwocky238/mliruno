use super::*;

/// `arm.sve.masked.divi_signed`（上游 `arm_sve.masked.divi_signed`）：带掩码的有符号整数除：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.divi_signed",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(AllTypesMatch(src1, src2, res))
)]
pub struct SveMaskedDivISOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
