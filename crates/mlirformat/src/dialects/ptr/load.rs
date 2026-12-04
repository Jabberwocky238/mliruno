#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `load` operation is used to read from memory. A load may be marked as
/// atomic, volatile, and/or nontemporal.
///
/// An atomic load only supports a limited set of value types, and requires
/// an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile load of a float variable.
/// %0 = ptr.load volatile %ptr : !ptr.ptr -> f32
///
/// // A nontemporal load of a float variable.
/// %0 = ptr.load %ptr nontemporal : !ptr.ptr -> f32
///
/// // An atomic load of an integer variable.
/// %0 = ptr.load %ptr atomic monotonic alignment = 8 : !ptr.ptr -> i64
/// ```
///
/// See the following link for more details on the meaning of `alignment`,
/// `volatile_`, `nontemporal`, `invariant`, `invariant_group`, `ordering`,
/// and `syncscope`:
/// https://llvm.org/docs/LangRef.html#load-instruction
#[mlir::op("ptr.load", format = "(`volatile` $volatile_^)? $ptr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? oilist( `nontemporal` $nontemporal | `invariant` $invariant | `invariant_group` $invariantGroup | `alignment` `=` $alignment ) attr-dict `:` qualified(type($ptr)) `->` type($value)", results(value), effects(custom), ods("volatile_" = C::Unit, "nontemporal" = C::Unit, "invariant" = C::Unit, "invariantGroup" = C::Unit, "syncscope" = C::Str))]
pub struct LoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(unit_prop)]
    pub volatile_: bool,
    #[attr(unit_prop)]
    pub nontemporal: bool,
    #[attr(unit_prop)]
    pub invariant: bool,
    #[attr(name = "invariantGroup", unit_prop)]
    pub invariant_group: bool,
    #[attr(int = "i32", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
    pub value: Type<'a>,
}
