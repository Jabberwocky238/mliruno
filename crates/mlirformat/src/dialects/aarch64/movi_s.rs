//! `aarch64.movi_s`：MOVI（向量，32 位），`movi <Vd>.<2s|4s>, #imm8`：每个 32 位元素都装 `imm8`（不移位）。

use super::vreg::VReg;
use crate::{UImm, mlir};

/// MOVI（32 位、lsl #0）：各 32 位元素装同一个 8 位立即数（op = 0、cmode = 0000）。`splat(1)` 一类小常量一条装出（同 LLVM），
/// 寄存器分配可在用处重装，不必从一个共用的常量寄存器逐个拷（kern::ops::mul32 四个累加器的初值）。移位形式（lsl #8/16/24）待补
#[mlir::op(
    "aarch64.movi_s",
    format = "`[` `imm` `=` $imm `]` attr-dict `:` `->` type($rd)",
    asmfmt = "`movi` $rd `,` `#` $imm",
    mcfmt = "0 {rd.q}:1 0 0111100000 imm[7:5] 0000 01 imm[4:0] rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct MoviS {
    /// 各元素的值（0..=255）
    pub imm: UImm<8>,
    /// 结果 Vd（`2s` / `4s`）
    #[dtype]
    pub rd: VReg,
}

#[cfg(test)]
mod tests {
    use super::super::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<MoviS>(&[("movi v3.4s, #1", 0x4F00_0423), ("movi v4.2s, #200", 0x0F06_0504)]);
    }
}
