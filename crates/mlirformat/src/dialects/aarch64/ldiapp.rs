//! `aarch64.ldiapp`：LDIAPP（成对取数，获取语义，RCPC3），`ldiapp <Xt1>, <Xt2>, [<Xn|SP>]`。
//!
//! 内联汇编整段编码（[`super::AsmBlob`]）时用，选指令不出它。

use mlircontext::ValueId;

use super::reg::{GprXSp, GprX};
use crate::mlir;

/// LDIAPP（成对取数，获取语义，RCPC3）
#[mlir::op(
    "aarch64.ldiapp",
    format = "$rn attr-dict `:` type($rn) `->` type($rt) `,` type($rt2)",
    asmfmt = "`ldiapp` $rt `,` $rt2 `,` `[` $rn `]`",
    mcfmt = "11011001010 rt2:5 000110 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Ldiapp {
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 取到的第一个（低地址）
    #[dtype]
    pub rt: GprX,
    /// 取到的第二个
    #[dtype]
    pub rt2: GprX,
}
