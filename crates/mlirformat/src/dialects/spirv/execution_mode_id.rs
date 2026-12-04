#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.ExecutionModeId @fn "LocalSizeId" @x, @y, @z` (SPIRVOps.cpp): the values symbols
#[mlir::op(
    "spirv.ExecutionModeId",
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
pub struct ExecutionModeIdOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    #[attr(dialect = "spirv.execution_mode")]
    pub execution_mode: Attribute<'a>,
    pub values: Attribute<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for ExecutionModeIdOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Some(mode), Attribute::Array(values)) = (case_in(&self.execution_mode, "spirv.execution_mode"), &self.values) else { return self.print_generic(p) };
        if !self.attrs.is_empty() || !values.iter().all(|v| matches!(v, Attribute::SymbolRef(s) if s.len() == 1)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} {} ", self.fn_, Attribute::str(mode))?;
        for (i, v) in values.iter().enumerate() {
            write!(p, "{}{v}", if i > 0 { ", " } else { "" })?;
        }
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ExecutionModeIdOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for ExecutionModeIdOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let fn_ = p.attr()?;
        let mode = p.string()?;
        let mut values = Vec::new();
        loop {
            let v = p.attr()?;
            if !matches!(&v, Attribute::SymbolRef(s) if s.len() == 1) {
                return p.err("invalid kind of attribute specified");
            }
            values.push(v);
            if !p.eat(",") {
                break;
            }
        }
        let execution_mode = Attribute::dialect_with("spirv.execution_mode", mode);
        let (__fn_, __execution_mode, __values, __attrs, __loc,) = (fn_, execution_mode, Attribute::Array(values), Vec::new(), p.opt_loc()?,);
        let op = ExecutionModeIdOp { fn_: __fn_, execution_mode: __execution_mode, values: __values, ..Default::default() };
        let state = ExecutionModeIdOp::state(p, ExecutionModeIdOpParts { __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept executionmodeid_accept_0 {
            input: r#"spirv.module Logical GLSL450 {
   spirv.SpecConstant @x = 3 : i32
   spirv.SpecConstant @y = 4 : i32
   spirv.SpecConstant @z = 5 : i32
   spirv.func @do_nothing() -> () "None" {
     spirv.Return
   }
   spirv.EntryPoint "GLCompute" @do_nothing
   spirv.ExecutionModeId @do_nothing "LocalSizeHintId" @x, @y, @z
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @x = 3 : i32
    spirv.SpecConstant @y = 4 : i32
    spirv.SpecConstant @z = 5 : i32
    spirv.func @do_nothing() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @do_nothing
    spirv.ExecutionModeId @do_nothing "LocalSizeHintId" @x, @y, @z
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 3 : i32, sym_name = "x"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 4 : i32, sym_name = "y"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 5 : i32, sym_name = "z"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "do_nothing"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @do_nothing, interface = []}> : () -> ()
    "spirv.ExecutionModeId"() <{execution_mode = #spirv.execution_mode<LocalSizeHintId>, fn = @do_nothing, values = [@x, @y, @z]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept executionmodeid_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.2, [Shader], []> {
  spirv.SpecConstant @x = 3 : i32
  spirv.SpecConstant @y = 4 : i32
  spirv.SpecConstant @z = 5 : i32
  spirv.func @foo() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @foo
  spirv.ExecutionModeId @foo "LocalSizeId" @x, @y, @z
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.2, [Shader], []> {
    spirv.SpecConstant @x = 3 : i32
    spirv.SpecConstant @y = 4 : i32
    spirv.SpecConstant @z = 5 : i32
    spirv.func @foo() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @foo
    spirv.ExecutionModeId @foo "LocalSizeId" @x, @y, @z
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.2, [Shader], []>}> ({
    "spirv.SpecConstant"() <{default_value = 3 : i32, sym_name = "x"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 4 : i32, sym_name = "y"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 5 : i32, sym_name = "z"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "foo"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @foo, interface = []}> : () -> ()
    "spirv.ExecutionModeId"() <{execution_mode = #spirv.execution_mode<LocalSizeId>, fn = @foo, values = [@x, @y, @z]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify executionmodeid_reject_verify_2 {
            input: r#"spirv.module Logical GLSL450 {
    spirv.SpecConstant @x = 3 : i32
   spirv.func @do_nothing() -> () "None" {
     spirv.Return
   }
   spirv.EntryPoint "GLCompute" @do_nothing
   spirv.ExecutionModeId @do_nothing "ContractionOff" @x
}
"#,
            error: r#"'spirv.ExecutionModeId' op expected ExecutionMode that takes extra operands that are <id> operands, got: ContractionOff"#,
        }
    }
}
