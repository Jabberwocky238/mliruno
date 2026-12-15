//! `aarch64.stilp`：STILP（成对存数，释放语义，RCPC3），`stilp <Xt1>, <Xt2>, [<Xn|SP>]`。
//!
//! 内联汇编整段编码（[`super::AsmBlob`]）时用，选指令不出它。

use mlircontext::ValueId;

use super::reg::{GprXSp, GprX};
use crate::mlir;

/// STILP（成对存数，释放语义，RCPC3）
#[mlir::op(
    "aarch64.stilp",
    format = "$rt `,` $rt2 `,` $rn attr-dict `:` type($rt) `,` type($rt2) `,` type($rn)",
    asmfmt = "`stilp` $rt `,` $rt2 `,` `[` $rn `]`",
    mcfmt = "11011001000 rt2:5 000110 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Stilp {
    /// 存的第一个（低地址）
    #[dtype(reg = GprX)]
    pub rt: ValueId,
    /// 存的第二个
    #[dtype(reg = GprX)]
    pub rt2: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
}
