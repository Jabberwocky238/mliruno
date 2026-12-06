//! 上游 MLIR x86 方言的 `x86.amx.tile_load`：AMX `tileloadd`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.amx.tile_load",
    format = "$base `[` $indices `]` (`,` $stride^)? attr-dict `:` type($base) `into` qualified(type($res))",
    traits(AttrSizedOperandSegments, X86IntrinsicOp)
)]
pub struct TileLoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(is = index)]
    pub stride: Option<ValueId>,
    pub res: Type<'static>,
}
