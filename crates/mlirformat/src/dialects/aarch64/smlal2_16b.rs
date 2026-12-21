//! `aarch64.smlal2_16b`：SMLAL2（向量）：两个 16b 的高半有符号逐道乘积累加进 8h。

use mlircontext::ValueId;

use super::vreg::{V16b, V8h};
use crate::mlir;

/// SMLAL2（向量）：两个 16b 的高半有符号逐道乘积累加进 8h
#[mlir::op(
    "aarch64.smlal2_16b",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`smlal2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 0 01110 00 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Smlal2V16b {
    /// 累加的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = V8h)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V16b)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V16b)]
    pub rm: ValueId,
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
        check_asm_mc::<Smlal2V16b>(&[("smlal2 v0.8h, v1.16b, v2.16b", 0x4E228020)]);
    }
}
