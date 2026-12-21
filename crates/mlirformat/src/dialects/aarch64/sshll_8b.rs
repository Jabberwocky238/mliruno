//! `aarch64.sshll_8b`：SSHLL（移位 0，即 `sxtl`）：低半的八个 i8 符号扩展成 i16。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::mlir;

/// 低半的八个 i8 符号扩展成 i16
#[mlir::op(
    "aarch64.sshll_8b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshll` $rd `,` $rn `,` `#0`",
    mcfmt = "0 0 0 011110 0001 000 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SshllV8b {
    /// 源 Vn
    #[dtype(reg = V8b)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V8h,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SshllV8b>(&[("sshll v0.8h, v1.8b, #0", 0x0F08A420)]);
    }
}
