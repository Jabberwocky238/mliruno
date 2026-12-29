//! `riscv.c_ebreak`：C.EBREAK（C 扩展），`c.ebreak`。注册了它，C 扩展里这种形式就算启用。

use crate::mlir;

/// C.EBREAK：断点，`ebreak`
#[mlir::op(
    "riscv.c_ebreak",
    format = "attr-dict",
    asmfmt = "`c.ebreak`",
    mcfmt = "100 1 00000 00000 10"
)]
#[derive(PartialEq)]
pub struct CEbreak {}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CEbreak>(&[("c.ebreak", &[0x02, 0x90])]);
    }
}
