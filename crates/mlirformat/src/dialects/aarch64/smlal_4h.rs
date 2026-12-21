//! `aarch64.smlal_4h`：SMLAL（向量）：两个 4h 的低半有符号逐道乘积累加进 4s。

use mlircontext::ValueId;

use super::vreg::{V4h, V4s};
use crate::mlir;

/// SMLAL（向量）：两个 4h 的低半有符号逐道乘积累加进 4s
#[mlir::op(
    "aarch64.smlal_4h",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`smlal` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 0 01110 01 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SmlalV4h {
    /// 累加的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = V4s)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V4h)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V4h)]
    pub rm: ValueId,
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
        check_asm_mc::<SmlalV4h>(&[("smlal v0.4s, v1.4h, v2.4h", 0x0E628020)]);
    }
}
