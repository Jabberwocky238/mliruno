#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.global`: declare or define a global memref variable
///
/// The `memref.global` operation declares or defines a named global memref
/// variable. The backing memory for the variable is allocated statically and is
/// described by the type of the variable (which should be a statically shaped
/// memref type). The operation is a declaration if no `initial_value` is
/// specified, else it is a definition. The `initial_value` can either be a unit
/// attribute to represent a definition of an uninitialized global variable, or
/// an elements attribute to represent the definition of a global variable with
/// an initial value. The global variable can also be marked constant using the
/// `constant` unit attribute. Writing to such constant global variables is
/// undefined.
///
/// The global variable can be accessed by using the `memref.get_global` to
/// retrieve the memref for the global variable. Note that the memref
/// for such global variable itself is immutable (i.e., memref.get_global for a
/// given global variable will always return the same memref descriptor).
///
/// Example:
///
/// ```mlir
/// // Private variable with an initial value.
/// memref.global "private" @x : memref<2xf32> = dense<[0.0, 2.0]>
///
/// // Private variable with an initial value and an alignment (power of 2).
/// memref.global "private" @x : memref<2xf32> = dense<[0.0, 2.0]> {alignment = 64}
///
/// // Declaration of an external variable.
/// memref.global "private" @y : memref<4xi32>
///
/// // Uninitialized externally visible variable.
/// memref.global @z : memref<3xf16> = uninitialized
///
/// // Externally visible constant variable.
/// memref.global constant @c : memref<2xi32> = dense<[1, 4]>
/// ```
#[mlir::op("memref.global", format = "($sym_visibility^)? (`constant` $constant^)? $sym_name `:` custom<GlobalMemrefOpTypeAndInitialValue>($type, $initial_value) attr-dict", ods("sym_name" = C::Str, "sym_visibility" = C::Str, "constant" = C::Unit))]
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
    pub constant: bool,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
}
