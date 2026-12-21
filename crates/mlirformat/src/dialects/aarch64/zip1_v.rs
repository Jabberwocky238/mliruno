//! `aarch64.zip1_v`：ZIP1（向量），`zip1 <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VReg};
use crate::mlir;

/// ZIP1（向量）：交错取两个源的低半各元素
#[mlir::op(
    "aarch64.zip1_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`zip1` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 0 01110 {rd.size,rn.size,rm.size}:2 0 rm:5 0 011 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Zip1V {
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
        check_asm_mc::<Zip1V>(&[
            ("zip1 v0.4s, v1.4s, v2.4s", 0x4E82_3820),
            ("zip1 v3.2d, v4.2d, v5.2d", 0x4EC5_3883),
            ("zip1 v6.16b, v7.16b, v8.16b", 0x4E08_38E6),
            ("zip1 v9.8h, v10.8h, v11.8h", 0x4E4B_3949),
        ]);
    }
}
