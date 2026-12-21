//! `riscv.fadd_q`：FADD.Q（Q 扩展），`fadd.q rd, rs1, rs2, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FADD.Q：四精度加
#[mlir::op(
    "riscv.fadd_q",
    format = "$rs1 `,` $rs2 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fadd.q` $rd `,` $rs1 `,` $rs2 (`,` $rm^)?",
    mcfmt = "0000011 rs2:5 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FaddQ {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FaddQ>(&[
            ("fadd.q fa0, fa1, fa2", 0x06C5_F553),
            ("fadd.q ft0, ft1, ft2, rne", 0x0620_8053),
            ("fadd.q fs0, fs1, fs2, rtz", 0x0724_9453),
            ("fadd.q fa0, fa1, fa2, rmm", 0x06C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FaddQ>(&["fadd.q fa0, fa1", "fadd.q fa0, fa1, a2", "fadd.q fa0, fa1, fa2, xyz"]);
    }
}
