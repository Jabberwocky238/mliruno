//! `aarch64.fneg_v`：FNEG（向量），`fneg <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VRegF};
use crate::mlir;

/// FNEG（向量）：浮点取负
#[mlir::op(
    "aarch64.fneg_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fneg` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 1 01110 1 {rd.sz,rn.sz}:1 10000 01111 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FnegV {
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
        check_asm_mc::<FnegV>(&[
            ("fneg v0.4s, v1.4s", 0x6EA0_F820),
            ("fneg v2.2d, v3.2d", 0x6EE0_F862),
        ]);
    }
}
