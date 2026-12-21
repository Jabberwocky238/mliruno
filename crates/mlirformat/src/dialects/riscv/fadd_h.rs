//! `riscv.fadd_h`：FADD.H（Zfh 扩展），`fadd.h rd, rs1, rs2, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FADD.H：半精度加
#[mlir::op(
    "riscv.fadd_h",
    format = "$rs1 `,` $rs2 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fadd.h` $rd `,` $rs1 `,` $rs2 (`,` $rm^)?",
    mcfmt = "0000010 rs2:5 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FaddH {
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
        check_asm_mc::<FaddH>(&[
            ("fadd.h fa0, fa1, fa2", 0x04C5_F553),
            ("fadd.h ft0, ft1, ft2, rne", 0x0420_8053),
            ("fadd.h fs0, fs1, fs2, rtz", 0x0524_9453),
            ("fadd.h fa0, fa1, fa2, rmm", 0x04C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FaddH>(&["fadd.h fa0, fa1", "fadd.h fa0, fa1, a2", "fadd.h fa0, fa1, fa2, xyz"]);
    }
}
