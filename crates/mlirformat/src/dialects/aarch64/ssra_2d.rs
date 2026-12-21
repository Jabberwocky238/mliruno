//! `aarch64.ssra_2d`：SSRA（向量，立即数），`ssra <Vd>.2d, <Vn>.2d, #<n>`：各道算术右移常量位后累加到 Vd。

use mlircontext::ValueId;

use super::vreg::{V2d};
use crate::{RShift, mlir};

/// SSRA：各道算术右移常量位后累加（acc + (rn >> sh)，同 LLVM 把 `add(acc, sshr(x))` 选成它）
#[mlir::op(
    "aarch64.ssra_2d",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`ssra` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 1 sh:6 00010 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SsraV2d {
    /// 累加的原值（寄存器与 `rd` 相同）
    #[dtype(reg = V2d)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<64>,
    /// 结果 Vd
    #[dtype]
    pub rd: V2d,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SsraV2d>(&[("ssra v0.2d, v1.2d, #3", 0x4F7D_1420)]);
    }
}
