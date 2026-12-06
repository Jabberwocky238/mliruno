//! `riscv.fcvt_s_d`：FCVT.S.D，`fcvt.s.d rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::rm::Rm;
use crate::mlir;

/// FCVT.S.D：双精度转单精度
#[mlir::op(
    "riscv.fcvt_s_d",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fcvt.s.d` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "0100000 00001 rs1:5 rm:3 rd:5 1010011"
)]
#[derive(PartialEq)]
pub struct FcvtSD {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: Rm<7>,
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FcvtSD>(&[
            ("fcvt.s.d fa0, fa1", 0x4015_F553),
            ("fcvt.s.d fa0, fa1, rtz", 0x4015_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtSD>(&["fcvt.s.d a0, fa1"]);
    }
}
