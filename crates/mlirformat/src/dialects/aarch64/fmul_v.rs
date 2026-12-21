//! `aarch64.fmul_v`：FMUL（向量），`fmul <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VRegF};
use crate::mlir;

/// FMUL（向量）：浮点乘
#[mlir::op(
    "aarch64.fmul_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fmul` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 1 01110 0 {rd.sz,rn.sz,rm.sz}:1 1 rm:5 11011 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmulV {
    /// 源 Vn
    #[dtype(reg = VRegF)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = VRegF)]
    pub rm: ValueId,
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
        check_asm_mc::<FmulV>(&[
            ("fmul v0.4s, v1.4s, v2.4s", 0x6E22_DC20),
            ("fmul v3.2d, v4.2d, v5.2d", 0x6E65_DC83),
            ("fmul v6.2s, v7.2s, v8.2s", 0x2E28_DCE6),
        ]);
    }
}
