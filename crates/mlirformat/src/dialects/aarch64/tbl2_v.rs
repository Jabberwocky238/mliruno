//! `aarch64.tbl2_v`：TBL（向量，两个表寄存器），`tbl <Vd>.<T>, {<Vn>.16b, <Vn+1>.16b}, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::VBytes;
use super::vtuple::VTable2;
use crate::mlir;

/// TBL（向量）：查表（两个连号表寄存器，共 32 字节）：各字节按 `rm` 的下标取表的字节，越界（≥ 32）取 0
#[mlir::op(
    "aarch64.tbl2_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`tbl` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rm.q}:1 001110 000 rm:5 0 01 0 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Tbl2V {
    /// 表 `{Vn.16b, Vn+1.16b}`
    #[dtype(reg = VTable2)]
    pub rn: ValueId,
    /// 下标 Vm
    #[dtype(reg = VBytes)]
    pub rm: ValueId,
    /// 结果 Vd（排列在它的类型上，下标按同一排列读）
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
        check_asm_mc::<Tbl2V>(&[
            ("tbl v0.16b, {v1.16b, v2.16b}, v3.16b", 0x4E03_2020),
            ("tbl v5.8b, {v31.16b, v0.16b}, v4.8b", 0x0E04_23E5),
        ]);
    }
}
