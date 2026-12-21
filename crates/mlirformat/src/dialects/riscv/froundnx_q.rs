//! `riscv.froundnx_q`：FROUNDNX.Q（Q 扩展、Zfa），`froundnx.q rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FROUNDNX.Q：四精度取整为整数值（报不精确）
#[mlir::op(
    "riscv.froundnx_q",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`froundnx.q` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "0100011 00101 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FroundnxQ {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FroundnxQ>(&[
            ("froundnx.q fa0, fa1", 0x4655_F553),
            ("froundnx.q fa0, fa1, rup", 0x4655_B553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FroundnxQ>(&["froundnx.q fa0, a1"]);
    }
}
