use super::*;

/// `arm.sve.masked.muli`（上游 `arm_sve.masked.muli`）：带掩码的整数乘：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.muli",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(IsCommutative, AllTypesMatch(src1, src2, res))
)]
pub struct SveMaskedMulIOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
