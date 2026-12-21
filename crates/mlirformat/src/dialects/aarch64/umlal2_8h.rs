//! `aarch64.umlal2_8h`：UMLAL2（向量）：两个 8h 的高半无符号逐道乘积累加进 4s。

use mlircontext::ValueId;

use super::vreg::{V4s, V8h};
use crate::mlir;

/// UMLAL2（向量）：两个 8h 的高半无符号逐道乘积累加进 4s
#[mlir::op(
    "aarch64.umlal2_8h",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umlal2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 1 01110 01 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Umlal2V8h {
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
        check_asm_mc::<Umlal2V8h>(&[("umlal2 v0.4s, v1.8h, v2.8h", 0x6E628020)]);
    }
}
