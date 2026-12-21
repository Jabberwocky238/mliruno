//! `aarch64.saddw_8b`：SADDW（向量）：8b 的低半有符号逐道加宽后加到 8h。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::mlir;

/// SADDW（向量）：8b 的低半有符号逐道加宽后加到 8h
#[mlir::op(
    "aarch64.saddw_8b",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`saddw` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 0 01110 00 1 rm:5 0001 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SaddwV8b {
    /// 源 Vn（宽的一边）
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 源 Vm（8b 的低半，有符号加宽）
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
        check_asm_mc::<SaddwV8b>(&[("saddw v0.8h, v1.8h, v2.8b", 0x0E221020)]);
    }
}
