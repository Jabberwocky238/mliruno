//! `riscv.c_nop`：C.NOP（C 扩展），`c.nop`。注册了它，C 扩展里这种形式就算启用。

use crate::mlir;

/// C.NOP：空操作，`addi x0, x0, 0`
#[mlir::op(
    "riscv.c_nop",
    format = "attr-dict",
    asmfmt = "`c.nop`",
    mcfmt = "000 0 00000 00000 01"
)]
#[derive(PartialEq)]
pub struct CNop {}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CNop>(&[("c.nop", &[0x01, 0x00])]);
    }
}
