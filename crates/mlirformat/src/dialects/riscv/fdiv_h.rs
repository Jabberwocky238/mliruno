//! `riscv.fdiv_h`：FDIV.H（Zfh 扩展），`fdiv.h rd, rs1, rs2, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FDIV.H：半精度除
#[mlir::op(
    "riscv.fdiv_h",
    format = "$rs1 `,` $rs2 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fdiv.h` $rd `,` $rs1 `,` $rs2 (`,` $rm^)?",
    mcfmt = "0001110 rs2:5 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FdivH {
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
        check_asm_mc::<FdivH>(&[
            ("fdiv.h fa0, fa1, fa2", 0x1CC5_F553),
            ("fdiv.h ft0, ft1, ft2, rne", 0x1C20_8053),
            ("fdiv.h fs0, fs1, fs2, rtz", 0x1D24_9453),
            ("fdiv.h fa0, fa1, fa2, rmm", 0x1CC5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FdivH>(&["fdiv.h fa0, fa1", "fdiv.h fa0, fa1, a2", "fdiv.h fa0, fa1, fa2, xyz"]);
    }
}
