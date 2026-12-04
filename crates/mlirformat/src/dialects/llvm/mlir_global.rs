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
#[mlir::op(
    "llvm.mlir.global",
    traits(
        IsIsolatedFromAbove,
        SingleBlock,
        SingleBlockImplicitTerminator = ReturnOp
    ),
    ods(
        "global_type" = C::Type(None),
        "constant" = C::Unit,
        "sym_name" = C::Str,
        "dso_local" = C::Unit,
        "thread_local_" = C::Unit,
        "externally_initialized" = C::Unit,
        "alignment" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "addr_space" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        },
        "unnamed_addr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2
            ])
        },
        "section" = C::Str,
        "comdat" = C::SymbolRef,
        "visibility_" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2
            ])
        }
    ),
    verifier
)]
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

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for GlobalOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, _| {
            if let Some(p) = v.parents().last()
                && !v.opt().traits(&p.name).is_some_and(|t| t.set.symbol_table)
            {
                return Err("symbol's parent must have the SymbolTable trait".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_global_accept_0 {
            input: r#"llvm.mlir.global internal @test(dense<-0.000000e+00> : tensor<1xf32>) {addr_space = 0 : i32} : !llvm.array<1 x f32>
"#,
            custom: r#"module {
  llvm.mlir.global internal @test(dense<-0.000000e+00> : tensor<1xf32>) {addr_space = 0 : i32} : !llvm.array<1 x f32>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_accept_1 {
            input: r#"llvm.mlir.global common @big_(dense<0> : vector<4294967296xi8>) {addr_space = 0 : i32} : !llvm.array<4294967296 x i8>
"#,
            custom: r#"module {
  llvm.mlir.global common @big_(dense<0> : vector<4294967296xi8>) {addr_space = 0 : i32} : !llvm.array<4294967296 x i8>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<4294967296 x i8>, linkage = #llvm.linkage<common>, sym_name = "big_", unnamed_addr = 0 : i64, value = dense<0> : vector<4294967296xi8>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_accept_2 {
            input: r#"llvm.mlir.global external @fp() : !llvm.ptr

llvm.func @addr_dce(%x : !llvm.ptr) {
  %0 = llvm.mlir.addressof @fp : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.global external @fp() {addr_space = 0 : i32} : !llvm.ptr
  llvm.func @addr_dce(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.addressof @fp : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "fp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "addr_dce", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.addressof"() <{global_name = @fp}> : () -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_parse mlir_global_reject_parse_3 {
            input: r#""llvm.mlir.global"() ({}) {sym_name = "foo", global_type = i64, value = 42 : i64, addr_space = -1 : i32, linkage = #llvm.linkage<private>} : () -> ()
"#,
            error: r#"'llvm.mlir.global' op attribute 'addr_space' failed to satisfy constraint: 32-bit signless integer attribute whose value is non-negative"#,
        }
        reject_parse mlir_global_reject_parse_4 {
            input: r#""llvm.mlir.global"() ({}) {sym_name = "foo", global_type = i64, value = 42 : i64, addr_space = 1.0 : f32, linkage = #llvm.linkage<private>} : () -> ()
"#,
            error: r#"'llvm.mlir.global' op attribute 'addr_space' failed to satisfy constraint: 32-bit signless integer attribute whose value is non-negative"#,
        }
        reject_verify mlir_global_reject_verify_5 {
            input: r#"llvm.mlir.global internal constant @constant(37.0) : !llvm.label
"#,
            error: r#"'llvm.mlir.global' op expects type to be a valid element type for an LLVM global"#,
        }
        reject_verify mlir_global_reject_verify_6 {
            input: r#"func.func @foo() {
  llvm.mlir.global internal @bar(42) : i32

  return
}
"#,
            error: r#"'llvm.mlir.global' op symbol's parent must have the SymbolTable trait"#,
        }
        accept mlir_global_cover_0 {
            input: r#"// Alignment is optional
llvm.mlir.global private constant @y(dense<1.0> : tensor<8xf32>) { alignment = 32 : i64 } : !llvm.array<8 x f32>
"#,
            custom: r#"module {
  llvm.mlir.global private constant @y(dense<1.000000e+00> : tensor<8xf32>) {addr_space = 0 : i32, alignment = 32 : i64} : !llvm.array<8 x f32>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, alignment = 32 : i64, constant, global_type = !llvm.array<8 x f32>, linkage = #llvm.linkage<private>, sym_name = "y", unnamed_addr = 0 : i64, value = dense<1.000000e+00> : tensor<8xf32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_cover_1 {
            input: r#"llvm.mlir.global external @example() {
  target_specific_attrs = ["value-less-attr", ["int-attr", "4"], ["string-attr", "string"]]} : f64
"#,
            custom: r#"module {
  llvm.mlir.global external @example() {addr_space = 0 : i32, target_specific_attrs = ["value-less-attr", ["int-attr", "4"], ["string-attr", "string"]]} : f64
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = f64, linkage = #llvm.linkage<external>, sym_name = "example", target_specific_attrs = ["value-less-attr", ["int-attr", "4"], ["string-attr", "string"]], unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_cover_2 {
            input: r#"llvm.mlir.global private @g1(0 : i32) {dso_local} : i32
"#,
            custom: r#"module {
  llvm.mlir.global private @g1(0 : i32) {addr_space = 0 : i32, dso_local} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, dso_local, global_type = i32, linkage = #llvm.linkage<private>, sym_name = "g1", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64, externally_initialized = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.mlir.global internal @test(dense<-0.000000e+00> : tensor<1xf32>) {addr_space = 0 : i32, externally_initialized} : !llvm.array<1 x f32>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, externally_initialized, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64, section = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.mlir.global internal @test(dense<-0.000000e+00> : tensor<1xf32>) {addr_space = 0 : i32, section = "x"} : !llvm.array<1 x f32>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, section = "x", sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64, thread_local_ = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.mlir.global internal thread_local @test(dense<-0.000000e+00> : tensor<1xf32>) {addr_space = 0 : i32} : !llvm.array<1 x f32>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", thread_local_, unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64, dbg_exprs = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.mlir.global internal @test(dense<-0.000000e+00> : tensor<1xf32>) {addr_space = 0 : i32, dbg_exprs = []} : !llvm.array<1 x f32>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, dbg_exprs = [], global_type = !llvm.array<1 x f32>, linkage = #llvm.linkage<internal>, sym_name = "test", unnamed_addr = 0 : i64, value = dense<-0.000000e+00> : tensor<1xf32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_variant_hand_cover_0 {
            input: r#"llvm.comdat @c {
  llvm.comdat_selector @g any
}
llvm.mlir.global external @g(0 : i32) comdat(@c::@g) : i32
"#,
            custom: r#"module {
  llvm.comdat @c {
    llvm.comdat_selector @g any
  }
  llvm.mlir.global external @g(0 : i32) comdat(@c::@g) {addr_space = 0 : i32} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "c"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "g"}> : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @c::@g, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "g", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for GlobalOp<'a> {}
