//! 上游 MLIR x86 方言的 `x86.amx.tile_muli`：AMX `tdpbssd` / `tdpbsud` / `tdpbusd` / `tdpbuud`（`zext` 标出无符号一侧）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.amx.tile_muli",
    format = "$lhs (`zext` $isZextLhs^)? `,` $rhs (`zext` $isZextRhs^)? `,` $acc attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs)) `,` qualified(type($acc))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(acc, res))
)]
pub struct TileMulIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: ValueId,
    #[name = "isZextLhs"]
    pub is_zext_lhs: bool,
    #[name = "isZextRhs"]
    pub is_zext_rhs: bool,
    pub res: Type<'static>,
}
