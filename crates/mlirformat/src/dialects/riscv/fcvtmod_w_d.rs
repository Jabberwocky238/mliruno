//! `riscv.fcvtmod_w_d`：FCVTMOD.W.D（Zfa 扩展），`fcvtmod.w.d rd, rs1, rtz`：双精度转 32 位有符号整数，取模（同 Java / JS 的截断语义），
//! 舍入模式固定为 rtz。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FCVTMOD.W.D：双精度向零截断后取低 32 位（溢出不饱和），结果符号扩展
#[mlir::op(
    "riscv.fcvtmod_w_d",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fcvtmod.w.d` $rd `,` $rs1 `,` `rtz`",
    mcfmt = "1100001 01000 rs1:5 001 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtmodWD {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FcvtmodWD>(&[
            ("fcvtmod.w.d a0, fa1, rtz", 0xC285_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtmodWD>(&["fcvtmod.w.d a0, fa1", "fcvtmod.w.d a0, fa1, rne"]);
    }
}
