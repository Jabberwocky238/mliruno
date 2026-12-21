//! `riscv.fcvt_q_lu`：FCVT.Q.LU（Q 扩展），`fcvt.q.lu rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FCVT.Q.LU：64 位无符号整数转四精度（精确）
#[mlir::op(
    "riscv.fcvt_q_lu",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fcvt.q.lu` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "1101011 00011 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtQLu {
    /// 源 rs1（通用寄存器）
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 rne）
    pub rm: Rm<0>,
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
        check_asm_mc::<FcvtQLu>(&[
            ("fcvt.q.lu fa0, a0", 0xD635_0553),
            ("fcvt.q.lu fa0, a0, rup", 0xD635_3553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtQLu>(&["fcvt.q.lu fa0, fa0"]);
    }
}
