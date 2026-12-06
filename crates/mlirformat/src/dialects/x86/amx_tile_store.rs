//! 上游 MLIR x86 方言的 `x86.amx.tile_store`：AMX `tilestored`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.amx.tile_store",
    format = "$base `[` $indices `]` `,` $val (`,` $stride^)? attr-dict `:` type($base) `,` qualified(type($val))",
    traits(AttrSizedOperandSegments, X86IntrinsicOp)
)]
pub struct TileStoreOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub val: ValueId,
    #[dtype(is = index)]
    pub stride: Option<ValueId>,
}
