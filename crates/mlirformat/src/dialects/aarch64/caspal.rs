//! `aarch64.caspal`：CASPAL（成对比较并交换，LSE；两对寄存器都偶数号起、连号，只编码每对的第一个），`caspal <Xs>, <X(s+1)>, <Xt>, <X(t+1)>, [<Xn|SP>]`。
//!
//! 内联汇编整段编码（[`super::AsmBlob`]）时用，选指令不出它。

use mlircontext::ValueId;

use super::reg::{GprXSp, GprX};
use crate::mlir;

/// CASPAL（成对比较并交换，LSE；两对寄存器都偶数号起、连号，只编码每对的第一个）
#[mlir::op(
    "aarch64.caspal",
    format = "$rs `,` $rs2 `,` $rt `,` $rt2 `,` $rn attr-dict `:` type($rs) `,` type($rs2) `,` type($rt) `,` type($rt2) `,` type($rn) `->` type($old)",
    asmfmt = "`caspal` $rs `,` $rs2 `,` $rt `,` $rt2 `,` `[` $rn `]`",
    mcfmt = "010010000 1 1 {old,rs}:5 1 11111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Caspal {
    /// 比较值的第一个（偶数号）
    #[dtype(reg = GprX)]
    pub rs: ValueId,
    /// 比较值的第二个（rs + 1）
    #[dtype(reg = GprX)]
    pub rs2: ValueId,
    /// 新值的第一个（偶数号）
    #[dtype(reg = GprX)]
    pub rt: ValueId,
    /// 新值的第二个（rt + 1）
    #[dtype(reg = GprX)]
    pub rt2: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 旧值的第一个（与 rs 同一寄存器）
    #[dtype]
    pub old: GprX,
}
