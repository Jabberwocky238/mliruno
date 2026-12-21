//! `riscv.fli_h`：FLI.H（Zfa 扩展），`fli.h rd, imm`：装入 32 个固定浮点值之一（见 `fpimm.rs`）。

use super::fpimm::FliImm;
use super::reg::Fpr;
use crate::mlir;

/// FLI.H：装入半精度浮点立即数
#[mlir::op(
    "riscv.fli_h",
    format = "`[` `imm` `=` $imm `]` attr-dict `:` type($rd)",
    asmfmt = "`fli.h` $rd `,` $imm",
    mcfmt = "1111010 00001 imm:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FliH {
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 立即数（表的下标）
    pub imm: FliImm,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FliH>(&[
            ("fli.h fa0, -1.0", 0xF410_0553),
            ("fli.h fa0, min", 0xF410_8553),
            ("fli.h fa0, 1.52587890625e-05", 0xF411_0553),
            ("fli.h fa0, 0.3125", 0xF414_8553),
            ("fli.h fa0, 1.0", 0xF418_0553),
            ("fli.h fa0, 65536.0", 0xF41E_8553),
            ("fli.h fa0, inf", 0xF41F_0553),
            ("fli.h fa0, nan", 0xF41F_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FliH>(&["fli.h fa0, 1", "fli.h fa0, 0.1", "fli.h fa0, 0.0", "fli.h a0, 1.0"]);
    }
}
