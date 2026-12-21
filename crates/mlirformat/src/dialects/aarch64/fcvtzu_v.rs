//! `aarch64.fcvtzu_v`：FCVTZU（向量），`fcvtzu <Vd>.<T>, <Vn>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VRegF};
use crate::mlir;

/// FCVTZU（向量）：浮点转无符号整数（向零舍入，同宽）
#[mlir::op(
    "aarch64.fcvtzu_v",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fcvtzu` $rd `,` $rn",
    mcfmt = "0 {rd.q,rn.q}:1 1 01110 1 {rd.sz,rn.sz}:1 10000 11011 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtzuV {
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
        check_asm_mc::<FcvtzuV>(&[
            ("fcvtzu v0.4s, v1.4s", 0x6EA1_B820),
            ("fcvtzu v2.2d, v3.2d", 0x6EE1_B862),
        ]);
    }
}
