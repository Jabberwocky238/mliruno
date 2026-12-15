//! `aarch64.ldaxp`：LDAXP（独占成对取数），`ldaxp <Xt1>, <Xt2>, [<Xn|SP>]`。
//!
//! 内联汇编整段编码（[`super::AsmBlob`]）时用，选指令不出它。

use mlircontext::ValueId;

use super::reg::{GprXSp, GprX};
use crate::mlir;

/// LDAXP（独占成对取数）
#[mlir::op(
    "aarch64.ldaxp",
    format = "$rn attr-dict `:` type($rn) `->` type($rt) `,` type($rt2)",
    asmfmt = "`ldaxp` $rt `,` $rt2 `,` `[` $rn `]`",
    mcfmt = "1100100001111111 1 rt2:5 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Ldaxp {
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
