//! `x86.ud2`：UD2：未定义指令（陷阱），`ud2`。
//!
//! 编码与汇编都写在宏参数里。

use crate::mlir;

/// UD2：未定义指令（陷阱）
#[mlir::op(
    "x86.ud2",
    asmfmt = "ud2",
    mcfmt = "0F 0B"
)]
#[derive(PartialEq)]
pub struct Ud2 {}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ud2>(&[
            ("ud2", &[0x0F, 0x0B]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ud2>(&["ud2 rax"]);
    }
}
