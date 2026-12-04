#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `store` operation is used to write to memory. A store may be marked as
/// atomic, volatile, and/or nontemporal.
///
/// An atomic store only supports a limited set of value types, and requires
/// an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile store of a float variable.
/// ptr.store volatile %val, %ptr : f32, !ptr.ptr
///
/// // A nontemporal store of a float variable.
/// ptr.store %val, %ptr nontemporal : f32, !ptr.ptr
///
/// // An atomic store of an integer variable.
/// ptr.store %val, %ptr atomic monotonic alignment = 8: i64, !ptr.ptr
/// ```
///
/// See the following link for more details on the meaning of `alignment`,
/// `volatile_`, `nontemporal`, `invariant_group`, `ordering`, and `syncscope`:
/// https://llvm.org/docs/LangRef.html#store-instruction
#[mlir::op("ptr.store", format = "(`volatile` $volatile_^)? $value `,` $ptr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? oilist( `nontemporal` $nontemporal | `invariant_group` $invariantGroup | `alignment` `=` $alignment ) attr-dict `:` type($value) `,` qualified(type($ptr))", effects(custom), ods("volatile_" = C::Unit, "nontemporal" = C::Unit, "invariantGroup" = C::Unit, "syncscope" = C::Str))]
pub struct StoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(unit_prop)]
    pub volatile_: bool,
    #[attr(unit_prop)]
    pub nontemporal: bool,
    #[attr(name = "invariantGroup", unit_prop)]
    pub invariant_group: bool,
    #[attr(int = "i32", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
}
