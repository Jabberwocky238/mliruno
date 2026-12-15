//! `aarch64.stlxp`：STLXP（独占成对存数；状态 0 为成功），`stlxp <Ws>, <Xt1>, <Xt2>, [<Xn|SP>]`。
//!
//! 内联汇编整段编码（[`super::AsmBlob`]）时用，选指令不出它。

use mlircontext::ValueId;

use super::reg::{Gpr, GprXSp, GprX};
use crate::mlir;

/// STLXP（独占成对存数；状态 0 为成功）
#[mlir::op(
    "aarch64.stlxp",
    format = "$rt `,` $rt2 `,` $rn attr-dict `:` type($rt) `,` type($rt2) `,` type($rn) `->` type($rs)",
    asmfmt = "`stlxp` $rs `,` $rt `,` $rt2 `,` `[` $rn `]`",
    mcfmt = "11001000001 rs:5 1 rt2:5 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Stlxp {
    /// 存的第一个（低地址）
    #[dtype(reg = GprX)]
    pub rt: ValueId,
    /// 存的第二个
    #[dtype(reg = GprX)]
    pub rt2: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 状态（w 寄存器）
    #[dtype]
    pub rs: Gpr,
}
