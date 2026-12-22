//! `aarch64.uaddlv_b`：UADDLV（字节），`uaddlv <Hd>, <Vn>.<T>`：各字节道零扩展后相加，16 位的和放进 h 寄存器（其余位清零）。

use mlircontext::ValueId;

use super::reg::FprH;
use super::vreg::VBytes;
use crate::mlir;

/// UADDLV：字节道求和，结果加宽
#[mlir::op(
    "aarch64.uaddlv_b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`uaddlv` $rd `,` $rn",
    mcfmt = "0 {rn.q}:1 1 01110 00 11000 00011 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UaddlvB {
    /// 源 Vn（`8b` / `16b`，排列在它的类型上）
    #[dtype(reg = VBytes)]
    pub rn: ValueId,
    /// 结果 Hd
    #[dtype]
    pub rd: FprH,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<UaddlvB>(&[("uaddlv h0, v1.8b", 0x2E30_3820), ("uaddlv h2, v3.16b", 0x6E30_3862)]);
    }
}
