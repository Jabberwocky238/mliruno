//! `riscv.c_slli_rv32`：C.SLLI（C 扩展，RV32），`c.slli t0, 31`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::GprNz;
use crate::mlir;

/// C.SLLI：逻辑左移（RV32，移位量 5 位），`slli rd, rd, shamt`
#[mlir::op(
    "riscv.c_slli_rv32",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.slli` $rd `,` $imm",
    mcfmt = "000 0 {rd, rs1}:5 imm:5 10",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CSlliRv32 {
    /// 源寄存器 rs1
    #[dtype(reg = GprNz)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
    /// 立即数
    pub imm: CImm<0, 31, 1, true>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+c,+f -show-encoding
    #[test]
    fn encodings() {
        check_c::<CSlliRv32>(&[("c.slli t0, 31", &[0xFE, 0x02])]);
    }
}
