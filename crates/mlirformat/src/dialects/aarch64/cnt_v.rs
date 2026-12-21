//! `aarch64.cnt_v`：CNT（向量），`cnt <Vd>.<T>, <Vn>.<T>`：每个字节里 1 的个数。

use mlircontext::ValueId;

use super::vreg::VBytes;
use crate::mlir;

/// CNT：按字节数 1 的个数
#[mlir::op(
    "aarch64.cnt_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`cnt` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 0 01110 00 10000 00101 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CntV {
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
        check_asm_mc::<CntV>(&[
            ("cnt v0.16b, v1.16b", 0x4E20_5820),
            ("cnt v2.8b, v3.8b", 0x0E20_5862),
        ]);
    }
}
