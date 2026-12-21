//! `x86.ud2`：UD2：未定义指令（陷阱），`ud2`。
//!
//! 编码与汇编都写在宏参数里。

use super::sdm::{Args, Decoded, SdmOp};
use crate::{McCursor, ParseError, PrintError, SsaCfg, mlir};

/// UD2：未定义指令（陷阱）
#[mlir::op(
    "x86.ud2",
    generic_only,
    asmfmt = "`ud2`",
    mcfmt = "0F 0B",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Ud2 {}

impl<'a> SdmOp<'a> for Ud2 {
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
        check_asm_mc::<Ud2>(&[
            ("ud2", &[0x0F, 0x0B]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ud2>(&["ud2 rax"]);
    }
}
