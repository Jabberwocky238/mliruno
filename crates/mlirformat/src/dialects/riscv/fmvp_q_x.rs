//! `riscv.fmvp_q_x`：FMVP.Q.X（Q 扩展、Zfa，只在 RV64），`fmvp.q.x rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMVP.Q.X：两个通用寄存器拼成四精度（rs1 低 64 位，rs2 高 64 位）
#[mlir::op(
    "riscv.fmvp_q_x",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fmvp.q.x` $rd `,` $rs1 `,` $rs2",
    mcfmt = "1011011 rs2:5 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvpQX {
    /// 低 64 位 rs1（通用寄存器）
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 高 64 位 rs2（通用寄存器）
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvpQX>(&[
            ("fmvp.q.x fa0, a1, a2", 0xB6C5_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvpQX>(&["fmvp.q.x a0, a1, a2"]);
    }
}
