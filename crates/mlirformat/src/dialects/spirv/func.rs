#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;

/// `spirv.func`: Declare or define a function
///
/// This op declares or defines a SPIR-V function using one region, which
/// contains one or more blocks.
///
/// Different from the SPIR-V binary format, this op is not allowed to
/// implicitly capture global values, and all external references must use
/// function arguments or symbol references. This op itself defines a symbol
/// that is unique in the enclosing module op.
///
/// This op itself takes no operands and generates no results. Its region
/// can take zero or more arguments and return zero or one values.
///
/// From `SPV_KHR_physical_storage_buffer`:
/// If a parameter of function is
/// - a pointer (or contains a pointer) in the PhysicalStorageBuffer storage
///   class, the function parameter must be decorated with exactly one of
///   `Aliased` or `Restrict`.
/// - a pointer (or contains a pointer) and the type it points to is a pointer
///   in the PhysicalStorageBuffer storage class, the function parameter must
///   be decorated with exactly one of `AliasedPointer` or `RestrictPointer`.
///
/// <!-- End of AutoGen section -->
///
/// ```text
/// spv-function-control ::= "None" | "Inline" | "DontInline" | ...
/// spv-function-op ::= `spirv.func` function-signature
///                      spv-function-control region
/// ```
///
/// #### Example:
///
/// ```mlir
/// spirv.func @foo() -> () "None" { ... }
/// spirv.func @bar() -> () "Inline|Pure" { ... }
///
/// spirv.func @aliased_pointer(%arg0: !spirv.ptr<i32, PhysicalStorageBuffer>,
///     { spirv.decoration = #spirv.decoration<Aliased> }) -> () "None" { ... }
///
/// spirv.func @restrict_pointer(%arg0: !spirv.ptr<i32, PhysicalStorageBuffer>,
///     { spirv.decoration = #spirv.decoration<Restrict> }) -> () "None" { ... }
///
/// spirv.func @aliased_pointee(%arg0: !spirv.ptr<!spirv.ptr<i32,
///     PhysicalStorageBuffer>, Generic> { spirv.decoration =
///     #spirv.decoration<AliasedPointer> }) -> () "None" { ... }
///
/// spirv.func @restrict_pointee(%arg0: !spirv.ptr<!spirv.ptr<i32,
///     PhysicalStorageBuffer>, Generic> { spirv.decoration =
///     #spirv.decoration<RestrictPointer> }) -> () "None" { ... }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.func",
    custom,
    traits(
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_name" = C::Str,
        "function_control" = C::Dialect("spirv.function_control")
    ),
    types("function_type" = Tp::Function),
    verifier
)]
pub struct FuncOp<'a> {
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub sym_name: Attribute<'a>,
    #[attr(dialect = "spirv.function_control")]
    pub function_control: Attribute<'a>,
    #[attr(dialect = "spirv.linkage_attributes")]
    pub linkage_attributes: Option<Attribute<'a>>,
    pub body: RegionId,
}

impl<'a> crate::VerifyOp<'a> for FuncOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::in_module(v)?;
            Ok(())
        })?;
        cx.check(|v, op| {
            let Some(ft) = Rules::function_type(v.ssa(), op) else { return Ok(()) };
            if ft.results.len() > 1 {
                return Err("cannot have more than one result".into());
            }
            if let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first())
                && let Some(b) = ir.blocks(*r).first()
                && ir.args(*b).len() != ft.inputs.len()
            {
                return Err(alloc::format!("entry block must have {} arguments to match function signature", ft.inputs.len()));
            }
            Ok(())
        })
    }
}

/// What `spirv.func` writes after its signature: its function control, `"None"`
struct Control;

impl<'a> crate::op::FuncExtra<'a> for Control {
    fn read<O: crate::Registry<'a>>(&mut self, p: &mut crate::Parser<'a, '_, O>) -> crate::R<alloc::vec::Vec<crate::NamedAttr<'a>>> {
        let control = p.string()?;
        Ok(alloc::vec![crate::op::named("function_control", Attribute::dialect_with("spirv.function_control", control))])
    }
}

/// `spirv.func @f(%a: t) -> r "None" attributes {..} { .. }`
impl<'a> crate::Parse<'a> for FuncOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        crate::op::parse_func_as::<FuncOp<'a>, O>(p, None, &[], &mut Control, false)
    }
}

impl<'a> crate::Print<'a> for FuncOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let Some(control) = self.function_control.case_of("spirv.function_control").map(alloc::string::String::from) else { return p.generic(op) };
        crate::op::print_func_as(self, op, p, None, &[], &["function_control"], |p| write!(p, " \"{control}\""), false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"spirv.func @f32_to_tf32(%arg0 : f32) "None" {
  %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @f32_to_tf32(%arg0: f32) "None" {
    %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_tf32"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"spirv.func @f32_to_bf16(%arg0 : f32) "None" {
  %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @f32_to_bf16(%arg0: f32) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_bf16"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.ConvertFToBF16"(%arg0) : (f32) -> i16
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"spirv.func @bf16_to_f32(%arg0 : i16) "None" {
  %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @bf16_to_f32(%arg0: i16) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16) -> (), sym_name = "bf16_to_f32"}> ({
  ^bb0(%arg0: i16):
    %0 = "spirv.INTEL.ConvertBF16ToF"(%arg0) : (i16) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify func_reject_verify_3 {
            input: r#"spirv.func @cannot_have_more_than_one_result(%arg: i32) -> (i32, i32) "None"
"#,
            error: r#"'spirv.func' op cannot have more than one result"#,
        }
        reject_verify func_reject_verify_4 {
            input: r#"spirv.func @f(f32) "None" {
  %c0 = arith.constant 0 : index
  spirv.Return
}
"#,
            error: r#"'spirv.func' op entry block must have 1 arguments to match function signature"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_tf32", res_attrs = []}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  spirv.func @f32_to_tf32(%arg0: f32) "None" {
    %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), res_attrs = [], sym_name = "f32_to_tf32"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_tf32", linkage_attributes = #spirv.linkage_attributes<linkage_name = "outside.func", linkage_type = <Import>>}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  spirv.func @f32_to_tf32(%arg0: f32) "None" attributes {linkage_attributes = #spirv.linkage_attributes<linkage_name = "outside.func", linkage_type = <Import>>} {
    %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), linkage_attributes = #spirv.linkage_attributes<linkage_name = "outside.func", linkage_type = <Import>>, sym_name = "f32_to_tf32"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant6_hand_cover_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @f(%a: !spirv.ptr<f32, Function> {spirv.decoration = #spirv.decoration<RelaxedPrecision>}) "None" {
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @f(%arg0: !spirv.ptr<f32, Function> {spirv.decoration = #spirv.decoration<RelaxedPrecision>}) "None" {
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{arg_attrs = [{spirv.decoration = #spirv.decoration<RelaxedPrecision>}], function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, Function>) -> (), sym_name = "f"}> ({
    ^bb0(%arg0: !spirv.ptr<f32, Function>):
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for FuncOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for FuncOp<'a> {}
