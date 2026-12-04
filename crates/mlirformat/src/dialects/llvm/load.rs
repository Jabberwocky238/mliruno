#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `load` operation is used to read from memory. A load may be marked as
/// atomic, volatile, and/or nontemporal, and takes a number of optional
/// attributes that specify aliasing information.
///
/// An atomic load only supports a limited set of pointer, integer, and
/// floating point types, and requires an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile load of a float variable.
/// %0 = llvm.load volatile %ptr : !llvm.ptr -> f32
///
/// // A nontemporal load of a float variable.
/// %0 = llvm.load %ptr {nontemporal} : !llvm.ptr -> f32
///
/// // An atomic load of an integer variable.
/// %0 = llvm.load %ptr atomic monotonic {alignment = 8 : i64}
///     : !llvm.ptr -> i64
/// ```
///
/// See the following link for more details:
/// https://llvm.org/docs/LangRef.html#load-instruction
#[mlir::op("llvm.load", format = "(`volatile` $volatile_^)? $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant` $invariant^)? (`invariant_group` $invariantGroup^)? (`dereferenceable` `` $dereferenceable^)? attr-dict `:` qualified(type($addr)) `->` type($res)", results(res), effects(custom), ods("alignment" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "volatile_" = C::Unit, "nontemporal" = C::Unit, "invariant" = C::Unit, "invariantGroup" = C::Unit, "ordering" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 4, 5, 6, 7]) }, "syncscope" = C::Str))]
pub struct LoadOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub volatile_: bool,
    pub nontemporal: bool,
    pub invariant: bool,
    #[attr(name = "invariantGroup")]
    pub invariant_group: bool,
    #[attr(int = "i64", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.dereferenceable")]
    pub dereferenceable: Option<Attribute<'a>>,
    pub access_groups: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    pub res: Type<'a>,
}
