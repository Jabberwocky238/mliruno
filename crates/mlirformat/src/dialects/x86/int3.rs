//! `x86.int3`：INT3：断点，`int3`。
//!
//! 编码与汇编都写在宏参数里。

use crate::mlir;

/// INT3：断点
#[mlir::op(
    "x86.int3",
    asmfmt = "int3",
    mcfmt = "CC"
)]
#[derive(PartialEq)]
pub struct Int3 {}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Int3>(&[
            ("int3", &[0xCC]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Int3>(&["int3 rax"]);
    }
}
