//! `riscv.fmul_d`：FMUL.D，`fmul.d rd, rs1, rs2, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FMUL.D：双精度乘
#[mlir::op(
    "riscv.fmul_d",
    format = "$rs1 `,` $rs2 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fmul.d` $rd `,` $rs1 `,` $rs2 (`,` $rm^)?",
    mcfmt = "0001001 rs2:5 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmulD {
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
        check_asm_mc::<FmulD>(&[
            ("fmul.d fa0, fa1, fa2", 0x12C5_F553),
            ("fmul.d ft0, ft1, ft2, rne", 0x1220_8053),
            ("fmul.d fs0, fs1, fs2, rtz", 0x1324_9453),
            ("fmul.d fa0, fa1, fa2, rmm", 0x12C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmulD>(&["fmul.d fa0, fa1", "fmul.d fa0, fa1, a2", "fmul.d fa0, fa1, fa2, xyz"]);
    }
}
