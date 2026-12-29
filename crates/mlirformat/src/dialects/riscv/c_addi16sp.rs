//! `riscv.c_addi16sp`：C.ADDI16SP（C 扩展），`c.addi16sp sp, 32`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::Sp;
use crate::mlir;

/// C.ADDI16SP：sp 加非零立即数（×16），`addi sp, sp, imm`
#[mlir::op(
    "riscv.c_addi16sp",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.addi16sp` $rd `,` $imm",
    mcfmt = "011 imm[9] 00010 imm[4] imm[6] imm[8:7] imm[5] 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAddi16sp {
    /// 源寄存器 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Sp,
    /// 立即数
    pub imm: CImm<-512, 496, 16, true>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_c, rejects_asm, rejects_c};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CAddi16sp>(&[("c.addi16sp sp, 32", &[0x05, 0x61])]);
    }

    /// 立即数为 0 是保留编码
    #[test]
    fn rejects() {
        rejects_c::<CAddi16sp>(&[0x6101]);
        rejects_asm::<CAddi16sp>(&["c.addi16sp sp, 8", "c.addi16sp a0, 16", "c.addi16sp sp, 512"]);
    }
}
