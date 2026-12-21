//! `aarch64.fsqrt_v`：FSQRT（向量），`fsqrt <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VRegF};
use crate::mlir;

/// FSQRT（向量）：浮点平方根
#[mlir::op(
    "aarch64.fsqrt_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fsqrt` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 1 01110 1 {rd.sz,rn.sz}:1 10000 11111 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FsqrtV {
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
        check_asm_mc::<FsqrtV>(&[
            ("fsqrt v0.4s, v1.4s", 0x6EA1_F820),
            ("fsqrt v2.2d, v3.2d", 0x6EE1_F862),
        ]);
    }
}
