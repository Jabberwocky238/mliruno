use super::*;

#[mlir::op(
    "llvm.load",
    format = "(`volatile` $volatile_^)? $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant` $invariant^)? (`invariant_group` $invariantGroup^)? (`dereferenceable` `` $dereferenceable^)? attr-dict `:` qualified(type($addr)) `->` type($res)",
    traits(Reads(addr, res), Ordered(volatile_, ordering), AliasScopes(alias_scopes, noalias_scopes), LLVM_AnyPointer(addr), AnyTypeOf<LLVM_LoadableType>(res), AtomicLoad(res, ordering, alignment, syncscope), I64Attr(alignment), StrAttr(syncscope))
)]
pub struct LoadOp {
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub volatile_: bool,
    pub nontemporal: bool,
    pub invariant: bool,
    #[name = "invariantGroup"]
    pub invariant_group: bool,
    #[attr(default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.dereferenceable")]
    pub dereferenceable: Option<Attribute<'static>>,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
