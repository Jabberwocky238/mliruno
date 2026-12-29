//! `riscv.c_slli`：C.SLLI（C 扩展），`c.slli t0, 1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::GprNz;
use crate::mlir;

/// C.SLLI：逻辑左移，`slli rd, rd, shamt`
#[mlir::op(
    "riscv.c_slli",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.slli` $rd `,` $imm",
    mcfmt = "000 imm[5] {rd, rs1}:5 imm[4:0] 10",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CSlli {
    /// 源寄存器 rs1
    #[dtype(reg = GprNz)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
    /// 立即数
    pub imm: CImm<0, 63, 1, true>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CSlli>(&[("c.slli t0, 1", &[0x86, 0x02])]);
    }
}
