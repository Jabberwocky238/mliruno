//! `riscv.fcvt_h_wu`：FCVT.H.WU（Zfh 扩展），`fcvt.h.wu rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FCVT.H.WU：32 位无符号整数转半精度
#[mlir::op(
    "riscv.fcvt_h_wu",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fcvt.h.wu` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "1101010 00001 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtHWu {
    /// 源 rs1（通用寄存器）
    #[dtype(reg = Gpr)]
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FcvtHWu>(&[
            ("fcvt.h.wu fa0, a0", 0xD415_7553),
            ("fcvt.h.wu fa0, a0, rup", 0xD415_3553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtHWu>(&["fcvt.h.wu fa0, fa0"]);
    }
}
