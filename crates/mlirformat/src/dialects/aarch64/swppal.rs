//! `aarch64.swppal`：SWPPAL（成对交换 128 位，LSE128），`swppal <Xt1>, <Xt2>, [<Xn|SP>]`。
//!
//! 内联汇编整段编码（[`super::AsmBlob`]）时用，选指令不出它。

use mlircontext::ValueId;

use super::reg::{GprXSp, GprX};
use crate::mlir;

/// SWPPAL（成对交换 128 位，LSE128）
#[mlir::op(
    "aarch64.swppal",
    format = "$rt `,` $rt2 `,` $rn attr-dict `:` type($rt) `,` type($rt2) `,` type($rn) `->` type($old) `,` type($old2)",
    asmfmt = "`swppal` $rt `,` $rt2 `,` `[` $rn `]`",
    mcfmt = "00011001 1 1 1 {old2,rt2}:5 100000 rn:5 {old,rt}:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Swppal {
    /// 写入的低 64 位
    #[dtype(reg = GprX)]
    pub rt: ValueId,
    /// 写入的高 64 位
    #[dtype(reg = GprX)]
    pub rt2: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 旧值低 64 位（与 rt 同一寄存器）
    #[dtype]
    pub old: GprX,
    /// 旧值高 64 位（与 rt2 同一寄存器）
    #[dtype]
    pub old2: GprX,
}
