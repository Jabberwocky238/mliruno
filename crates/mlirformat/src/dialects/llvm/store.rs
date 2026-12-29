use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.store",
    format = "(`volatile` $volatile_^)? $value `,` $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant_group` $invariantGroup^)? attr-dict `:` type($value) `,` qualified(type($addr))",
    traits(Writes(addr, value), Ordered(volatile_, ordering), AliasScopes(alias_scopes, noalias_scopes), AnyTypeOf<LLVM_LoadableType>(value), LLVM_AnyPointer(addr), AtomicStore(value, ordering, alignment, syncscope), I64Attr(alignment), StrAttr(syncscope))
)]
pub struct StoreOp {
    pub value: ValueId,
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub volatile_: bool,
    pub nontemporal: bool,
    #[name = "invariantGroup"]
    pub invariant_group: bool,
    #[attr(default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attr>,
    pub access_groups: Option<Attr>,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
}
