//! `riscv.fmaxm_h`：FMAXM.H（Zfa 扩展），`fmaxm.h rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Fpr;
use crate::mlir;

/// FMAXM.H：半精度最大（有 NaN 则为 NaN）
#[mlir::op(
    "riscv.fmaxm_h",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fmaxm.h` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010110 rs2:5 rs1:5 011 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmaxmH {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmaxmH>(&[
            ("fmaxm.h fa0, fa1, fa2", 0x2CC5_B553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmaxmH>(&["fmaxm.h fa0, fa1"]);
    }
}
