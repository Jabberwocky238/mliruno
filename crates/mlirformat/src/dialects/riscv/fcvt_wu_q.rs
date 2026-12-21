//! `riscv.fcvt_wu_q`：FCVT.WU.Q（Q 扩展），`fcvt.wu.q rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FCVT.WU.Q：四精度转32 位无符号整数
#[mlir::op(
    "riscv.fcvt_wu_q",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fcvt.wu.q` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "1100011 00001 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtWuQ {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    #[dtype]
    pub rd: Gpr,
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
        check_asm_mc::<FcvtWuQ>(&[
            ("fcvt.wu.q a0, fa0", 0xC615_7553),
            ("fcvt.wu.q a0, fa0, rtz", 0xC615_1553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtWuQ>(&["fcvt.wu.q fa0, fa0"]);
    }
}
