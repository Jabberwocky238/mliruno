//! `aarch64.ushl_v`：USHL（向量），`ushl <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VReg};
use crate::mlir;

/// USHL（向量）：无符号移位（移位量为负时逻辑右移）
#[mlir::op(
    "aarch64.ushl_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`ushl` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 1 01110 {rd.size,rn.size,rm.size}:2 1 rm:5 01000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UshlV {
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
        check_asm_mc::<UshlV>(&[
            ("ushl v0.16b, v1.16b, v2.16b", 0x6E22_4420),
            ("ushl v1.8h, v2.8h, v3.8h", 0x6E63_4441),
            ("ushl v2.4s, v3.4s, v4.4s", 0x6EA4_4462),
            ("ushl v3.2d, v4.2d, v5.2d", 0x6EE5_4483),
        ]);
    }
}
