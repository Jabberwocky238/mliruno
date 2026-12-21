//! `aarch64.add_v`：ADD（向量），`add <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VReg};
use crate::mlir;

/// ADD（向量）：整数加
#[mlir::op(
    "aarch64.add_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`add` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 0 01110 {rd.size,rn.size,rm.size}:2 1 rm:5 10000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct AddV {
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
        check_asm_mc::<AddV>(&[
            ("add v0.16b, v1.16b, v2.16b", 0x4E22_8420),
            ("add v1.8h, v2.8h, v3.8h", 0x4E63_8441),
            ("add v2.4s, v3.4s, v4.4s", 0x4EA4_8462),
            ("add v3.2d, v4.2d, v5.2d", 0x4EE5_8483),
            ("add v4.8b, v5.8b, v6.8b", 0x0E26_84A4),
        ]);
    }
}
