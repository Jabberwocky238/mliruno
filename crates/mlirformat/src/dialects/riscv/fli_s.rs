//! `riscv.fli_s`：FLI.S（Zfa 扩展），`fli.s rd, imm`：装入 32 个固定浮点值之一（见 `fpimm.rs`）。

use super::fpimm::FliImm;
use super::reg::Fpr;
use crate::mlir;

/// FLI.S：装入单精度浮点立即数
#[mlir::op(
    "riscv.fli_s",
    format = "`[` `imm` `=` $imm `]` attr-dict `:` type($rd)",
    asmfmt = "`fli.s` $rd `,` $imm",
    mcfmt = "1111000 00001 imm:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FliS {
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
        check_asm_mc::<FliS>(&[
            ("fli.s fa0, -1.0", 0xF010_0553),
            ("fli.s fa0, min", 0xF010_8553),
            ("fli.s fa0, 1.52587890625e-05", 0xF011_0553),
            ("fli.s fa0, 0.3125", 0xF014_8553),
            ("fli.s fa0, 1.0", 0xF018_0553),
            ("fli.s fa0, 65536.0", 0xF01E_8553),
            ("fli.s fa0, inf", 0xF01F_0553),
            ("fli.s fa0, nan", 0xF01F_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FliS>(&["fli.s fa0, 1", "fli.s fa0, 0.1", "fli.s fa0, 0.0", "fli.s a0, 1.0"]);
    }
}
