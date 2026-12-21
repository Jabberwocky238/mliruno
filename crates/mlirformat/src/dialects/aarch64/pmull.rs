//! `aarch64.pmull`：PMULL（多项式乘，64 位 → 128 位），`pmull <Vd>.1q, <Vn>.1d, <Vm>.1d`（需要 FEAT_PMULL / aes）。

use mlircontext::ValueId;

use super::vreg::{V1d, V1q};
use crate::mlir;

/// PMULL：两个 64 位无进位相乘，得 128 位
#[mlir::op(
    "aarch64.pmull",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`pmull` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 0 01110 11 1 rm:5 111000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Pmull {
    /// 源 Vn.1d
    #[dtype(reg = V1d)]
    pub rn: ValueId,
    /// 源 Vm.1d
    #[dtype(reg = V1d)]
    pub rm: ValueId,
    /// 结果 Vd.1q
    #[dtype]
    pub rd: V1q,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+aes -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Pmull>(&[("pmull v0.1q, v1.1d, v2.1d", 0x0EE2_E020), ("pmull v31.1q, v30.1d, v29.1d", 0x0EFD_E3DF)]);
    }
}
