//! `aarch64.umlal_8b`：UMLAL（向量）：两个 8b 的低半无符号逐道乘积累加进 8h。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::mlir;

/// UMLAL（向量）：两个 8b 的低半无符号逐道乘积累加进 8h
#[mlir::op(
    "aarch64.umlal_8b",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umlal` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 1 01110 00 1 rm:5 1000 00 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UmlalV8b {
    /// 累加的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = V8h)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = V8b)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V8b)]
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
        check_asm_mc::<UmlalV8b>(&[("umlal v0.8h, v1.8b, v2.8b", 0x2E228020)]);
    }
}
