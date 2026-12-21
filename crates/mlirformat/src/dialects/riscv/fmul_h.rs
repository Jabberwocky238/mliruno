//! `riscv.fmul_h`：FMUL.H（Zfh 扩展），`fmul.h rd, rs1, rs2, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FMUL.H：半精度乘
#[mlir::op(
    "riscv.fmul_h",
    format = "$rs1 `,` $rs2 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fmul.h` $rd `,` $rs1 `,` $rs2 (`,` $rm^)?",
    mcfmt = "0001010 rs2:5 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmulH {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmulH>(&[
            ("fmul.h fa0, fa1, fa2", 0x14C5_F553),
            ("fmul.h ft0, ft1, ft2, rne", 0x1420_8053),
            ("fmul.h fs0, fs1, fs2, rtz", 0x1524_9453),
            ("fmul.h fa0, fa1, fa2, rmm", 0x14C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmulH>(&["fmul.h fa0, fa1", "fmul.h fa0, fa1, a2", "fmul.h fa0, fa1, fa2, xyz"]);
    }
}
