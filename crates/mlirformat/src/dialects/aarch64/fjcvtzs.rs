//! `aarch64.fjcvtzs`：FJCVTZS（JavaScript 的 ToInt32，FEAT_JSCVT），`fjcvtzs <Wd>, <Dn>`：向零取整后模 2^32，NaN、无穷为 0。
//! 同时写 NZCV：Z 表示转换没有丢东西，其余为 0。

use mlircontext::ValueId;

use super::reg::{FprD, GprW, Nzcv};
use crate::mlir;

/// FJCVTZS
#[mlir::op(
    "aarch64.fjcvtzs",
    format = "$rn attr-dict `:` type($rn) `->` type($rd) `,` type($nzcv)",
    asmfmt = "`fjcvtzs` $rd `,` $rn",
    mcfmt = "0 0 0 11110 01 1 11 110 000000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fjcvtzs {
    /// 源 Dn
    #[dtype(reg = FprD)]
    pub rn: ValueId,
    /// 结果 Wd
    #[dtype]
    pub rd: GprW,
    /// 条件标志结果
    #[dtype]
    pub nzcv: Nzcv,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+jsconv -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fjcvtzs>(&[("fjcvtzs w0, d0", 0x1E7E_0000), ("fjcvtzs w3, d17", 0x1E7E_0223)]);
    }
}
