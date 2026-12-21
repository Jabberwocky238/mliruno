//! `aarch64.umull_4h`：UMULL（向量）：两个 4h 的低半无符号逐道相乘得 4s。

use mlircontext::ValueId;

use super::vreg::{V4h, V4s};
use crate::mlir;

/// UMULL（向量）：两个 4h 的低半无符号逐道相乘得 4s
#[mlir::op(
    "aarch64.umull_4h",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umull` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 1 01110 01 1 rm:5 1100 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UmullV4h {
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
        check_asm_mc::<UmullV4h>(&[("umull v0.4s, v1.4h, v2.4h", 0x2E62C020)]);
    }
}
