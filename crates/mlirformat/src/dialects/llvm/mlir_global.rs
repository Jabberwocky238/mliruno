#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.global`: LLVM dialect global.
///
/// Since MLIR allows for arbitrary operations to be present at the top level,
/// global variables are defined using the `llvm.mlir.global` operation. Both
/// global constants and variables can be defined, and the value may also be
/// initialized in both cases.
///
/// There are two forms of initialization syntax. Simple constants that can be
/// represented as MLIR attributes can be given in-line:
///
/// ```mlir
/// llvm.mlir.global @variable(32.0 : f32) : f32
/// ```
///
/// This initialization and type syntax is similar to `llvm.mlir.constant` and
/// may use two types: one for MLIR attribute and another for the LLVM value.
/// These types must be compatible.
///
/// More complex constants that cannot be represented as MLIR attributes can be
/// given in an initializer region:
///
/// ```mlir
/// // This global is initialized with the equivalent of:
/// //   i32* getelementptr (i32* @g2, i32 2)
/// llvm.mlir.global constant @int_gep() : !llvm.ptr {
///   %0 = llvm.mlir.addressof @g2 : !llvm.ptr
///   %1 = llvm.mlir.constant(2 : i32) : i32
///   %2 = llvm.getelementptr %0[%1]
///      : (!llvm.ptr, i32) -> !llvm.ptr, i32
///   // The initializer region must end with `llvm.return`.
///   llvm.return %2 : !llvm.ptr
/// }
/// ```
///
/// Only one of the initializer attribute or initializer region may be provided.
///
/// `llvm.mlir.global` must appear at top-level of the enclosing module. It uses
/// an @-identifier for its value, which will be uniqued by the module with
/// respect to other @-identifiers in it.
///
/// Examples:
///
/// ```mlir
/// // Global values use @-identifiers.
/// llvm.mlir.global constant @cst(42 : i32) : i32
///
/// // Non-constant values must also be initialized.
/// llvm.mlir.global @variable(32.0 : f32) : f32
///
/// // Strings are expected to be of wrapped LLVM i8 array type and do not
/// // automatically include the trailing zero.
/// llvm.mlir.global @string("abc") : !llvm.array<3 x i8>
///
/// // For strings globals, the trailing type may be omitted.
/// llvm.mlir.global constant @no_trailing_type("foo bar")
///
/// // A complex initializer is constructed with an initializer region.
/// llvm.mlir.global constant @int_gep() : !llvm.ptr {
///   %0 = llvm.mlir.addressof @g2 : !llvm.ptr
///   %1 = llvm.mlir.constant(2 : i32) : i32
///   %2 = llvm.getelementptr %0[%1]
///      : (!llvm.ptr, i32) -> !llvm.ptr, i32
///   llvm.return %2 : !llvm.ptr
/// }
/// ```
///
/// Similarly to functions, globals have a linkage attribute. In the custom
/// syntax, this attribute is placed between `llvm.mlir.global` and the optional
/// `constant` keyword. If the attribute is omitted, `external` linkage is
/// assumed by default.
///
/// Examples:
///
/// ```mlir
/// // A constant with internal linkage will not participate in linking.
/// llvm.mlir.global internal constant @cst(42 : i32) : i32
///
/// // By default, "external" linkage is assumed and the global participates in
/// // symbol resolution at link-time.
/// llvm.mlir.global @glob(0 : f32) : f32
///
/// // Alignment is optional
/// llvm.mlir.global private constant @y(dense<1.0> : tensor<8xf32>) : !llvm.array<8 x f32>
/// ```
///
/// Like global variables in LLVM IR, globals can have an (optional)
/// alignment attribute using keyword `alignment`. The integer value of the
/// alignment must be a positive integer that is a power of 2.
///
/// Examples:
///
/// ```mlir
/// // Alignment is optional
/// llvm.mlir.global private constant @y(dense<1.0> : tensor<8xf32>) { alignment = 32 : i64 } : !llvm.array<8 x f32>
/// ```
///
/// The `target_specific_attrs` attribute provides a mechanism to preserve
/// target-specific LLVM IR attributes that are not explicitly modeled in the
/// LLVM dialect.
///
/// The attribute is an array containing either string attributes or
/// two-element array attributes of strings. The value of a standalone string
/// attribute is interpreted as the name of an LLVM IR attribute on the global.
/// A two-element array is interpreted as a key-value pair.
///
/// Example:
///
/// ```mlir
/// llvm.mlir.global external @example() {
///   target_specific_attrs = ["value-less-attr", ["int-attr", "4"], ["string-attr", "string"]]} : f64
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.mlir.global", traits(IsIsolatedFromAbove, SingleBlock, SingleBlockImplicitTerminator = ReturnOp), ods("global_type" = C::Type(None), "constant" = C::Unit, "sym_name" = C::Str, "dso_local" = C::Unit, "thread_local_" = C::Unit, "externally_initialized" = C::Unit, "alignment" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "addr_space" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }, "unnamed_addr" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }, "section" = C::Str, "comdat" = C::SymbolRef, "visibility_" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }))]
pub struct GlobalOp<'a> {
    pub global_type: Attribute<'a>,
    pub constant: bool,
    pub sym_name: Attribute<'a>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'a>,
    pub dso_local: bool,
    pub thread_local_: bool,
    pub externally_initialized: bool,
    pub value: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "0")]
    pub addr_space: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub unnamed_addr: Option<UnnamedAddr>,
    pub section: Option<Attribute<'a>>,
    pub comdat: Option<Attribute<'a>>,
    pub dbg_exprs: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "0")]
    pub visibility_: Option<Visibility>,
    pub target_specific_attrs: Option<Attribute<'a>>,
    pub initializer: RegionId,
}
