//! `aarch64.smlal2_8h`：SMLAL2（向量）：两个 8h 的高半有符号逐道乘积累加进 4s。

use mlircontext::ValueId;

use super::vreg::{V4s, V8h};
use crate::mlir;

/// SMLAL2（向量）：两个 8h 的高半有符号逐道乘积累加进 4s
#[mlir::op(
    "aarch64.smlal2_8h",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`smlal2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 0 01110 01 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Smlal2V8h {
    /// 累加的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = V4s)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V8h)]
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
        check_asm_mc::<Smlal2V8h>(&[("smlal2 v0.4s, v1.8h, v2.8h", 0x4E628020)]);
    }
}
