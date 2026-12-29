use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.atomicrmw",
    format = "(`volatile` $volatile_^)? $bin_op $ptr `,` $val (`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict `:` qualified(type($ptr)) `,` type($val)",
    traits(AllTypesMatch(val, res), StrAttr(syncscope), I64Attr(alignment))
)]
pub struct AtomicRMWOp {
    pub ptr: ValueId,
    pub val: ValueId,
    pub bin_op: AtomicBinOp,
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub volatile_: bool,
    pub access_groups: Option<Attr>,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub res: Ty,
}
