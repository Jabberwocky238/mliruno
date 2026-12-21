//! `aarch64.br`：BR，`br <Xn>`。

use mlircontext::ValueId;

use super::reg::GprX;
use crate::mlir;

/// BR
#[mlir::op(
    "aarch64.br",
    format = "$rn attr-dict `:` type($rn)",
    asmfmt = "`br` $rn",
    mcfmt = "1101011 0 0 00 11111 000000 rn:5 00000",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Br {
    /// 跳转地址
    #[dtype(reg = GprX)]
    pub rn: ValueId,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Br>(&[("br x3", 0xD61F_0060), ("br x30", 0xD61F_03C0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Br>(&["br w3", "br"]);
    }
}
