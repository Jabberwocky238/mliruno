//! `aarch64.smlal_2s`：SMLAL（向量）：两个 2s 的低半有符号逐道乘积累加进 2d。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// SMLAL（向量）：两个 2s 的低半有符号逐道乘积累加进 2d
#[mlir::op(
    "aarch64.smlal_2s",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`smlal` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 0 01110 10 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SmlalV2s {
    /// 累加的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = V2d)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V2s)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V2s)]
    pub rm: ValueId,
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
        check_asm_mc::<SmlalV2s>(&[("smlal v0.2d, v1.2s, v2.2s", 0x0EA28020)]);
    }
}
