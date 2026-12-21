//! `riscv.fli_d`：FLI.D（Zfa 扩展），`fli.d rd, imm`：装入 32 个固定浮点值之一（见 `fpimm.rs`）。

use super::fpimm::FliImm;
use super::reg::Fpr;
use crate::mlir;

/// FLI.D：装入双精度浮点立即数
#[mlir::op(
    "riscv.fli_d",
    format = "`[` `imm` `=` $imm `]` attr-dict `:` type($rd)",
    asmfmt = "`fli.d` $rd `,` $imm",
    mcfmt = "1111001 00001 imm:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FliD {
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
        check_asm_mc::<FliD>(&[
            ("fli.d fa0, -1.0", 0xF210_0553),
            ("fli.d fa0, min", 0xF210_8553),
            ("fli.d fa0, 1.52587890625e-05", 0xF211_0553),
            ("fli.d fa0, 0.3125", 0xF214_8553),
            ("fli.d fa0, 1.0", 0xF218_0553),
            ("fli.d fa0, 65536.0", 0xF21E_8553),
            ("fli.d fa0, inf", 0xF21F_0553),
            ("fli.d fa0, nan", 0xF21F_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FliD>(&["fli.d fa0, 1", "fli.d fa0, 0.1", "fli.d fa0, 0.0", "fli.d a0, 1.0"]);
    }
}
