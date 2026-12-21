//! `aarch64.scvtf_v`：SCVTF（向量），`scvtf <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VRegF};
use crate::mlir;

/// SCVTF（向量）：有符号整数转浮点（同宽）
#[mlir::op(
    "aarch64.scvtf_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`scvtf` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 0 01110 0 {rd.sz,rn.sz}:1 10000 11101 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ScvtfV {
    /// 源 Vn
    #[dtype(reg = VRegF)]
    pub rn: ValueId,
    /// 结果 Vd（排列在它的类型上，各源按同一排列读）
    #[dtype]
    pub rd: VRegF,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<ScvtfV>(&[
            ("scvtf v0.4s, v1.4s", 0x4E21_D820),
            ("scvtf v2.2d, v3.2d", 0x4E61_D862),
        ]);
    }
}
