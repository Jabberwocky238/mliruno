//! `x86.int3`：INT3：断点，`int3`。
//!
//! 编码与汇编都写在宏参数里。

use super::sdm::{Args, Decoded, SdmOp};
use crate::{McCursor, ParseError, PrintError, SsaCfg, mlir};

/// INT3：断点
#[mlir::op(
    "x86.int3",
    generic_only,
    asmfmt = "`int3`",
    mcfmt = "CC",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Int3 {}

impl<'a> SdmOp<'a> for Int3 {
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
        check_asm_mc::<Int3>(&[
            ("int3", &[0xCC]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Int3>(&["int3 rax"]);
    }
}
