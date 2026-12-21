//! `aarch64.fcvtzs_v`：FCVTZS（向量），`fcvtzs <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VRegF};
use crate::mlir;

/// FCVTZS（向量）：浮点转有符号整数（向零舍入，同宽）
#[mlir::op(
    "aarch64.fcvtzs_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fcvtzs` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 0 01110 1 {rd.sz,rn.sz}:1 10000 11011 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtzsV {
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
        check_asm_mc::<FcvtzsV>(&[
            ("fcvtzs v0.4s, v1.4s", 0x4EA1_B820),
            ("fcvtzs v2.2d, v3.2d", 0x4EE1_B862),
        ]);
    }
}
