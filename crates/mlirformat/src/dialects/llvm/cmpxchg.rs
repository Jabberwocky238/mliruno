use super::*;

#[mlir::op(
    "llvm.cmpxchg",
    format = "(`weak` $weak^)? (`volatile` $volatile_^)? $ptr `,` $cmp `,` $val (`syncscope` `(` $syncscope^ `)`)? $success_ordering $failure_ordering attr-dict `:` qualified(type($ptr)) `,` type($val)",
    results(res)
)]
pub struct AtomicCmpXchgOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(cmp_ty)]
    pub cmp: ValueId,
    #[slot(cmp_ty)]
    pub val: ValueId,
    #[attr(int = "i64")]
    pub success_ordering: AtomicOrdering,
    #[attr(int = "i64")]
    pub failure_ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub weak: bool,
    pub volatile_: bool,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub ptr_ty: Type<'static>,
    pub cmp_ty: Type<'static>,
    #[dtype(pair = cmp_ty)]
    pub res: Type<'static>,
}
