//! `aarch64.ldar`：LDAR（取数，获取语义，64 位），`ldar <Xt>, [<Xn|SP>]`。
//!
//! acquire / seq_cst 的读，以及内联汇编整段编码（[`super::AsmBlob`]）时用。

use mlircontext::ValueId;

use super::reg::{GprXSp, GprX};
use crate::mlir;

/// LDAR（取数，获取语义，64 位）
#[mlir::op(
    "aarch64.ldar",
    format = "$rn attr-dict `:` type($rn) `->` type($rt)",
    asmfmt = "`ldar` $rt `,` `[` $rn `]`",
    mcfmt = "1100100011011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Ldar {
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 取到的值
    #[dtype]
    pub rt: GprX,
}
