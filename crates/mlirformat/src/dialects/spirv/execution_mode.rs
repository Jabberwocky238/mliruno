#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.ExecutionMode @fn "LocalSize", 32, 1, 1`
#[mlir::op(
    "spirv.ExecutionMode",
    verifier,
    custom,
    ods(
        "fn" = C::FlatSymbolRef,
        "execution_mode" = C::DialectCases(
            "spirv.execution_mode",
            Pick::OneOf(&[
                "Invocations",
                "SpacingEqual",
                "SpacingFractionalEven",
                "SpacingFractionalOdd",
                "VertexOrderCw",
                "VertexOrderCcw",
                "PixelCenterInteger",
                "OriginUpperLeft",
                "OriginLowerLeft",
                "EarlyFragmentTests",
                "PointMode",
                "Xfb",
                "DepthReplacing",
                "DepthGreater",
                "DepthLess",
                "DepthUnchanged",
                "LocalSize",
                "LocalSizeHint",
                "InputPoints",
                "InputLines",
                "InputLinesAdjacency",
                "Triangles",
                "InputTrianglesAdjacency",
                "Quads",
                "Isolines",
                "OutputVertices",
                "OutputPoints",
                "OutputLineStrip",
                "OutputTriangleStrip",
                "VecTypeHint",
                "ContractionOff",
                "Initializer",
                "Finalizer",
                "SubgroupSize",
                "SubgroupsPerWorkgroup",
                "SubgroupsPerWorkgroupId",
                "LocalSizeId",
                "LocalSizeHintId",
                "SubgroupUniformControlFlowKHR",
                "PostDepthCoverage",
                "DenormPreserve",
                "DenormFlushToZero",
                "SignedZeroInfNanPreserve",
                "RoundingModeRTE",
                "RoundingModeRTZ",
                "EarlyAndLateFragmentTestsAMD",
                "StencilRefReplacingEXT",
                "StencilRefUnchangedFrontAMD",
                "StencilRefGreaterFrontAMD",
                "StencilRefLessFrontAMD",
                "StencilRefUnchangedBackAMD",
                "StencilRefGreaterBackAMD",
                "StencilRefLessBackAMD",
                "OutputLinesEXT",
                "OutputPrimitivesEXT",
                "DerivativeGroupQuadsNV",
                "DerivativeGroupLinearNV",
                "OutputTrianglesEXT",
                "PixelInterlockOrderedEXT",
                "PixelInterlockUnorderedEXT",
                "SampleInterlockOrderedEXT",
                "SampleInterlockUnorderedEXT",
                "ShadingRateInterlockOrderedEXT",
                "ShadingRateInterlockUnorderedEXT",
                "SharedLocalMemorySizeINTEL",
                "RoundingModeRTPINTEL",
                "RoundingModeRTNINTEL",
                "FloatingPointModeALTINTEL",
                "FloatingPointModeIEEEINTEL",
                "MaxWorkgroupSizeINTEL",
                "MaxWorkDimINTEL",
                "NoGlobalOffsetINTEL",
                "NumSIMDWorkitemsINTEL",
                "SchedulerTargetFmaxMhzINTEL",
                "StreamingInterfaceINTEL",
                "NamedBarrierCountINTEL"
            ])
        )
    )
)]
pub struct ExecutionModeOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    #[attr(dialect = "spirv.execution_mode")]
    pub execution_mode: Attribute<'a>,
    pub values: Attribute<'a>,
}

impl<'a> crate::Print<'a> for ExecutionModeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ExecutionModeOp::parts(p.ssa(), op);
        let (Some(mode), Attribute::Array(values)) = (case_in(&self.execution_mode, "spirv.execution_mode"), &self.values) else { return p.generic(op) };
        let ints: Option<Vec<&str>> = values.iter().map(|v| if let Attribute::Int { lit, .. } = v { Some(&**lit) } else { None }).collect();
        let (Some(ints), true) = (ints, p.attributes(op).is_empty()) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {} {}", self.fn_, Attribute::str(mode))?;
        if !ints.is_empty() {
            write!(p, ", {}", ints.join(", "))?;
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for ExecutionModeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let fn_ = p.attr()?;
        let mode = p.string()?;
        let mut values = Vec::new();
        while p.eat(",") {
            values.push(i32(p.attr()?));
        }
        let execution_mode = Attribute::dialect_with("spirv.execution_mode", mode);
        let (__fn_, __execution_mode, __values, __attrs, __loc,) = (fn_, execution_mode, Attribute::Array(values), Vec::new(), p.opt_loc()?,);
        let op = ExecutionModeOp { fn_: __fn_, execution_mode: __execution_mode, values: __values, ..Default::default() };
        let state = ExecutionModeOp::state(ExecutionModeOpParts { __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for ExecutionModeOp<'a> {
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
        accept executionmode_accept_0 {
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
        accept executionmode_accept_1 {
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
        accept executionmode_accept_2 {
            input: r#"spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel], []> {
  spirv.func @foo() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "Kernel" @foo
  spirv.ExecutionMode @foo "LocalSizeHint", 3, 4, 5
}
"#,
            custom: r#"module {
  spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel], []> {
    spirv.func @foo() "None" {
      spirv.Return
    }
    spirv.EntryPoint "Kernel" @foo
    spirv.ExecutionMode @foo "LocalSizeHint", 3, 4, 5
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "foo"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<Kernel>, fn = @foo, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSizeHint>, fn = @foo, values = [3 : i32, 4 : i32, 5 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
