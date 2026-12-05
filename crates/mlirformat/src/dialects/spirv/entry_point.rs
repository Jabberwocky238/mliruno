#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.EntryPoint "GLCompute" @fn, @var1, @var2`
#[mlir::op(
    "spirv.EntryPoint",
    verifier,
    custom,
    ods(
        "execution_model" = C::DialectCases(
            "spirv.execution_model",
            Pick::OneOf(&[
                "Vertex",
                "TessellationControl",
                "TessellationEvaluation",
                "Geometry",
                "Fragment",
                "GLCompute",
                "Kernel",
                "RayGenerationKHR",
                "IntersectionKHR",
                "AnyHitKHR",
                "ClosestHitKHR",
                "MissKHR",
                "CallableKHR",
                "TaskEXT",
                "MeshEXT"
            ])
        ),
        "fn" = C::FlatSymbolRef
    )
)]
pub struct EntryPointOp<'a> {
    #[attr(dialect = "spirv.execution_model")]
    pub execution_model: Attribute<'a>,
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

impl<'a> crate::Print<'a> for EntryPointOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = EntryPointOp::parts(p.ssa(), op);
        let (Some(model), Attribute::Array(vars)) = (case_in(&self.execution_model, "spirv.execution_model"), &self.interface) else { return p.generic(op) };
        if !p.attributes(op).is_empty() {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {} {}", Attribute::str(model), self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::Sep(vars, ", "))?;
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for EntryPointOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let model = p.string()?;
        let fn_ = p.attr()?;
        let mut vars = Vec::new();
        while p.eat(",") {
            vars.push(p.attr()?);
        }
        let execution_model = Attribute::dialect_with("spirv.execution_model", model);
        let (__execution_model, __fn_, __interface, __attrs, __loc,) = (execution_model, fn_, Attribute::Array(vars), Vec::new(), p.opt_loc()?,);
        let op = EntryPointOp { execution_model: __execution_model, fn_: __fn_, interface: __interface, ..Default::default() };
        let state = EntryPointOp::state(EntryPointOpParts { __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for EntryPointOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::in_module(v)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept entrypoint_accept_0 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
  spirv.func @foo() -> () "Inline" {
     spirv.Return
  }
  spirv.EntryPoint "Vertex" @foo
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
    spirv.func @foo() "Inline" {
      spirv.Return
    }
    spirv.EntryPoint "Vertex" @foo
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<Inline>, function_type = () -> (), sym_name = "foo"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<Vertex>, fn = @foo, interface = []}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept entrypoint_accept_1 {
            input: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @bar() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @bar
    spirv.ExecutionMode @bar "LocalSize", 1, 1, 1
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @bar() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @bar
    spirv.ExecutionMode @bar "LocalSize", 1, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "bar"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @bar, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @bar, values = [1 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept entrypoint_accept_2 {
            input: r#"spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel], []> {
  spirv.func @noop() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "Kernel" @noop
  spirv.ExecutionMode @noop "ContractionOff"
}
"#,
            custom: r#"module {
  spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel], []> {
    spirv.func @noop() "None" {
      spirv.Return
    }
    spirv.EntryPoint "Kernel" @noop
    spirv.ExecutionMode @noop "ContractionOff"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "noop"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<Kernel>, fn = @noop, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<ContractionOff>, fn = @noop, values = []}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify entrypoint_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
   spirv.func @do_nothing() -> () "None" {
     spirv.EntryPoint "GLCompute" @do_something
   }
}
"#,
            error: r#"'spirv.EntryPoint' op failed to verify that op must appear in a module-like op's block"#,
        }
    }
}
