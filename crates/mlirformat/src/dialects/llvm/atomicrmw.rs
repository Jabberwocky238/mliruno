#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.atomicrmw", format = "(`volatile` $volatile_^)? $bin_op $ptr `,` $val (`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict `:` qualified(type($ptr)) `,` type($val)", results(res), ods("bin_op" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22]) }, "ordering" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 4, 5, 6, 7]) }, "syncscope" = C::Str, "alignment" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "volatile_" = C::Unit))]
pub struct AtomicRMWOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(res)]
    pub val: ValueId,
    #[attr(int = "i64")]
    pub bin_op: AtomicBinOp,
    #[attr(int = "i64")]
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub volatile_: bool,
    pub access_groups: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}
