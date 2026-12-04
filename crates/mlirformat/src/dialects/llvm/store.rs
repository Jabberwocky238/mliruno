#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `store` operation is used to write to memory. A store may be marked as
/// atomic, volatile, and/or nontemporal, and takes a number of optional
/// attributes that specify aliasing information.
///
/// An atomic store only supports a limited set of pointer, integer, and
/// floating point types, and requires an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile store of a float variable.
/// llvm.store volatile %val, %ptr : f32, !llvm.ptr
///
/// // A nontemporal store of a float variable.
/// llvm.store %val, %ptr {nontemporal} : f32, !llvm.ptr
///
/// // An atomic store of an integer variable.
/// llvm.store %val, %ptr atomic monotonic {alignment = 8 : i64}
///     : i64, !llvm.ptr
/// ```
///
/// See the following link for more details:
/// https://llvm.org/docs/LangRef.html#store-instruction
#[mlir::op("llvm.store", format = "(`volatile` $volatile_^)? $value `,` $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant_group` $invariantGroup^)? attr-dict `:` type($value) `,` qualified(type($addr))", effects(custom), ods("alignment" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "volatile_" = C::Unit, "nontemporal" = C::Unit, "invariantGroup" = C::Unit, "ordering" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 4, 5, 6, 7]) }, "syncscope" = C::Str))]
pub struct StoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub volatile_: bool,
    pub nontemporal: bool,
    #[attr(name = "invariantGroup")]
    pub invariant_group: bool,
    #[attr(int = "i64", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    pub access_groups: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    pub addr_ty: Type<'a>,
}
