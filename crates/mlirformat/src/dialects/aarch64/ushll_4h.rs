//! `aarch64.ushll_4h`：USHLL（移位 0，即 `uxtl`）：低半的四个 u16 零扩展成 u32。

use mlircontext::ValueId;

use super::vreg::{V4h, V4s};
use crate::mlir;

/// 低半的四个 u16 零扩展成 u32
#[mlir::op(
    "aarch64.ushll_4h",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`ushll` $rd `,` $rn `,` `#0`",
    mcfmt = "0 0 1 011110 0010 000 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UshllV4h {
    /// 源 Vn
    #[dtype(reg = V4h)]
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
        check_asm_mc::<UshllV4h>(&[("ushll v0.4s, v1.4h, #0", 0x2F10A420)]);
    }
}
