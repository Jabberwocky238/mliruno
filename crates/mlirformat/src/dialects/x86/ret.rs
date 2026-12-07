//! `x86.ret`：RET：返回，终结 op。
//!
//! 编码与汇编都写在宏参数里。

use super::sdm::{Args, Decoded, SdmOp};
use crate::{McCursor, ParseError, PrintError, SsaCfg, mlir};

/// RET：返回
#[mlir::op(
    "x86.ret",
    generic_only,
    asmfmt = "`ret`",
    mcfmt = "C3",
    op_en = "ZO",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Ret {}

impl<'a> SdmOp<'a> for Ret {
    fn sdm_args(&self, _: &SsaCfg<'_>) -> Result<Args, PrintError> {
        Ok(Args::default())
    }

    fn from_sdm(_: Decoded, _: &mut SsaCfg<'a>, _: &mut McCursor<'_>) -> Result<Self, ParseError> {
        Ok(Self::default())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ret>(&[
            ("ret", &[0xC3]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ret>(&["ret 8"]);
    }
}
