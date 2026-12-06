use super::*;

#[mlir::op(
    "llvm.store",
    format = "(`volatile` $volatile_^)? $value `,` $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant_group` $invariantGroup^)? attr-dict `:` type($value) `,` qualified(type($addr))"
)]
pub struct StoreOp {
    pub value: ValueId,
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub volatile_: bool,
    pub nontemporal: bool,
    #[name = "invariantGroup"]
    #[attr]
    pub invariant_group: bool,
    #[attr(int = "i64", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'static>>,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
