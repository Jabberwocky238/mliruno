//! `aarch64.saddw2_8h`：SADDW2（向量）：8h 的高半有符号逐道加宽后加到 4s。

use mlircontext::ValueId;

use super::vreg::{V4s, V8h};
use crate::mlir;

/// SADDW2（向量）：8h 的高半有符号逐道加宽后加到 4s
#[mlir::op(
    "aarch64.saddw2_8h",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`saddw2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 0 01110 01 1 rm:5 0001 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Saddw2V8h {
    /// 源 Vn（宽的一边）
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 源 Vm（8h 的高半，有符号加宽）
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
        check_asm_mc::<Saddw2V8h>(&[("saddw2 v0.4s, v1.4s, v2.8h", 0x4E621020)]);
    }
}
