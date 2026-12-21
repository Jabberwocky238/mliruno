//! `aarch64.sshll_2s`：SSHLL（移位 0，即 `sxtl`）：低半的两个 i32 符号扩展成 i64。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// 低半的两个 i32 符号扩展成 i64
#[mlir::op(
    "aarch64.sshll_2s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshll` $rd `,` $rn `,` `#0`",
    mcfmt = "0 0 0 011110 0100 000 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SshllV2s {
    /// 源 Vn
    #[dtype(reg = V2s)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V2d,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SshllV2s>(&[("sshll v0.2d, v1.2s, #0", 0x0F20A420)]);
    }
}
