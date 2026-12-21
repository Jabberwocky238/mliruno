//! `aarch64.and_v`：AND（向量），`and <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VBytes};
use crate::mlir;

/// AND（向量）：按位与
#[mlir::op(
    "aarch64.and_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`and` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 0 01110 00 1 rm:5 00011 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct AndV {
    /// 源 Vn
    #[dtype(reg = VBytes)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = VBytes)]
    pub rm: ValueId,
    /// 结果 Vd（排列在它的类型上，各源按同一排列读）
    #[dtype]
    pub rd: VBytes,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<AndV>(&[
            ("and v0.16b, v1.16b, v2.16b", 0x4E22_1C20),
            ("and v3.8b, v4.8b, v5.8b", 0x0E25_1C83),
        ]);
    }
}
