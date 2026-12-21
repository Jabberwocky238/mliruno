//! `riscv.fdiv_s`：FDIV.S，`fdiv.s rd, rs1, rs2, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FDIV.S：单精度除
#[mlir::op(
    "riscv.fdiv_s",
    format = "$rs1 `,` $rs2 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fdiv.s` $rd `,` $rs1 `,` $rs2 (`,` $rm^)?",
    mcfmt = "0001100 rs2:5 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FdivS {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FdivS>(&[
            ("fdiv.s fa0, fa1, fa2", 0x18C5_F553),
            ("fdiv.s ft0, ft1, ft2, rne", 0x1820_8053),
            ("fdiv.s fs0, fs1, fs2, rtz", 0x1924_9453),
            ("fdiv.s fa0, fa1, fa2, rmm", 0x18C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FdivS>(&["fdiv.s fa0, fa1", "fdiv.s fa0, fa1, a2", "fdiv.s fa0, fa1, fa2, xyz"]);
    }
}
