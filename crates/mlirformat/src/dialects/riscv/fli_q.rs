//! `riscv.fli_q`：FLI.Q（Q 扩展、Zfa），`fli.q rd, imm`：装入 32 个固定浮点值之一（见 `fpimm.rs`）。

use super::fpimm::FliImm;
use super::reg::Fpr;
use crate::mlir;

/// FLI.Q：装入四精度浮点立即数
#[mlir::op(
    "riscv.fli_q",
    format = "`[` `imm` `=` $imm `]` attr-dict `:` type($rd)",
    asmfmt = "`fli.q` $rd `,` $imm",
    mcfmt = "1111011 00001 imm:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FliQ {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FliQ>(&[
            ("fli.q fa0, -1.0", 0xF610_0553),
            ("fli.q fa0, min", 0xF610_8553),
            ("fli.q fa0, 1.52587890625e-05", 0xF611_0553),
            ("fli.q fa0, 0.3125", 0xF614_8553),
            ("fli.q fa0, 1.0", 0xF618_0553),
            ("fli.q fa0, 65536.0", 0xF61E_8553),
            ("fli.q fa0, inf", 0xF61F_0553),
            ("fli.q fa0, nan", 0xF61F_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FliQ>(&["fli.q fa0, 1", "fli.q fa0, 0.1", "fli.q fa0, 0.0", "fli.q a0, 1.0"]);
    }
}
