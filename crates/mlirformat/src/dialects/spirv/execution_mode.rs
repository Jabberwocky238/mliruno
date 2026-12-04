#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ExecutionMode @fn "LocalSize", 32, 1, 1`
#[mlir::op("spirv.ExecutionMode", custom, ods("fn" = C::FlatSymbolRef, "execution_mode" = C::DialectCases("spirv.execution_mode", Pick::OneOf(&["Invocations", "SpacingEqual", "SpacingFractionalEven", "SpacingFractionalOdd", "VertexOrderCw", "VertexOrderCcw", "PixelCenterInteger", "OriginUpperLeft", "OriginLowerLeft", "EarlyFragmentTests", "PointMode", "Xfb", "DepthReplacing", "DepthGreater", "DepthLess", "DepthUnchanged", "LocalSize", "LocalSizeHint", "InputPoints", "InputLines", "InputLinesAdjacency", "Triangles", "InputTrianglesAdjacency", "Quads", "Isolines", "OutputVertices", "OutputPoints", "OutputLineStrip", "OutputTriangleStrip", "VecTypeHint", "ContractionOff", "Initializer", "Finalizer", "SubgroupSize", "SubgroupsPerWorkgroup", "SubgroupsPerWorkgroupId", "LocalSizeId", "LocalSizeHintId", "SubgroupUniformControlFlowKHR", "PostDepthCoverage", "DenormPreserve", "DenormFlushToZero", "SignedZeroInfNanPreserve", "RoundingModeRTE", "RoundingModeRTZ", "EarlyAndLateFragmentTestsAMD", "StencilRefReplacingEXT", "StencilRefUnchangedFrontAMD", "StencilRefGreaterFrontAMD", "StencilRefLessFrontAMD", "StencilRefUnchangedBackAMD", "StencilRefGreaterBackAMD", "StencilRefLessBackAMD", "OutputLinesEXT", "OutputPrimitivesEXT", "DerivativeGroupQuadsNV", "DerivativeGroupLinearNV", "OutputTrianglesEXT", "PixelInterlockOrderedEXT", "PixelInterlockUnorderedEXT", "SampleInterlockOrderedEXT", "SampleInterlockUnorderedEXT", "ShadingRateInterlockOrderedEXT", "ShadingRateInterlockUnorderedEXT", "SharedLocalMemorySizeINTEL", "RoundingModeRTPINTEL", "RoundingModeRTNINTEL", "FloatingPointModeALTINTEL", "FloatingPointModeIEEEINTEL", "MaxWorkgroupSizeINTEL", "MaxWorkDimINTEL", "NoGlobalOffsetINTEL", "NumSIMDWorkitemsINTEL", "SchedulerTargetFmaxMhzINTEL", "StreamingInterfaceINTEL", "NamedBarrierCountINTEL"]))))]
pub struct ExecutionModeOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    #[attr(dialect = "spirv.execution_mode")]
    pub execution_mode: Attribute<'a>,
    pub values: Attribute<'a>,
}

impl crate::common::Print for ExecutionModeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(mode), Attribute::Array(values)) = (case_in(&self.execution_mode, "spirv.execution_mode"), &self.values) else { return self.print_generic(p) };
        let ints: Option<Vec<&str>> = values.iter().map(|v| if let Attribute::Int { lit, .. } = v { Some(&**lit) } else { None }).collect();
        let (Some(ints), true) = (ints, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {} {}", self.fn_, Attribute::str(mode))?;
        if !ints.is_empty() {
            write!(p, ", {}", ints.join(", "))?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for ExecutionModeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let fn_ = p.attr()?;
        let mode = p.string()?;
        let mut values = Vec::new();
        while p.eat(",") {
            values.push(i32(p.attr()?));
        }
        let execution_mode = Attribute::dialect_with("spirv.execution_mode", mode);
        let op = ExecutionModeOp { fn_, execution_mode, values: Attribute::Array(values), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
