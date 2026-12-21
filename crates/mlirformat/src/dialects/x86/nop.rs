//! `x86.nop`：NOP：空操作，`nop`。
//!
//! 编码与汇编都写在宏参数里。

use super::sdm::{Args, Decoded, SdmOp};
use crate::{McCursor, ParseError, PrintError, SsaCfg, mlir};

/// NOP：空操作
#[mlir::op(
    "x86.nop",
    generic_only,
    asmfmt = "`nop`",
    mcfmt = "90",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Nop {}

impl<'a> SdmOp<'a> for Nop {
    fn sdm_args(&self, _: &SsaCfg<'_>) -> Result<Args, PrintError> {
        Ok(Args::default())
    }

    fn from_sdm(_: Decoded, _: &mut SsaCfg<'a>, _: &mut McCursor<'_>) -> Result<Self, ParseError> {
        Ok(Self::default())
    }
}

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
