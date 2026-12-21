//! `x86.hlt`：HLT：停机，`hlt`。
//!
//! 编码与汇编都写在宏参数里。

use super::sdm::{Args, Decoded, SdmOp};
use crate::{McCursor, ParseError, PrintError, SsaCfg, mlir};

/// HLT：停机
#[mlir::op(
    "x86.hlt",
    generic_only,
    asmfmt = "`hlt`",
    mcfmt = "F4",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Hlt {}

impl<'a> SdmOp<'a> for Hlt {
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
        check_asm_mc::<Hlt>(&[
            ("hlt", &[0xF4]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Hlt>(&["hlt rax"]);
    }
}
