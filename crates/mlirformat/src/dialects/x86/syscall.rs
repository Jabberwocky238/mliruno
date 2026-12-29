//! `x86.syscall`：SYSCALL：系统调用，`syscall`。
//!
//! 编码与汇编都写在宏参数里。

use crate::mlir;

/// SYSCALL：系统调用
#[mlir::op(
    "x86.syscall",
    asmfmt = "syscall",
    mcfmt = "0F 05"
)]
#[derive(PartialEq)]
pub struct Syscall {}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Syscall>(&[
            ("syscall", &[0x0F, 0x05]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Syscall>(&["syscall rax"]);
    }
}
