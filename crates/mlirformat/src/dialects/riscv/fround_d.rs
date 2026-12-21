//! `riscv.fround_d`：FROUND.D（Zfa 扩展），`fround.d rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FROUND.D：双精度取整为整数值（不报不精确）
#[mlir::op(
    "riscv.fround_d",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fround.d` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "0100001 00100 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FroundD {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: Rm<7>,
    /// rm 为 dyn 时隐式读的舍入模式寄存器（`!riscv.frm`，同 LLVM）
    #[dtype(reg = Frm, when = rm)]
    pub frm: Option<ValueId>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FroundD>(&[
            ("fround.d fa0, fa1", 0x4245_F553),
            ("fround.d fa0, fa1, rtz", 0x4245_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FroundD>(&["fround.d fa0, a1"]);
    }
}
