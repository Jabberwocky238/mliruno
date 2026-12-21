//! `aarch64.ssra_16b`：SSRA（向量，立即数），`ssra <Vd>.16b, <Vn>.16b, #<n>`：各道算术右移常量位后累加到 Vd。

use mlircontext::ValueId;

use super::vreg::{V16b};
use crate::{RShift, mlir};

/// SSRA：各道算术右移常量位后累加（acc + (rn >> sh)，同 LLVM 把 `add(acc, sshr(x))` 选成它）
#[mlir::op(
    "aarch64.ssra_16b",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`ssra` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 0001 sh:3 00010 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SsraV16b {
    /// 累加的原值（寄存器与 `rd` 相同）
    #[dtype(reg = V16b)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V16b)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<8>,
    /// 结果 Vd
    #[dtype]
    pub rd: V16b,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SsraV16b>(&[("ssra v0.16b, v1.16b, #3", 0x4F0D_1420)]);
    }
}
