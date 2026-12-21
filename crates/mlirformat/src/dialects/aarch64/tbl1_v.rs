//! `aarch64.tbl1_v`：TBL（向量），`tbl <Vd>.<T>, {<Vn>.16b}, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VBytes, VTable};
use crate::mlir;

/// TBL（向量）：查表（一个表寄存器）：各字节按 `rm` 的下标取 `rn` 的字节，越界取 0
#[mlir::op(
    "aarch64.tbl1_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`tbl` $rd `,` `{` $rn `}` `,` $rm",
    mcfmt = "0 {rd.q,rm.q}:1 001110 000 rm:5 0 00 0 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Tbl1V {
    /// 表 Vn（按 `16b` 读）
    #[dtype(reg = VTable)]
    pub rn: ValueId,
    /// 下标 Vm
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
        check_asm_mc::<Tbl1V>(&[
            ("tbl v0.16b, {v1.16b}, v2.16b", 0x4E02_0020),
            ("tbl v3.8b, {v4.16b}, v5.8b", 0x0E05_0083),
        ]);
    }
}
