//! `riscv.fnmadd_s`：FNMADD.S，`fnmadd.s rd, rs1, rs2, rs3, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FNMADD.S：单精度乘加（−rs1×rs2−rs3，只舍入一次）
#[mlir::op(
    "riscv.fnmadd_s",
    format = "$rs1 `,` $rs2 `,` $rs3 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) `,` type($rs3) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fnmadd.s` $rd `,` $rs1 `,` $rs2 `,` $rs3 (`,` $rm^)?",
    mcfmt = "rs3:5 00 rs2:5 rs1:5 rm:3 rd:5 1001111",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FnmaddS {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FnmaddS>(&[
            ("fnmadd.s fa0, fa1, fa2, fa3", 0x68C5_F54F),
            ("fnmadd.s ft0, ft1, ft2, ft3, rne", 0x1820_804F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FnmaddS>(&["fnmadd.s fa0, fa1, fa2"]);
    }
}
