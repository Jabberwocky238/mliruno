//! `aarch64.ushll_2s`：USHLL（移位 0，即 `uxtl`）：u32 道零扩展成 u64。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// 把 低半的两个 u32 零扩展成两个 u64
#[mlir::op(
    "aarch64.ushll_2s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`ushll` $rd `,` $rn `,` `#0`",
    mcfmt = "0 0 1 011110 0100 000 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UshllV2s {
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
        check_asm_mc::<UshllV2s>(&[("ushll v0.2d, v1.2s, #0", 0x2F20A420)]);
    }
}
