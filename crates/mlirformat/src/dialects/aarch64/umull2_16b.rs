//! `aarch64.umull2_16b`：UMULL2（向量）：两个 16b 的高半无符号逐道相乘得 8h。

use mlircontext::ValueId;

use super::vreg::{V16b, V8h};
use crate::mlir;

/// UMULL2（向量）：两个 16b 的高半无符号逐道相乘得 8h
#[mlir::op(
    "aarch64.umull2_16b",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umull2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 1 01110 00 1 rm:5 1100 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Umull2V16b {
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
        check_asm_mc::<Umull2V16b>(&[("umull2 v0.8h, v1.16b, v2.16b", 0x6E22C020)]);
    }
}
