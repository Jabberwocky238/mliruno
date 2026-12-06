use super::*;

#[mlir::op(
    "llvm.atomicrmw",
    format = "(`volatile` $volatile_^)? $bin_op $ptr `,` $val (`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict `:` qualified(type($ptr)) `,` type($val)",
    results(res)
)]
pub struct AtomicRMWOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(res)]
    pub val: ValueId,
    #[attr(int = "i64")]
    pub bin_op: AtomicBinOp,
    #[attr(int = "i64")]
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub volatile_: bool,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub ptr_ty: Type<'static>,
    pub res: Type<'static>,
}
