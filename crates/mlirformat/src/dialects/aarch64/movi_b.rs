//! `aarch64.movi_b`：MOVI（向量，8 位），`movi <Vd>.<8b|16b>, #imm8`：每个字节都装 `imm8`。

use super::vreg::VBytes;
use crate::{UImm, mlir};

/// MOVI（8 位）：各字节装同一个 8 位立即数（op = 0、cmode = 1110；`imm8` 在编码里拆成 abc / defgh 两段）。全 0 向量用它
/// 一条装出（同 LLVM 的 `movi v.16b, #0` / `movi v.2d, #0`），寄存器分配可在用处重装
#[mlir::op(
    "aarch64.movi_b",
    format = "`[` `imm` `=` $imm `]` attr-dict `:` `->` type($rd)",
    asmfmt = "`movi` $rd `,` `#` $imm",
    mcfmt = "0 {rd.q}:1 0 0111100000 imm[7:5] 1110 01 imm[4:0] rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct MoviB {
    /// 各字节的值
    pub imm: UImm<8>,
    /// 结果 Vd（`8b` / `16b`）
    #[dtype]
    pub rd: VBytes,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<MoviB>(&[
            ("movi v0.16b, #0", 0x4F00_E400),
            ("movi v1.8b, #255", 0x0F07_E7E1),
            ("movi v2.16b, #90", 0x4F02_E742),
        ]);
    }
}
