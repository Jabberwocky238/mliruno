use super::*;

#[mlir::op(
    "llvm.load",
    format = "(`volatile` $volatile_^)? $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant` $invariant^)? (`invariant_group` $invariantGroup^)? (`dereferenceable` `` $dereferenceable^)? attr-dict `:` qualified(type($addr)) `->` type($res)",
    results(res)
)]
pub struct LoadOp {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub volatile_: bool,
    pub nontemporal: bool,
    pub invariant: bool,
    #[attr(name = "invariantGroup")]
    pub invariant_group: bool,
    #[attr(int = "i64", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.dereferenceable")]
    pub dereferenceable: Option<Attribute<'static>>,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub addr_ty: Type<'static>,
    pub res: Type<'static>,
}
