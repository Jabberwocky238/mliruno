//! 上游 MLIR x86 方言的 `x86.amx.tile_mulf`：AMX `tdpbf16ps` / `tdpfp16ps` / `tdpbf8ps` …。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.amx.tile_mulf",
    format = "$lhs `,` $rhs `,` $acc attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs)) `,` qualified(type($acc))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(acc, res))
)]
pub struct TileMulFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: ValueId,
    pub res: Type<'static>,
}
