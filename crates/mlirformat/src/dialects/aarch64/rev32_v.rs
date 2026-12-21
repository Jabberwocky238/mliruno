//! `aarch64.rev32_v`：REV32（向量），`rev32 <Vd>.<T>, <Vn>.<T>`：每 32 位一组里字节倒序。

use mlircontext::ValueId;

use super::vreg::VBytes;
use crate::mlir;

/// REV32：每 32 位一组里字节倒序（`bswap` 的 32 位道）
#[mlir::op(
    "aarch64.rev32_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`rev32` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 1 01110 00 10000 00000 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rev32V {
    /// 源 Vn
    #[dtype(reg = VBytes)]
    pub rn: ValueId,
    /// 结果 Vd（排列在它的类型上，源按同一排列读）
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
        check_asm_mc::<Rev32V>(&[
            ("rev32 v0.16b, v1.16b", 0x6E20_0820),
            ("rev32 v2.8b, v3.8b", 0x2E20_0862),
        ]);
    }
}
