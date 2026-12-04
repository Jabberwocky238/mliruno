#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Llvm as Rules;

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
#[mlir::op(
    "llvm.func",
    traits(
        AffineScope,
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str,
        "function_type" = C::Type(Some(TypeOf::LlvmFunction)),
        "dso_local" = C::Unit,
        "comdat" = C::SymbolRef,
        "convergent" = C::Unit,
        "personality" = C::FlatSymbolRef,
        "garbageCollector" = C::Str,
        "visibility_" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2
            ])
        },
        "arm_streaming" = C::Unit,
        "arm_locally_streaming" = C::Unit,
        "arm_streaming_compatible" = C::Unit,
        "arm_new_za" = C::Unit,
        "arm_in_za" = C::Unit,
        "arm_out_za" = C::Unit,
        "arm_inout_za" = C::Unit,
        "arm_preserves_za" = C::Unit,
        "section" = C::Str,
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
        "alignment" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "target_cpu" = C::Str,
        "tune_cpu" = C::Str,
        "reciprocal_estimates" = C::Str,
        "prefer_vector_width" = C::Str,
        "no_signed_zeros_fp_math" = C::Bool,
        "fp_contract" = C::Str,
        "instrument_function_entry" = C::Str,
        "instrument_function_exit" = C::Str,
        "no_inline" = C::Unit,
        "always_inline" = C::Unit,
        "inline_hint" = C::Unit,
        "no_unwind" = C::Unit,
        "will_return" = C::Unit,
        "noreturn" = C::Unit,
        "optimize_none" = C::Unit,
        "returns_twice" = C::Unit,
        "hot" = C::Unit,
        "cold" = C::Unit,
        "noduplicate" = C::Unit,
        "no_caller_saved_registers" = C::Unit,
        "nocallback" = C::Unit,
        "modular_format" = C::Str,
        "allocsize" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "optsize" = C::Unit,
        "minsize" = C::Unit,
        "save_reg_params" = C::Unit,
        "zero_call_used_regs" = C::Str,
        "work_group_size_hint" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "reqd_work_group_size" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "intel_reqd_sub_group_size" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "use_sample_profile" = C::Bool
    ),
    types("function_type" = Tp::Dialect("llvm.func")),
    verifier
)]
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

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for LLVMFuncOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let linkage = Rules::linkage(v.ssa(), op);
            if linkage.as_deref() == Some("common") {
                return Err("functions cannot have 'common' linkage".into());
            }
            if Rules::empty_body(v.ssa(), op) == Some(true) && !matches!(linkage.as_deref(), None | Some("external" | "extern_weak")) {
                return Err("external functions must have 'external' or 'extern_weak' linkage".into());
            }
            Ok(())
        })
    }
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
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, alignment = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {alignment = 0 : i64}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, alignment = 0 : i64, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, allocsize = array<i32: 0>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {allocsize = array<i32: 0>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, allocsize = array<i32: 0>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, always_inline = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {always_inline}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, always_inline, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_in_za = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_in_za}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_in_za, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_inout_za = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_inout_za}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_inout_za, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_locally_streaming = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_locally_streaming}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_locally_streaming, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_new_za = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_new_za}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_new_za, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_7 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_out_za = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_out_za}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_out_za, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_8 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_preserves_za = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_preserves_za}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_preserves_za, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_9 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_streaming = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_streaming}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_streaming, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_10 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arm_streaming_compatible = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {arm_streaming_compatible}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arm_streaming_compatible, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_11 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, cold = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {cold}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, cold, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_12 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, convergent = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {convergent}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, convergent, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_13 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, dso_local = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {dso_local}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, dso_local, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_14 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, fp_contract = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {fp_contract = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, fp_contract = "x", function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_15 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, garbageCollector = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {garbageCollector = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, garbageCollector = "x", linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_16 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, hot = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {hot}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, hot, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_17 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, inline_hint = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {inline_hint}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, inline_hint, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_18 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, instrument_function_entry = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {instrument_function_entry = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, instrument_function_entry = "x", linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_19 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, instrument_function_exit = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {instrument_function_exit = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, instrument_function_exit = "x", linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_20 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, intel_reqd_sub_group_size = 0 : i32}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {intel_reqd_sub_group_size = 0 : i32}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, intel_reqd_sub_group_size = 0 : i32, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_21 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, minsize = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {minsize}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, minsize, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_22 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, modular_format = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {modular_format = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, modular_format = "x", sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_23 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, no_caller_saved_registers = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {no_caller_saved_registers}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, no_caller_saved_registers, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_24 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, no_inline = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {no_inline}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, no_inline, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_25 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, no_unwind = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {no_unwind}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, no_unwind, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_26 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, nocallback = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {nocallback}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, nocallback, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_27 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, noduplicate = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {noduplicate}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, noduplicate, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_28 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, noreturn = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {noreturn}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, noreturn, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_29 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, optimize_none = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {optimize_none}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, optimize_none, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_30 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, optsize = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {optsize}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, optsize, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_31 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, personality = @f}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {personality = @f}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, personality = @f, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_32 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, prefer_vector_width = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {prefer_vector_width = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, prefer_vector_width = "x", sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_33 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, reciprocal_estimates = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {reciprocal_estimates = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, reciprocal_estimates = "x", sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_34 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, reqd_work_group_size = array<i32: 0>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {reqd_work_group_size = array<i32: 0>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, reqd_work_group_size = array<i32: 0>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_35 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, returns_twice = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {returns_twice}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, returns_twice, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_36 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, save_reg_params = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {save_reg_params}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, save_reg_params, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_37 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, section = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {section = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, section = "x", sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_38 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, target_cpu = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {target_cpu = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", target_cpu = "x", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_39 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, tune_cpu = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {tune_cpu = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", tune_cpu = "x", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_40 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, will_return = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {will_return}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, will_return}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_41 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, work_group_size_hint = array<i32: 0>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {work_group_size_hint = array<i32: 0>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, work_group_size_hint = array<i32: 0>}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_42 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, zero_call_used_regs = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {zero_call_used_regs = "x"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, zero_call_used_regs = "x"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_43 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, arg_attrs = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [], function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_44 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, default_func_attrs = {}}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {default_func_attrs = {}}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, default_func_attrs = {}, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_45 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, no_signed_zeros_fp_math = true}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {no_signed_zeros_fp_math = true}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, no_signed_zeros_fp_math = true, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_46 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, nobuiltins = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {nobuiltins = []}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, nobuiltins = [], sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_47 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, passthrough = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {passthrough = []}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, passthrough = [], sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_48 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, res_attrs = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, res_attrs = [], sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_49 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, use_sample_profile = true}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {use_sample_profile = true}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, use_sample_profile = true, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_50 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, denormal_fpenv = #llvm.denormal_fpenv<default_output_mode = ieee, default_input_mode = ieee, float_output_mode = ieee, float_input_mode = ieee>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {denormal_fpenv = #llvm.denormal_fpenv<default_output_mode = ieee, default_input_mode = ieee, float_output_mode = ieee, float_input_mode = ieee>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, denormal_fpenv = #llvm.denormal_fpenv<default_output_mode = ieee, default_input_mode = ieee, float_output_mode = ieee, float_input_mode = ieee>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_51 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, frame_pointer = #llvm.framePointerKind<all>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {frame_pointer = #llvm.framePointerKind<all>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, frame_pointer = #llvm.framePointerKind<all>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_52 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, function_entry_count = #llvm.function_entry_count<entry_count = 4242>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {function_entry_count = #llvm.function_entry_count<entry_count = 4242>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_entry_count = #llvm.function_entry_count<entry_count = 4242>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_53 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, memory_effects = #llvm.memory_effects<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {memory_effects = #llvm.memory_effects<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, memory_effects = #llvm.memory_effects<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_54 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {sym_visibility = "private"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_55 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, target_features = #llvm.target_features<["+mmx", "+sse"]>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {target_features = #llvm.target_features<["+mmx", "+sse"]>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", target_features = #llvm.target_features<["+mmx", "+sse"]>, unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_56 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, uwtable_kind = #llvm.uwtableKind<sync>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {uwtable_kind = #llvm.uwtableKind<sync>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, uwtable_kind = #llvm.uwtableKind<sync>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_57 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64, vec_type_hint = #llvm.vec_type_hint<hint = i32>}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @main() attributes {vec_type_hint = #llvm.vec_type_hint<hint = i32>}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, vec_type_hint = #llvm.vec_type_hint<hint = i32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"llvm.comdat @c {
  llvm.comdat_selector @f any
}
llvm.func @f() comdat(@c::@f) attributes {vscale_range = #llvm.vscale_range<minRange = 1, maxRange = 16>} {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.comdat @c {
    llvm.comdat_selector @f any
  }
  llvm.func @f() vscale_range(1, 16) comdat(@c::@f) {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "c"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "f"}> : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, comdat = @c::@f, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64, vscale_range = #llvm.vscale_range<minRange = 1 : i64, maxRange = 16 : i64>}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for LLVMFuncOp<'a> {}
