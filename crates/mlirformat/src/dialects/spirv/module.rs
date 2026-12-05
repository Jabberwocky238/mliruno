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
    custom,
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

/// `spirv.module @name? Logical GLSL450 requires #spirv.vce<..>? attributes {..} { .. }`
impl<'a> crate::Parse<'a> for ModuleOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mut dict = alloc::vec::Vec::new();
        if p.at(b'@') {
            let name = p.sym_name()?;
            dict.push(crate::op::named("sym_name", Attribute::str(&name)));
        }
        let addressing = p.ident()?;
        dict.push(crate::op::named("addressing_model", Attribute::dialect_with("spirv.addressing_model", addressing)));
        let memory = p.ident()?;
        dict.push(crate::op::named("memory_model", Attribute::dialect_with("spirv.memory_model", memory)));
        if p.eat_kw("requires") {
            dict.push(crate::op::named("vce_triple", p.attr()?));
        }
        if p.eat_kw("attributes") {
            dict.extend(p.dict()?);
        }
        let region = p.region()?;
        // (at least one block, as MLIR makes it)
        p.ensure_block(region);
        let mut op = ModuleOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, ModuleOp::state(ModuleOpParts { region, __lifetime: core::marker::PhantomData }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ModuleOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ModuleOp::parts(p.ssa(), op);
        let (Some(addressing), Some(memory)) = (self.addressing_model.case_of("spirv.addressing_model"), self.memory_model.case_of("spirv.memory_model")) else { return p.generic(op) };
        let sym_name = match &self.sym_name {
            Some(a) => match crate::op::str_of(a) {
                Some(n) => Some(n),
                None => return p.generic(op),
            },
            None => None,
        };
        let attrs = crate::op::visible(p, op, &["sym_name", "addressing_model", "memory_model", "vce_triple"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if let Some(n) = sym_name {
            p.write_char(' ')?;
            p.sym_name(n)?;
        }
        write!(p, " {addressing} {memory}")?;
        if let Some(v) = &self.vce_triple {
            write!(p, " requires {v}")?;
        }
        p.attr_dict("attributes ", &attrs, &[])?;
        p.write_char(' ')?;
        p.region(parts.region, false)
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

impl<'a> crate::SymbolOpInterface<'a> for ModuleOp<'a> {
    /// Its name may be left out
    fn is_optional_symbol<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> bool {
        true
    }
}
