//! `aarch64.sshll2_8h`：SSHLL2（移位 0，即 `sxtl2`）：高半的四个 i16 符号扩展成 i32。

use mlircontext::ValueId;

use super::vreg::{V4s, V8h};
use crate::mlir;

/// 高半的四个 i16 符号扩展成 i32
#[mlir::op(
    "aarch64.sshll2_8h",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshll2` $rd `,` $rn `,` `#0`",
    mcfmt = "0 1 0 011110 0010 000 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sshll2V8h {
    /// 源 Vn
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V4s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sshll2V8h>(&[("sshll2 v0.4s, v1.8h, #0", 0x4F10A420)]);
    }
}
