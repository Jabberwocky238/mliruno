//! `aarch64.ssra_4s`：SSRA（向量，立即数），`ssra <Vd>.4s, <Vn>.4s, #<n>`：各道算术右移常量位后累加到 Vd。

use mlircontext::ValueId;

use super::vreg::{V4s};
use crate::{RShift, mlir};

/// SSRA：各道算术右移常量位后累加（acc + (rn >> sh)，同 LLVM 把 `add(acc, sshr(x))` 选成它）
#[mlir::op(
    "aarch64.ssra_4s",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`ssra` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 01 sh:5 00010 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SsraV4s {
    /// 累加的原值（寄存器与 `rd` 相同）
    #[dtype(reg = V4s)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<32>,
    /// 结果 Vd
    #[dtype]
    pub rd: V4s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SsraV4s>(&[("ssra v0.4s, v1.4s, #3", 0x4F3D_1420)]);
    }
}
