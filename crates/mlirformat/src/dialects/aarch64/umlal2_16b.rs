//! `aarch64.umlal2_16b`：UMLAL2（向量）：两个 16b 的高半无符号逐道乘积累加进 8h。

use mlircontext::ValueId;

use super::vreg::{V16b, V8h};
use crate::mlir;

/// UMLAL2（向量）：两个 16b 的高半无符号逐道乘积累加进 8h
#[mlir::op(
    "aarch64.umlal2_16b",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umlal2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 1 01110 00 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Umlal2V16b {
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
        check_asm_mc::<Umlal2V16b>(&[("umlal2 v0.8h, v1.16b, v2.16b", 0x6E228020)]);
    }
}
