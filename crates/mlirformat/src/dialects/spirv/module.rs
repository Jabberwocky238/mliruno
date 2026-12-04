#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.module`: The top-level op that defines a SPIR-V module
///
/// This op defines a SPIR-V module using a MLIR region. The region contains
/// one block. Module-level operations, including functions definitions,
/// are all placed in this block.
///
/// Using an op with a region to define a SPIR-V module enables "embedding"
/// SPIR-V modules in other dialects in a clean manner: this op guarantees
/// the validity and serializability of a SPIR-V module and thus serves as
/// a clear-cut boundary.
///
/// This op takes no operands and generates no results. This op should not
/// implicitly capture values from the enclosing environment.
///
/// This op has only one region, which only contains one block. The block
/// has no terminator.
///
/// <!-- End of AutoGen section -->
///
/// ```text
/// addressing-model ::= `Logical` | `Physical32` | `Physical64` | ...
/// memory-model ::= `Simple` | `GLSL450` | `OpenCL` | `Vulkan` | ...
/// spv-module-op ::= `spirv.module` addressing-model memory-model
///                   (requires  spirv-vce-attribute)?
///                   (`attributes` attribute-dict)?
///                   region
/// ```
///
/// #### Example:
///
/// ```mlir
/// spirv.module Logical GLSL450  {}
///
/// spirv.module Logical Vulkan
///     requires #spirv.vce<v1.0, [Shader], [SPV_KHR_vulkan_memory_model]>
///     attributes { some_additional_attr = ... } {
///   spirv.func @do_nothing() -> () {
///     spirv.Return
///   }
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.module",
    traits(
        IsIsolatedFromAbove,
        NoRegionArguments,
        NoTerminator,
        SingleBlock,
        SymbolTable
    ),
    ods(
        "addressing_model" = C::DialectCases(
            "spirv.addressing_model",
            Pick::OneOf(&[
                "Logical",
                "Physical32",
                "Physical64",
                "PhysicalStorageBuffer64"
            ])
        ),
        "memory_model" = C::DialectCases(
            "spirv.memory_model",
            Pick::OneOf(&[
                "Simple",
                "GLSL450",
                "OpenCL",
                "Vulkan"
            ])
        ),
        "sym_name" = C::Str
    ),
    verifier
)]
pub struct ModuleOp<'a> {
    #[attr(dialect = "spirv.addressing_model")]
    pub addressing_model: Attribute<'a>,
    #[attr(dialect = "spirv.memory_model")]
    pub memory_model: Attribute<'a>,
    pub vce_triple: Option<Attribute<'a>>,
    pub sym_name: Option<Attribute<'a>>,
    pub region: RegionId,
}

impl<'a> crate::VerifyOp<'a> for ModuleOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first())
                && ir.blocks(*r).len() > 1
            {
                return Err("expects region #0 to have 0 or 1 blocks".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept module_accept_0 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept module_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.5, [Shader, Linkage], []> {
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.5, [Shader, Linkage], []> {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.5, [Shader, Linkage], []>}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept module_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.6, [Shader, Linkage], []> {
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.6, [Shader, Linkage], []> {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.6, [Shader, Linkage], []>}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify module_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
^first:
  spirv.Return
^second:
  spirv.Return
}
"#,
            error: r#"'spirv.module' op expects region #0 to have 0 or 1 blocks"#,
        }
        accept module_cover_0 {
            input: r#"spirv.module Logical GLSL450 {}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept module_cover_1 {
            input: r#"spirv.module @foo Logical GLSL450 {}
"#,
            custom: r#"module {
  spirv.module @foo Logical GLSL450 {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, sym_name = "foo"}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
