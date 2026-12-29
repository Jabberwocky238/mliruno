//! `riscv.c_addi4spn`：C.ADDI4SPN（C 扩展），`c.addi4spn a0, sp, 8`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::{GprC, Sp};
use crate::mlir;

/// C.ADDI4SPN：sp 加非零立即数（×4）放进 x8–x15，`addi rd', sp, imm`
#[mlir::op(
    "riscv.c_addi4spn",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.addi4spn` $rd `,` $rs1 `,` $imm",
    mcfmt = "000 imm[5:4] imm[9:6] imm[2] imm[3] rd:3 00",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAddi4spn {
    /// 源寄存器 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprC,
    /// 立即数
    pub imm: CImm<0, 1020, 4, true>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_c, rejects_asm, rejects_c};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CAddi4spn>(&[("c.addi4spn a0, sp, 8", &[0x28, 0x00])]);
    }

    /// 立即数为 0 是保留编码
    #[test]
    fn rejects() {
        rejects_c::<CAddi4spn>(&[0x0000]);
        rejects_asm::<CAddi4spn>(&["c.addi4spn a0, sp, 0", "c.addi4spn a0, sp, 6", "c.addi4spn t0, sp, 16", "c.addi4spn a0, a1, 16"]);
    }
}
