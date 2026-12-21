//! `aarch64.ext_v`：EXT（向量），`ext <Vd>.<T>, <Vn>.<T>, <Vm>.<T>, #imm`。

use mlircontext::ValueId;

use super::vreg::{VBytes};
use crate::{UImm, mlir};

/// EXT（向量）：两个源拼起来后从第 `imm` 字节起取（`rn` 在低位）
#[mlir::op(
    "aarch64.ext_v",
    format = "$rn `,` $rm `[` `imm` `=` $imm `]` attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`ext` $rd `,` $rn `,` $rm `,` `#` $imm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 101110 000 rm:5 0 imm:4 0 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ExtV {
    /// 低位的源 Vn
    #[dtype(reg = VBytes)]
    pub rn: ValueId,
    /// 高位的源 Vm
    #[dtype(reg = VBytes)]
    pub rm: ValueId,
    /// 起始字节（`8b` 时须小于 8）
    pub imm: UImm<4>,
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
        check_asm_mc::<ExtV>(&[
            ("ext v0.16b, v1.16b, v2.16b, #4", 0x6E02_2020),
            ("ext v3.16b, v4.16b, v5.16b, #15", 0x6E05_7883),
            ("ext v6.8b, v7.8b, v8.8b, #3", 0x2E08_18E6),
        ]);
    }
}
