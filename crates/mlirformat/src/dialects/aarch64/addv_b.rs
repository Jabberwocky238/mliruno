//! `aarch64.addv_b`：ADDV（字节），`addv <Bd>, <Vn>.<T>`：各字节道相加（模 256），结果放进 b 寄存器（其余位清零）。

use mlircontext::ValueId;

use super::reg::FprB;
use super::vreg::VBytes;
use crate::mlir;

/// ADDV：字节道求和
#[mlir::op(
    "aarch64.addv_b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`addv` $rd `,` $rn",
    mcfmt = "0 {rn.q}:1 0 01110 00 11000 11011 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct AddvB {
    /// 源 Vn（`8b` / `16b`，排列在它的类型上）
    #[dtype(reg = VBytes)]
    pub rn: ValueId,
    /// 结果 Bd
    #[dtype]
    pub rd: FprB,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<AddvB>(&[
            ("addv b0, v1.8b", 0x0E31_B820),
            ("addv b2, v3.16b", 0x4E31_B862),
        ]);
    }
}
