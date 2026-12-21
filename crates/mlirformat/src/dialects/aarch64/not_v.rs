//! `aarch64.not_v`：MVN（向量），`mvn <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VBytes};
use crate::mlir;

/// MVN（向量）：按位取反（NOT，别名 MVN）
#[mlir::op(
    "aarch64.not_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`mvn` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 1 01110 00 10000 00101 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct NotV {
    /// 源 Vn
    #[dtype(reg = VBytes)]
    pub rn: ValueId,
    /// 结果 Vd（排列在它的类型上，各源按同一排列读）
    #[dtype]
    pub rd: VBytes,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<NotV>(&[
            ("mvn v0.16b, v1.16b", 0x6E20_5820),
            ("mvn v2.8b, v3.8b", 0x2E20_5862),
        ]);
    }
}
