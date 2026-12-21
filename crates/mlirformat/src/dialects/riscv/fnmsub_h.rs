//! `riscv.fnmsub_h`：FNMSUB.H（Zfh 扩展），`fnmsub.h rd, rs1, rs2, rs3, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FNMSUB.H：半精度乘加（−rs1×rs2+rs3，只舍入一次）
#[mlir::op(
    "riscv.fnmsub_h",
    format = "$rs1 `,` $rs2 `,` $rs3 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) `,` type($rs3) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fnmsub.h` $rd `,` $rs1 `,` $rs2 `,` $rs3 (`,` $rm^)?",
    mcfmt = "rs3:5 10 rs2:5 rs1:5 rm:3 rd:5 1001011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FnmsubH {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 源 rs3（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs3: ValueId,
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
        check_asm_mc::<FnmsubH>(&[
            ("fnmsub.h fa0, fa1, fa2, fa3", 0x6CC5_F54B),
            ("fnmsub.h ft0, ft1, ft2, ft3, rne", 0x1C20_804B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FnmsubH>(&["fnmsub.h fa0, fa1, fa2"]);
    }
}
