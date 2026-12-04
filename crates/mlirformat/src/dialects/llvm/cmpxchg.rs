#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.cmpxchg", format = "(`weak` $weak^)? (`volatile` $volatile_^)? $ptr `,` $cmp `,` $val (`syncscope` `(` $syncscope^ `)`)? $success_ordering $failure_ordering attr-dict `:` qualified(type($ptr)) `,` type($val)", results(res))]
pub struct AtomicCmpXchgOp<'a> {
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
    pub syncscope: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub weak: bool,
    pub volatile_: bool,
    pub access_groups: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    pub ptr_ty: Type<'a>,
    pub cmp_ty: Type<'a>,
    #[dtype(pair = cmp_ty)]
    pub res: Type<'a>,
}
