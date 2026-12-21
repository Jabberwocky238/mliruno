//! `aarch64.umull_8b`：UMULL（向量）：两个 8b 的低半无符号逐道相乘得 8h。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::mlir;

/// UMULL（向量）：两个 8b 的低半无符号逐道相乘得 8h
#[mlir::op(
    "aarch64.umull_8b",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umull` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 1 01110 00 1 rm:5 1100 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UmullV8b {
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
        check_asm_mc::<UmullV8b>(&[("umull v0.8h, v1.8b, v2.8b", 0x2E22C020)]);
    }
}
