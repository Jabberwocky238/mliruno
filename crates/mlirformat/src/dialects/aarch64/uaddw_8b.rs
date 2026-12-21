//! `aarch64.uaddw_8b`：UADDW（向量）：8b 的低半无符号逐道加宽后加到 8h。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::mlir;

/// UADDW（向量）：8b 的低半无符号逐道加宽后加到 8h
#[mlir::op(
    "aarch64.uaddw_8b",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`uaddw` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 1 01110 00 1 rm:5 0001 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UaddwV8b {
    /// 源 Vn（宽的一边）
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 源 Vm（8b 的低半，无符号加宽）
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
        check_asm_mc::<UaddwV8b>(&[("uaddw v0.8h, v1.8h, v2.8b", 0x2E221020)]);
    }
}
