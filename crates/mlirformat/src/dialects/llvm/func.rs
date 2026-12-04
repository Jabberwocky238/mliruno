#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.func`: LLVM dialect function.
///
/// MLIR functions are defined by an operation that is not built into the IR
/// itself. The LLVM dialect provides an `llvm.func` operation to define
/// functions compatible with LLVM IR. These functions have LLVM dialect
/// function type but use MLIR syntax to express it. They are required to have
/// exactly one result type. LLVM function operation is intended to capture
/// additional properties of LLVM functions, such as linkage and calling
/// convention, that may be modeled differently by the built-in MLIR function.
///
/// ```mlir
/// // The type of @bar is !llvm<"i64 (i64)">
/// llvm.func @bar(%arg0: i64) -> i64 {
///   llvm.return %arg0 : i64
/// }
///
/// // Type type of @foo is !llvm<"void (i64)">
/// // !llvm.void type is omitted
/// llvm.func @foo(%arg0: i64) {
///   llvm.return
/// }
///
/// // A function with `internal` linkage.
/// llvm.func internal @internal_func() {
///   llvm.return
/// }
/// ```
///
/// The `function_entry_count` attribute models function-level `!prof`
/// entry-count metadata. It stores the entry count, whether the count is real
/// or synthetic, and any trailing import GUID operands in a single
/// `#llvm.function_entry_count` attribute.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.func", traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "sym_visibility" = C::Str, "function_type" = C::Type(Some(TypeOf::LlvmFunction)), "dso_local" = C::Unit, "comdat" = C::SymbolRef, "convergent" = C::Unit, "personality" = C::FlatSymbolRef, "garbageCollector" = C::Str, "visibility_" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }, "arm_streaming" = C::Unit, "arm_locally_streaming" = C::Unit, "arm_streaming_compatible" = C::Unit, "arm_new_za" = C::Unit, "arm_in_za" = C::Unit, "arm_out_za" = C::Unit, "arm_inout_za" = C::Unit, "arm_preserves_za" = C::Unit, "section" = C::Str, "unnamed_addr" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }, "alignment" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "target_cpu" = C::Str, "tune_cpu" = C::Str, "reciprocal_estimates" = C::Str, "prefer_vector_width" = C::Str, "no_signed_zeros_fp_math" = C::Bool, "fp_contract" = C::Str, "instrument_function_entry" = C::Str, "instrument_function_exit" = C::Str, "no_inline" = C::Unit, "always_inline" = C::Unit, "inline_hint" = C::Unit, "no_unwind" = C::Unit, "will_return" = C::Unit, "noreturn" = C::Unit, "optimize_none" = C::Unit, "returns_twice" = C::Unit, "hot" = C::Unit, "cold" = C::Unit, "noduplicate" = C::Unit, "no_caller_saved_registers" = C::Unit, "nocallback" = C::Unit, "modular_format" = C::Str, "allocsize" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "optsize" = C::Unit, "minsize" = C::Unit, "save_reg_params" = C::Unit, "zero_call_used_regs" = C::Str, "work_group_size_hint" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "reqd_work_group_size" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "intel_reqd_sub_group_size" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "use_sample_profile" = C::Bool))]
pub struct LLVMFuncOp<'a> {
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub function_type: Attribute<'a>,
    #[attr(dialect = "llvm.linkage", default = "<external>")]
    pub linkage: Option<Attribute<'a>>,
    pub dso_local: bool,
    #[attr(name = "CConv", dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'a>>,
    pub comdat: Option<Attribute<'a>>,
    pub convergent: bool,
    pub personality: Option<Attribute<'a>>,
    #[attr(name = "garbageCollector")]
    pub garbage_collector: Option<Attribute<'a>>,
    pub passthrough: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.function_entry_count")]
    pub function_entry_count: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "0")]
    pub visibility_: Option<Visibility>,
    pub arm_streaming: bool,
    pub arm_locally_streaming: bool,
    pub arm_streaming_compatible: bool,
    pub arm_new_za: bool,
    pub arm_in_za: bool,
    pub arm_out_za: bool,
    pub arm_inout_za: bool,
    pub arm_preserves_za: bool,
    pub section: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.vscale_range")]
    pub vscale_range: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.framePointerKind")]
    pub frame_pointer: Option<Attribute<'a>>,
    pub target_cpu: Option<Attribute<'a>>,
    pub tune_cpu: Option<Attribute<'a>>,
    pub reciprocal_estimates: Option<Attribute<'a>>,
    pub prefer_vector_width: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.target_features")]
    pub target_features: Option<Attribute<'a>>,
    pub no_signed_zeros_fp_math: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.denormal_fpenv")]
    pub denormal_fpenv: Option<Attribute<'a>>,
    pub fp_contract: Option<Attribute<'a>>,
    pub instrument_function_entry: Option<Attribute<'a>>,
    pub instrument_function_exit: Option<Attribute<'a>>,
    pub no_inline: bool,
    pub always_inline: bool,
    pub inline_hint: bool,
    pub no_unwind: bool,
    pub will_return: bool,
    pub noreturn: bool,
    pub optimize_none: bool,
    pub returns_twice: bool,
    pub hot: bool,
    pub cold: bool,
    pub noduplicate: bool,
    pub no_caller_saved_registers: bool,
    pub nocallback: bool,
    pub modular_format: Option<Attribute<'a>>,
    pub nobuiltins: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub allocsize: Option<Attribute<'a>>,
    pub optsize: bool,
    pub minsize: bool,
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attribute<'a>>,
    pub default_func_attrs: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.vec_type_hint")]
    pub vec_type_hint: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub work_group_size_hint: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub reqd_work_group_size: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub intel_reqd_sub_group_size: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.uwtableKind")]
    pub uwtable_kind: Option<Attribute<'a>>,
    pub use_sample_profile: Option<Attribute<'a>>,
    pub body: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"llvm.func @main()
"#,
            custom: r#"module {
  llvm.func @main()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"llvm.func @foo() {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo() {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"llvm.func @llvm_func(!llvm.ptr, i64)
"#,
            custom: r#"module {
  llvm.func @llvm_func(!llvm.ptr, i64)
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "llvm_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_parse func_reject_parse_3 {
            input: r#"module {
  "llvm.func"() ({}) {sym_name = "non_llvm_type", function_type = i64} : () -> ()
}
"#,
            error: r#"'llvm.func' op attribute 'function_type' failed to satisfy constraint: type attribute of LLVM function type"#,
        }
        reject_parse func_reject_parse_4 {
            input: r#"module {
  "llvm.func"() ({}) {sym_name = "non_function_type", function_type = i64} : () -> ()
}
"#,
            error: r#"'llvm.func' op attribute 'function_type' failed to satisfy constraint: type attribute of LLVM function type"#,
        }
        reject_verify func_reject_verify_5 {
            input: r#"module {
  llvm.func common @common_linkage_func()
}
"#,
            error: r#"'llvm.func' op functions cannot have 'common' linkage"#,
        }
        reject_verify func_reject_verify_6 {
            input: r#"module {
  llvm.func internal @internal_external_func()
}
"#,
            error: r#"'llvm.func' op external functions must have 'external' or 'extern_weak' linkage"#,
        }
    }
}
