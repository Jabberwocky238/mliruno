//! `riscv.ecall`：ECALL：系统调用，`ecall`。

use crate::mlir;

/// ECALL：系统调用
#[mlir::op(
    "riscv.ecall",
    format = "attr-dict",
    asmfmt = "`ecall`",
    mcfmt = "00000000000000000000000001110011"
)]
#[derive(PartialEq)]
pub struct Ecall {}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ecall>(&[
            ("ecall", 0x0000_0073),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ecall>(&["ecall a0"]);
    }
}
