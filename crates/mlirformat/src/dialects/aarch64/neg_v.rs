//! `aarch64.neg_v`：NEG（向量），`neg <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VReg};
use crate::mlir;

/// NEG（向量）：整数取负
#[mlir::op(
    "aarch64.neg_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`neg` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 1 01110 {rd.size,rn.size}:2 10000 01011 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct NegV {
    /// 源 Vn
    #[dtype(reg = VReg)]
    pub rn: ValueId,
    /// 结果 Vd（排列在它的类型上，各源按同一排列读）
    #[dtype]
    pub rd: VReg,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<NegV>(&[
            ("neg v0.4s, v1.4s", 0x6EA0_B820),
            ("neg v2.2d, v3.2d", 0x6EE0_B862),
            ("neg v4.16b, v5.16b", 0x6E20_B8A4),
            ("neg v6.8h, v7.8h", 0x6E60_B8E6),
        ]);
    }
}
