//! 上游 MLIR x86 方言的 `x86.amx.tile_zero`：AMX `tilezero`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.amx.tile_zero",
    format = "attr-dict `:` qualified(type($res))",
    traits(X86IntrinsicOp)
)]
pub struct TileZeroOp {
    pub res: Type<'static>,
}
