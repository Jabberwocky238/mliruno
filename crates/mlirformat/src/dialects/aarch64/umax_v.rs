//! `aarch64.umax_v`：UMAX（向量），`umax <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VReg};
use crate::mlir;

/// UMAX（向量）：无符号最大（无 `d`）
#[mlir::op(
    "aarch64.umax_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umax` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 1 01110 {rd.size,rn.size,rm.size}:2 1 rm:5 01100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UmaxV {
    /// 源 Vn
    #[dtype(reg = VReg)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = VReg)]
    pub rm: ValueId,
    /// 结果 Vd（排列在它的类型上，各源按同一排列读）
    #[dtype]
    pub rd: VReg,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<UmaxV>(&[
            ("umax v0.16b, v1.16b, v2.16b", 0x6E22_6420),
            ("umax v1.8h, v2.8h, v3.8h", 0x6E63_6441),
            ("umax v2.4s, v3.4s, v4.4s", 0x6EA4_6462),
        ]);
    }
}
