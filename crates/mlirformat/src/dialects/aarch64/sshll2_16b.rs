//! `aarch64.sshll2_16b`：SSHLL2（移位 0，即 `sxtl2`）：高半的八个 i8 符号扩展成 i16。

use mlircontext::ValueId;

use super::vreg::{V16b, V8h};
use crate::mlir;

/// 高半的八个 i8 符号扩展成 i16
#[mlir::op(
    "aarch64.sshll2_16b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshll2` $rd `,` $rn `,` `#0`",
    mcfmt = "0 1 0 011110 0001 000 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sshll2V16b {
    /// 源 Vn
    #[dtype(reg = V16b)]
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
        check_asm_mc::<Sshll2V16b>(&[("sshll2 v0.8h, v1.16b, #0", 0x4F08A420)]);
    }
}
