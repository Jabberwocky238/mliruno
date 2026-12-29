//! `x86.nop`：NOP：空操作，`nop`。
//!
//! 编码与汇编都写在宏参数里。

use crate::mlir;

/// NOP：空操作
#[mlir::op(
    "x86.nop",
    asmfmt = "nop",
    mcfmt = "90"
)]
#[derive(PartialEq)]
pub struct Nop {}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Nop>(&[
            ("nop", &[0x90]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Nop>(&["nop rax"]);
    }
}
