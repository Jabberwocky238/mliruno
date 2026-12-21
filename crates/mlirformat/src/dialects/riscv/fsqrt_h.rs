//! `riscv.fsqrt_h`：FSQRT.H（Zfh 扩展），`fsqrt.h rd, rs1, rm`。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::reg::Frm;
use super::rm::Rm;
use crate::mlir;

/// FSQRT.H：半精度开方
#[mlir::op(
    "riscv.fsqrt_h",
    format = "$rs1 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fsqrt.h` $rd `,` $rs1 (`,` $rm^)?",
    mcfmt = "0101110 00000 rs1:5 rm:3 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FsqrtH {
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
        check_asm_mc::<FsqrtH>(&[
            ("fsqrt.h ft0, ft1", 0x5C00_F053),
            ("fsqrt.h fa0, fa1, rdn", 0x5C05_A553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FsqrtH>(&["fsqrt.h fa0, fa1, fa2"]);
    }
}
