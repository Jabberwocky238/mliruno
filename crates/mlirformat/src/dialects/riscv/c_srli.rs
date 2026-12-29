//! `riscv.c_srli`：C.SRLI（C 扩展），`c.srli a1, 2`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::GprC;
use crate::mlir;

/// C.SRLI：逻辑右移，`srli rd', rd', shamt`
#[mlir::op(
    "riscv.c_srli",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.srli` $rd `,` $imm",
    mcfmt = "100 imm[5] 00 {rd, rs1}:3 imm[4:0] 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CSrli {
    /// 源寄存器 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprC,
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
        check_c::<CSrli>(&[("c.srli a1, 2", &[0x89, 0x81])]);
    }
}
