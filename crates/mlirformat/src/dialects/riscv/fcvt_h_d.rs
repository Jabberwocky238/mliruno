//! `riscv.fcvt_h_d`：FCVT.H.D（Zfh 扩展），`fcvt.h.d rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FCVT.H.D：双精度转半精度
#[mlir::op(
    "riscv.fcvt_h_d",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fcvt.h.d` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "0100010 00001 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtHD {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FcvtHD>(&[
            ("fcvt.h.d fa0, fa1", 0x4415_F553),
            ("fcvt.h.d fa0, fa1, rtz", 0x4415_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtHD>(&["fcvt.h.d a0, fa1"]);
    }
}
