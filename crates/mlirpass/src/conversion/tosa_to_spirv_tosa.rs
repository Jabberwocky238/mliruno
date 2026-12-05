//! `tosa-to-spirv-tosa-mark-graph-constants` (upstream `TosaToSPIRVTosaConstants.cpp`): the used
//! `tosa.const` of more than 16 elements and `tosa.const_shape` of more than 32 marked
//! `grapharm.graph_constant_id` (in order from 0), for the TOSA-to-SPIR-V Graph conversion to make
//! them `spirv.ARM.GraphConstant`.
//!
//! `tosa-to-spirv-tosa` (upstream `TosaToSPIRVTosa*.cpp`): each func.func a `spirv.ARM.Graph`
//! entry point in a `spirv.module` of its own (`_spirv_tosa_<name>`, the target env given or a
//! TOSA one), its arguments and results given interface_var_abi bindings, its return the graph's
//! outputs; tensors as `!spirv.arm.tensor`, `!tosa.shape<N>` as a tensor of N i32, i4 / i48
//! widened to i8 / i64; tosa's ops as `spirv.Tosa.*` (a concat of more than 64 inputs chained,
//! FFT2d / RFFT2d through a struct, marked constants as graph constants)

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Error, FunctionType, NamedAttr, OpId, Scalar, ShapedKind, Signedness, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{builtin, func, spirv, tosa};
use moremath::Executor;

use crate::dialects::{SpirvDefaults, SpirvTypes, TargetEnv};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, IsOp, Pattern, Rewriter, Selection};

/// upstream's `graphARMGraphConstantIdAttrName`
const GRAPH_CONSTANT_ID: &str = "grapharm.graph_constant_id";

/// The ops the pass looks at
pub(crate) trait TosaGraphConstRegistry<'a>: mlirformat::Registry<'a> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> {}

impl<'a, O> TosaGraphConstRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> {}

/// The number of elements of a constant's values
fn elements(values: &Attribute<'_>) -> Option<usize> {
    match values {
        Attribute::Builtin { ty: Some(t), .. } => t.element_count(),
        Attribute::DenseArray { values, .. } => Some(values.len()),
        _ => None,
    }
}

/// `tosa-to-spirv-tosa-mark-graph-constants`, on a func.func
pub struct TosaToSpirvTosaMarkGraphConstants;

impl<'a, O: TosaGraphConstRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToSpirvTosaMarkGraphConstants {
    const NAME: &'static str = "tosa-to-spirv-tosa-mark-graph-constants";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let consts: alloc::vec::Vec<(OpId, Option<usize>, bool)> = ssa
            .preorder(op)
            .filter_map(|o| {
                if let Some(c) = ssa.get::<tosa::ConstOp<'a>>(o) {
                    Some((o, elements(&c.values), false))
                } else {
                    ssa.get::<tosa::ConstShapeOp<'a>>(o).map(|c| (o, elements(&c.values), true))
                }
            })
            .collect();
        let mut next = 0i128;
        for (o, n, shape) in consts {
            if ssa.attrs(o).iter().any(|a| &*a.name == GRAPH_CONSTANT_ID) {
                return Err(Error(format!("'{}' op already has `{GRAPH_CONSTANT_ID}`; this pass assigns graph constant IDs automatically and does not support pre-marked constants", ssa.name(o))));
            }
            let limit = if shape { 32 } else { 16 };
            let used = ssa.results(o).iter().any(|r| ssa.has_uses(*r));
            if used && n.is_some_and(|n| n > limit) {
                ssa.attrs_mut(o).push(NamedAttr { name: String::from(GRAPH_CONSTANT_ID).into(), value: Some(Attribute::integer(next, Type::int(32))) });
                next += 1;
            }
        }
        Ok(())
    }
}

/// upstream's `grapharm.interface_var_abi`
const GRAPH_INTERFACE_VAR_ABI: &str = "grapharm.interface_var_abi";

/// upstream's `maxConcatOpInputs`
const MAX_CONCAT_INPUTS: usize = 64;

/// upstream's `constructTargetEnvAttrWithCapExtDefaults`
const TOSA_TARGET_ENV: &str = "#spirv.target_env<#spirv.vce<v1.5, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, BFloat16TypeKHR, Float8EXT, TensorsARM, GraphARM, ReplicatedCompositesEXT], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model, SPV_EXT_replicated_composites, SPV_KHR_bfloat16, SPV_EXT_float8, SPV_KHR_non_semantic_info]>, #spirv.resource_limits<>>";

/// The ops the patterns look at or make
pub(crate) trait TosaSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<tosa::TosaDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<func::CallIndirect<'a>> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GraphARMOp<'a>> + Contains<spirv::GraphOutputsARMOp<'a>> + Contains<tosa::ArgMaxOp<'a>> + Contains<spirv::TosaArgMaxOp<'a>> + Contains<tosa::AvgPool2dOp<'a>> + Contains<spirv::TosaAvgPool2DOp<'a>> + Contains<tosa::Conv2DOp<'a>> + Contains<spirv::TosaConv2DOp<'a>> + Contains<tosa::Conv3DOp<'a>> + Contains<spirv::TosaConv3DOp<'a>> + Contains<tosa::DepthwiseConv2DOp<'a>> + Contains<spirv::TosaDepthwiseConv2DOp<'a>> + Contains<tosa::MatMulOp<'a>> + Contains<spirv::TosaMatMulOp<'a>> + Contains<tosa::MaxPool2dOp<'a>> + Contains<spirv::TosaMaxPool2DOp<'a>> + Contains<tosa::TransposeConv2DOp<'a>> + Contains<spirv::TosaTransposeConv2DOp<'a>> + Contains<tosa::ClampOp<'a>> + Contains<spirv::TosaClampOp<'a>> + Contains<tosa::ErfOp<'a>> + Contains<spirv::TosaErfOp<'a>> + Contains<tosa::SigmoidOp<'a>> + Contains<spirv::TosaSigmoidOp<'a>> + Contains<tosa::TanhOp<'a>> + Contains<spirv::TosaTanhOp<'a>> + Contains<tosa::AddOp<'a>> + Contains<spirv::TosaAddOp<'a>> + Contains<tosa::ArithmeticRightShiftOp<'a>> + Contains<spirv::TosaArithmeticRightShiftOp<'a>> + Contains<tosa::BitwiseAndOp<'a>> + Contains<spirv::TosaBitwiseAndOp<'a>> + Contains<tosa::BitwiseOrOp<'a>> + Contains<spirv::TosaBitwiseOrOp<'a>> + Contains<tosa::BitwiseXorOp<'a>> + Contains<spirv::TosaBitwiseXorOp<'a>> + Contains<tosa::IntDivOp<'a>> + Contains<spirv::TosaIntDivOp<'a>> + Contains<tosa::LogicalAndOp<'a>> + Contains<spirv::TosaLogicalAndOp<'a>> + Contains<tosa::LogicalLeftShiftOp<'a>> + Contains<spirv::TosaLogicalLeftShiftOp<'a>> + Contains<tosa::LogicalRightShiftOp<'a>> + Contains<spirv::TosaLogicalRightShiftOp<'a>> + Contains<tosa::LogicalOrOp<'a>> + Contains<spirv::TosaLogicalOrOp<'a>> + Contains<tosa::LogicalXorOp<'a>> + Contains<spirv::TosaLogicalXorOp<'a>> + Contains<tosa::MaximumOp<'a>> + Contains<spirv::TosaMaximumOp<'a>> + Contains<tosa::MinimumOp<'a>> + Contains<spirv::TosaMinimumOp<'a>> + Contains<tosa::MulOp<'a>> + Contains<spirv::TosaMulOp<'a>> + Contains<tosa::PowOp<'a>> + Contains<spirv::TosaPowOp<'a>> + Contains<tosa::SubOp<'a>> + Contains<spirv::TosaSubOp<'a>> + Contains<tosa::TableOp<'a>> + Contains<spirv::TosaTableOp<'a>> + Contains<tosa::AbsOp<'a>> + Contains<spirv::TosaAbsOp<'a>> + Contains<tosa::BitwiseNotOp<'a>> + Contains<spirv::TosaBitwiseNotOp<'a>> + Contains<tosa::CeilOp<'a>> + Contains<spirv::TosaCeilOp<'a>> + Contains<tosa::ClzOp<'a>> + Contains<spirv::TosaClzOp<'a>> + Contains<tosa::CosOp<'a>> + Contains<spirv::TosaCosOp<'a>> + Contains<tosa::ExpOp<'a>> + Contains<spirv::TosaExpOp<'a>> + Contains<tosa::FloorOp<'a>> + Contains<spirv::TosaFloorOp<'a>> + Contains<tosa::LogOp<'a>> + Contains<spirv::TosaLogOp<'a>> + Contains<tosa::LogicalNotOp<'a>> + Contains<spirv::TosaLogicalNotOp<'a>> + Contains<tosa::NegateOp<'a>> + Contains<spirv::TosaNegateOp<'a>> + Contains<tosa::ReciprocalOp<'a>> + Contains<spirv::TosaReciprocalOp<'a>> + Contains<tosa::RsqrtOp<'a>> + Contains<spirv::TosaRsqrtOp<'a>> + Contains<tosa::SinOp<'a>> + Contains<spirv::TosaSinOp<'a>> + Contains<tosa::SelectOp<'a>> + Contains<spirv::TosaSelectOp<'a>> + Contains<tosa::EqualOp<'a>> + Contains<spirv::TosaEqualOp<'a>> + Contains<tosa::GreaterOp<'a>> + Contains<spirv::TosaGreaterOp<'a>> + Contains<tosa::GreaterEqualOp<'a>> + Contains<spirv::TosaGreaterEqualOp<'a>> + Contains<tosa::ReduceAllOp<'a>> + Contains<spirv::TosaReduceAllOp<'a>> + Contains<tosa::ReduceAnyOp<'a>> + Contains<spirv::TosaReduceAnyOp<'a>> + Contains<tosa::ReduceMaxOp<'a>> + Contains<spirv::TosaReduceMaxOp<'a>> + Contains<tosa::ReduceMinOp<'a>> + Contains<spirv::TosaReduceMinOp<'a>> + Contains<tosa::ReduceProductOp<'a>> + Contains<spirv::TosaReduceProductOp<'a>> + Contains<tosa::ReduceSumOp<'a>> + Contains<spirv::TosaReduceSumOp<'a>> + Contains<tosa::PadOp<'a>> + Contains<spirv::TosaPadOp<'a>> + Contains<tosa::ReshapeOp<'a>> + Contains<spirv::TosaReshapeOp<'a>> + Contains<tosa::ReverseOp<'a>> + Contains<spirv::TosaReverseOp<'a>> + Contains<tosa::SliceOp<'a>> + Contains<spirv::TosaSliceOp<'a>> + Contains<tosa::TileOp<'a>> + Contains<spirv::TosaTileOp<'a>> + Contains<tosa::TransposeOp<'a>> + Contains<spirv::TosaTransposeOp<'a>> + Contains<tosa::GatherOp<'a>> + Contains<spirv::TosaGatherOp<'a>> + Contains<tosa::ScatterOp<'a>> + Contains<spirv::TosaScatterOp<'a>> + Contains<tosa::ResizeOp<'a>> + Contains<spirv::TosaResizeOp<'a>> + Contains<tosa::RescaleOp<'a>> + Contains<spirv::TosaRescaleOp<'a>> + Contains<tosa::CastOp<'a>> + Contains<spirv::TosaCastOp<'a>> + Contains<tosa::IdentityOp<'a>> + Contains<tosa::ConcatOp<'a>> + Contains<tosa::FFT2dOp<'a>> + Contains<tosa::RFFT2dOp<'a>> + Contains<spirv::TosaConcatOp<'a>> + Contains<spirv::TosaFFT2DOp<'a>> + Contains<spirv::TosaRFFT2DOp<'a>> + Contains<spirv::GraphConstantARMOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<tosa::CustomOp<'a>> + Contains<spirv::ExperimentalMLCallOp<'a>>
{
}

impl<'a, O> TosaSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<tosa::TosaDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<func::CallIndirect<'a>> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GraphARMOp<'a>> + Contains<spirv::GraphOutputsARMOp<'a>> + Contains<tosa::ArgMaxOp<'a>> + Contains<spirv::TosaArgMaxOp<'a>> + Contains<tosa::AvgPool2dOp<'a>> + Contains<spirv::TosaAvgPool2DOp<'a>> + Contains<tosa::Conv2DOp<'a>> + Contains<spirv::TosaConv2DOp<'a>> + Contains<tosa::Conv3DOp<'a>> + Contains<spirv::TosaConv3DOp<'a>> + Contains<tosa::DepthwiseConv2DOp<'a>> + Contains<spirv::TosaDepthwiseConv2DOp<'a>> + Contains<tosa::MatMulOp<'a>> + Contains<spirv::TosaMatMulOp<'a>> + Contains<tosa::MaxPool2dOp<'a>> + Contains<spirv::TosaMaxPool2DOp<'a>> + Contains<tosa::TransposeConv2DOp<'a>> + Contains<spirv::TosaTransposeConv2DOp<'a>> + Contains<tosa::ClampOp<'a>> + Contains<spirv::TosaClampOp<'a>> + Contains<tosa::ErfOp<'a>> + Contains<spirv::TosaErfOp<'a>> + Contains<tosa::SigmoidOp<'a>> + Contains<spirv::TosaSigmoidOp<'a>> + Contains<tosa::TanhOp<'a>> + Contains<spirv::TosaTanhOp<'a>> + Contains<tosa::AddOp<'a>> + Contains<spirv::TosaAddOp<'a>> + Contains<tosa::ArithmeticRightShiftOp<'a>> + Contains<spirv::TosaArithmeticRightShiftOp<'a>> + Contains<tosa::BitwiseAndOp<'a>> + Contains<spirv::TosaBitwiseAndOp<'a>> + Contains<tosa::BitwiseOrOp<'a>> + Contains<spirv::TosaBitwiseOrOp<'a>> + Contains<tosa::BitwiseXorOp<'a>> + Contains<spirv::TosaBitwiseXorOp<'a>> + Contains<tosa::IntDivOp<'a>> + Contains<spirv::TosaIntDivOp<'a>> + Contains<tosa::LogicalAndOp<'a>> + Contains<spirv::TosaLogicalAndOp<'a>> + Contains<tosa::LogicalLeftShiftOp<'a>> + Contains<spirv::TosaLogicalLeftShiftOp<'a>> + Contains<tosa::LogicalRightShiftOp<'a>> + Contains<spirv::TosaLogicalRightShiftOp<'a>> + Contains<tosa::LogicalOrOp<'a>> + Contains<spirv::TosaLogicalOrOp<'a>> + Contains<tosa::LogicalXorOp<'a>> + Contains<spirv::TosaLogicalXorOp<'a>> + Contains<tosa::MaximumOp<'a>> + Contains<spirv::TosaMaximumOp<'a>> + Contains<tosa::MinimumOp<'a>> + Contains<spirv::TosaMinimumOp<'a>> + Contains<tosa::MulOp<'a>> + Contains<spirv::TosaMulOp<'a>> + Contains<tosa::PowOp<'a>> + Contains<spirv::TosaPowOp<'a>> + Contains<tosa::SubOp<'a>> + Contains<spirv::TosaSubOp<'a>> + Contains<tosa::TableOp<'a>> + Contains<spirv::TosaTableOp<'a>> + Contains<tosa::AbsOp<'a>> + Contains<spirv::TosaAbsOp<'a>> + Contains<tosa::BitwiseNotOp<'a>> + Contains<spirv::TosaBitwiseNotOp<'a>> + Contains<tosa::CeilOp<'a>> + Contains<spirv::TosaCeilOp<'a>> + Contains<tosa::ClzOp<'a>> + Contains<spirv::TosaClzOp<'a>> + Contains<tosa::CosOp<'a>> + Contains<spirv::TosaCosOp<'a>> + Contains<tosa::ExpOp<'a>> + Contains<spirv::TosaExpOp<'a>> + Contains<tosa::FloorOp<'a>> + Contains<spirv::TosaFloorOp<'a>> + Contains<tosa::LogOp<'a>> + Contains<spirv::TosaLogOp<'a>> + Contains<tosa::LogicalNotOp<'a>> + Contains<spirv::TosaLogicalNotOp<'a>> + Contains<tosa::NegateOp<'a>> + Contains<spirv::TosaNegateOp<'a>> + Contains<tosa::ReciprocalOp<'a>> + Contains<spirv::TosaReciprocalOp<'a>> + Contains<tosa::RsqrtOp<'a>> + Contains<spirv::TosaRsqrtOp<'a>> + Contains<tosa::SinOp<'a>> + Contains<spirv::TosaSinOp<'a>> + Contains<tosa::SelectOp<'a>> + Contains<spirv::TosaSelectOp<'a>> + Contains<tosa::EqualOp<'a>> + Contains<spirv::TosaEqualOp<'a>> + Contains<tosa::GreaterOp<'a>> + Contains<spirv::TosaGreaterOp<'a>> + Contains<tosa::GreaterEqualOp<'a>> + Contains<spirv::TosaGreaterEqualOp<'a>> + Contains<tosa::ReduceAllOp<'a>> + Contains<spirv::TosaReduceAllOp<'a>> + Contains<tosa::ReduceAnyOp<'a>> + Contains<spirv::TosaReduceAnyOp<'a>> + Contains<tosa::ReduceMaxOp<'a>> + Contains<spirv::TosaReduceMaxOp<'a>> + Contains<tosa::ReduceMinOp<'a>> + Contains<spirv::TosaReduceMinOp<'a>> + Contains<tosa::ReduceProductOp<'a>> + Contains<spirv::TosaReduceProductOp<'a>> + Contains<tosa::ReduceSumOp<'a>> + Contains<spirv::TosaReduceSumOp<'a>> + Contains<tosa::PadOp<'a>> + Contains<spirv::TosaPadOp<'a>> + Contains<tosa::ReshapeOp<'a>> + Contains<spirv::TosaReshapeOp<'a>> + Contains<tosa::ReverseOp<'a>> + Contains<spirv::TosaReverseOp<'a>> + Contains<tosa::SliceOp<'a>> + Contains<spirv::TosaSliceOp<'a>> + Contains<tosa::TileOp<'a>> + Contains<spirv::TosaTileOp<'a>> + Contains<tosa::TransposeOp<'a>> + Contains<spirv::TosaTransposeOp<'a>> + Contains<tosa::GatherOp<'a>> + Contains<spirv::TosaGatherOp<'a>> + Contains<tosa::ScatterOp<'a>> + Contains<spirv::TosaScatterOp<'a>> + Contains<tosa::ResizeOp<'a>> + Contains<spirv::TosaResizeOp<'a>> + Contains<tosa::RescaleOp<'a>> + Contains<spirv::TosaRescaleOp<'a>> + Contains<tosa::CastOp<'a>> + Contains<spirv::TosaCastOp<'a>> + Contains<tosa::IdentityOp<'a>> + Contains<tosa::ConcatOp<'a>> + Contains<tosa::FFT2dOp<'a>> + Contains<tosa::RFFT2dOp<'a>> + Contains<spirv::TosaConcatOp<'a>> + Contains<spirv::TosaFFT2DOp<'a>> + Contains<spirv::TosaRFFT2DOp<'a>> + Contains<spirv::GraphConstantARMOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<tosa::CustomOp<'a>> + Contains<spirv::ExperimentalMLCallOp<'a>>
{
}

/// The pass's type converter: the SPIR-V one of the target, tensors / shapes / integers its own
pub(crate) struct TosaTypes {
    base: SpirvTypes,
}

impl TosaTypes {
    fn at<'a, O: TosaSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Self {
        let env = TargetEnv::find(ssa, op).unwrap_or_else(|| TargetEnv::parse(TOSA_TARGET_ENV).unwrap_or_else(TargetEnv::default_env));
        Self { base: SpirvTypes { env, opts: <SpirvDefaults<false> as crate::dialects::SpirvConfig>::OPTIONS } }
    }

    /// upstream's `convertIntegerType`: i48 as i64, i4 as i8
    fn int(width: u32, signedness: Signedness) -> Type<'static> {
        let width = match width {
            48 => 64,
            4 => 8,
            w => w,
        };
        Type::Integer { signedness, width }
    }

    pub(crate) fn convert<'a>(&self, t: &Type<'a>) -> Option<Type<'a>> {
        match t {
            Type::Integer { width, signedness } => Some(Self::int(*width, *signedness)),
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => {
                let elem: Type<'a> = match &*s.elem {
                    Type::Index => Type::int(32),
                    Type::Integer { width, signedness } => Self::int(*width, *signedness),
                    e => e.clone(),
                };
                // upstream's `convertShape`: a rank-0 one of 1, none of a 0 dimension, a partially
                // dynamic one all dynamic
                let shape = match s.dims() {
                    None => Vec::new(),
                    Some(d) if d.is_empty() => vec![1],
                    Some(d) if d.contains(&0) => return None,
                    Some(d) => {
                        let dynamic = d.contains(&mlircontext::Dim::DYNAMIC);
                        if dynamic && d.iter().any(|x| *x > 0) { vec![-1; d.len()] } else { d.iter().map(|x| if *x == mlircontext::Dim::DYNAMIC { -1 } else { *x }).collect() }
                    }
                };
                Some(SpirvType::TensorArm { shape: Some(shape), elem: elem.into() }.into())
            }
            Type::Extended(e) if e.name == "tosa.shape" => {
                let rank: i64 = e.inner().and_then(|b| b.trim().parse().ok()).unwrap_or(0);
                Some(SpirvType::TensorArm { shape: Some(vec![rank.max(1)]), elem: Type::int(32).into() }.into())
            }
            _ => self.base.convert(t),
        }
    }
}

/// Each of `vs` as the type `tc` makes of it
fn converted<'a, O: TosaSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &TosaTypes, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    vs.iter()
        .map(|v| {
            let to = tc.convert(rw.ssa().value_type(*v))?;
            Some(rw.materialize(*v, to))
        })
        .collect()
}

/// The target env attribute of `op` (its nearest), else the TOSA default
fn target_attr<'a, O: TosaSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a> {
    let text = TargetEnv::find(ssa, op).map_or_else(|| String::from(TOSA_TARGET_ENV), |e| e.text);
    <Attribute<'_> as mlirformat::Read<'_>>::from_text(&text).map(mlircontext::IntoStatic::into_static).unwrap_or(Attribute::Unit)
}

/// upstream's `normalizeInterfaceVarABIAttrs`: each argument's and result's interface_var_abi
/// (the graph one, the SPIR-V one, else binding (0, its position))
fn normalize_abi<'a>(dicts: Option<&Attribute<'a>>, n: usize, first_binding: usize) -> Option<Attribute<'a>> {
    if n == 0 {
        return dicts.cloned();
    }
    let given = |i: usize| -> Vec<NamedAttr<'a>> {
        match dicts {
            Some(Attribute::Array(ds)) => match ds.get(i) {
                Some(Attribute::Dict(d)) => d.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    };
    let out = (0..n)
        .map(|i| {
            let mut d = given(i);
            let find = |d: &[NamedAttr<'a>], name: &str| d.iter().find(|a| &*a.name == name).and_then(|a| a.value.clone());
            let abi = find(&d, GRAPH_INTERFACE_VAR_ABI).or_else(|| find(&d, "spirv.interface_var_abi")).unwrap_or_else(|| Attribute::dialect("spirv.interface_var_abi", &format!("<(0, {})>", first_binding + i)));
            d.retain(|a| &*a.name != GRAPH_INTERFACE_VAR_ABI && &*a.name != "spirv.interface_var_abi");
            d.push(NamedAttr { name: "spirv.interface_var_abi".into(), value: Some(abi) });
            d.sort_by(|a, b| a.name.cmp(&b.name));
            Attribute::Dict(d)
        })
        .collect();
    Some(Attribute::Array(out))
}

/// upstream's `FuncGraphConvert`: func.func as a spirv.ARM.Graph entry point in a spirv.module
pub struct FuncToGraph;

impl<'a, O: TosaSpirvRegistry<'a>> Pattern<'a, O> for FuncToGraph {
    const NAME: &'static str = "FuncGraphConvert";

    fn matches(op: &O) -> bool {
        Contains::<func::FuncOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = TosaTypes::at(rw.ssa(), op);
        let ssa = rw.ssa();
        let Some(f) = ssa.get::<func::FuncOp<'a>>(op).cloned() else { return false };
        let Type::Function(fty) = &f.function_type else { return false };
        let Some(inputs) = fty.inputs.iter().map(|t| tc.convert(t)).collect::<Option<Vec<_>>>() else { return false };
        let Some(results) = fty.results.iter().map(|t| tc.convert(t)).collect::<Option<Vec<_>>>() else { return false };
        let target = target_attr(ssa, op);
        let attrs: Vec<NamedAttr<'a>> = ssa.attrs(op).to_vec();
        let region = ssa.regions(op)[0];
        let (ni, nr) = (fty.inputs.len(), fty.results.len());
        rw.set_before(op);
        let mbody = rw.modify(op, |s| s.create_region());
        let module = spirv::ModuleOp {
            addressing_model: Attribute::dialect("spirv.addressing_model", "<Logical>"),
            memory_model: Attribute::dialect("spirv.memory_model", "<Vulkan>"),
            vce_triple: None,
            sym_name: Some(Attribute::str(&format!("_spirv_tosa_{}", f.sym_name))),
        };
        let m = rw.create(module, spirv::ModuleOp::state(spirv::ModuleOpParts { region: mbody, __lifetime: core::marker::PhantomData }, vec![NamedAttr { name: "spirv.target_env".into(), value: Some(target) }], None));
        let mregion = rw.ssa().regions(m)[0];
        let block = rw.create_block(mregion, &[]);
        rw.set_start(block);
        let gbody = rw.modify(op, |s| s.create_region());
        let graph = spirv::GraphARMOp {
            function_type: Attribute::Type(Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results }))),
            arg_attrs: normalize_abi(f.arg_attrs.as_ref(), ni, 0),
            res_attrs: normalize_abi(f.res_attrs.as_ref(), nr, ni),
            entry_point: Some(Attribute::Bool(true)),
            sym_name: Attribute::str(&f.sym_name),
        };
        let g = rw.create(graph, spirv::GraphARMOp::state(spirv::GraphARMOpParts { body: gbody, __lifetime: core::marker::PhantomData }, attrs, None));
        let into = rw.ssa().regions(g)[0];
        rw.inline_region(region, into, 0);
        if let Some(&entry) = rw.ssa().blocks(into).first()
            && rw.convert_block_args_by(entry, |t| tc.convert(t)).is_none()
        {
            return false;
        }
        rw.erase_op(op);
        true
    }
}

/// upstream's `ReturnGraphOutputConvert`: func.return as spirv.ARM.GraphOutputs
pub struct ReturnToGraphOutputs;

impl<'a, O: TosaSpirvRegistry<'a>> Pattern<'a, O> for ReturnToGraphOutputs {
    const NAME: &'static str = "ReturnGraphOutputConvert";

    fn matches(op: &O) -> bool {
        Contains::<func::Return<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = TosaTypes::at(rw.ssa(), op);
        let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
        rw.set_before(op);
        let Some(value) = converted(rw, &tc, &operands) else { return false };
        let value_ty = value.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        rw.replace_with(op, spirv::GraphOutputsARMOp::default(), spirv::GraphOutputsARMOp::state(spirv::GraphOutputsARMOpParts { value, value_ty }, Vec::new(), None));
        true
    }
}

/// The tosa ops that are one SPIR-V Tosa op each (upstream's `TosaOpConvert` list), the operands and
/// properties by name
fn one_to_one<'a, O: TosaSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &TosaTypes, op: OpId) -> Option<bool> {
    if rw.ssa().is::<tosa::ArgMaxOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ArgMaxOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaArgMaxOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaArgMaxOp { axis: t.axis.clone(), nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaArgMaxOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::AvgPool2dOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::AvgPool2dOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaAvgPool2DOpParts { input: *g0.first()?, input_zp: *g1.first()?, output_zp: *g2.first()?, input_ty: ty(rw, *g0.first()?), input_zp_ty: ty(rw, *g1.first()?), output_zp_ty: ty(rw, *g2.first()?), output };
        let v = rw.put(spirv::TosaAvgPool2DOp { kernel: i32_tensor(Some(&t.kernel))?, stride: i32_tensor(Some(&t.stride))?, pad: i32_tensor(Some(&t.pad))?, acc_type: acc_type(Some(&t.acc_type))? }, spirv::TosaAvgPool2DOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::Conv2DOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::Conv2DOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let g4 = group(rw, tc, op, 4)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaConv2DOpParts { input: *g0.first()?, weight: *g1.first()?, bias: *g2.first()?, input_zp: *g3.first()?, weight_zp: *g4.first()?, input_ty: ty(rw, *g0.first()?), weight_ty: ty(rw, *g1.first()?), bias_ty: ty(rw, *g2.first()?), input_zp_ty: ty(rw, *g3.first()?), weight_zp_ty: ty(rw, *g4.first()?), output };
        let v = rw.put(spirv::TosaConv2DOp { pad: i32_tensor(Some(&t.pad))?, stride: i32_tensor(Some(&t.stride))?, dilation: i32_tensor(Some(&t.dilation))?, acc_type: acc_type(Some(&t.acc_type))?, local_bound: flag(t.local_bound.as_ref()) }, spirv::TosaConv2DOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::Conv3DOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::Conv3DOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let g4 = group(rw, tc, op, 4)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaConv3DOpParts { input: *g0.first()?, weight: *g1.first()?, bias: *g2.first()?, input_zp: *g3.first()?, weight_zp: *g4.first()?, input_ty: ty(rw, *g0.first()?), weight_ty: ty(rw, *g1.first()?), bias_ty: ty(rw, *g2.first()?), input_zp_ty: ty(rw, *g3.first()?), weight_zp_ty: ty(rw, *g4.first()?), output };
        let v = rw.put(spirv::TosaConv3DOp { pad: i32_tensor(Some(&t.pad))?, stride: i32_tensor(Some(&t.stride))?, dilation: i32_tensor(Some(&t.dilation))?, acc_type: acc_type(Some(&t.acc_type))?, local_bound: flag(t.local_bound.as_ref()) }, spirv::TosaConv3DOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::DepthwiseConv2DOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::DepthwiseConv2DOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let g4 = group(rw, tc, op, 4)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaDepthwiseConv2DOpParts { input: *g0.first()?, weight: *g1.first()?, bias: *g2.first()?, input_zp: *g3.first()?, weight_zp: *g4.first()?, input_ty: ty(rw, *g0.first()?), weight_ty: ty(rw, *g1.first()?), bias_ty: ty(rw, *g2.first()?), input_zp_ty: ty(rw, *g3.first()?), weight_zp_ty: ty(rw, *g4.first()?), output };
        let v = rw.put(spirv::TosaDepthwiseConv2DOp { pad: i32_tensor(Some(&t.pad))?, stride: i32_tensor(Some(&t.stride))?, dilation: i32_tensor(Some(&t.dilation))?, acc_type: acc_type(Some(&t.acc_type))?, local_bound: flag(t.local_bound.as_ref()) }, spirv::TosaDepthwiseConv2DOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::MatMulOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::MatMulOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaMatMulOpParts { a: *g0.first()?, b: *g1.first()?, a_zp: *g2.first()?, b_zp: *g3.first()?, a_ty: ty(rw, *g0.first()?), b_ty: ty(rw, *g1.first()?), a_zp_ty: ty(rw, *g2.first()?), b_zp_ty: ty(rw, *g3.first()?), output };
        let v = rw.put(spirv::TosaMatMulOp::default(), spirv::TosaMatMulOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::MaxPool2dOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::MaxPool2dOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaMaxPool2DOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaMaxPool2DOp { kernel: i32_tensor(Some(&t.kernel))?, stride: i32_tensor(Some(&t.stride))?, pad: i32_tensor(Some(&t.pad))?, nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaMaxPool2DOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::TransposeConv2DOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::TransposeConv2DOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let g4 = group(rw, tc, op, 4)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaTransposeConv2DOpParts { input: *g0.first()?, weight: *g1.first()?, bias: *g2.first()?, input_zp: *g3.first()?, weight_zp: *g4.first()?, input_ty: ty(rw, *g0.first()?), weight_ty: ty(rw, *g1.first()?), bias_ty: ty(rw, *g2.first()?), input_zp_ty: ty(rw, *g3.first()?), weight_zp_ty: ty(rw, *g4.first()?), output };
        let v = rw.put(spirv::TosaTransposeConv2DOp { out_pad: i32_tensor(Some(&t.out_pad))?, stride: i32_tensor(Some(&t.stride))?, acc_type: acc_type(Some(&t.acc_type))?, local_bound: flag(t.local_bound.as_ref()) }, spirv::TosaTransposeConv2DOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ClampOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ClampOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaClampOpParts { input: *g0.first()?, output };
        let v = rw.put(spirv::TosaClampOp { min_val: t.min_val.clone(), max_val: t.max_val.clone(), nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaClampOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ErfOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ErfOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaErfOpParts { input: *g0.first()?, output };
        let v = rw.put(spirv::TosaErfOp::default(), spirv::TosaErfOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::SigmoidOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::SigmoidOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaSigmoidOpParts { input: *g0.first()?, output };
        let v = rw.put(spirv::TosaSigmoidOp::default(), spirv::TosaSigmoidOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::TanhOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::TanhOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaTanhOpParts { input: *g0.first()?, output };
        let v = rw.put(spirv::TosaTanhOp::default(), spirv::TosaTanhOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::AddOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::AddOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaAddOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaAddOp::default(), spirv::TosaAddOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ArithmeticRightShiftOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ArithmeticRightShiftOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaArithmeticRightShiftOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaArithmeticRightShiftOp { round: t.round.clone() }, spirv::TosaArithmeticRightShiftOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::BitwiseAndOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::BitwiseAndOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaBitwiseAndOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaBitwiseAndOp::default(), spirv::TosaBitwiseAndOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::BitwiseOrOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::BitwiseOrOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaBitwiseOrOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaBitwiseOrOp::default(), spirv::TosaBitwiseOrOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::BitwiseXorOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::BitwiseXorOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaBitwiseXorOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaBitwiseXorOp::default(), spirv::TosaBitwiseXorOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::IntDivOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::IntDivOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaIntDivOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaIntDivOp::default(), spirv::TosaIntDivOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogicalAndOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogicalAndOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogicalAndOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaLogicalAndOp::default(), spirv::TosaLogicalAndOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogicalLeftShiftOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogicalLeftShiftOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogicalLeftShiftOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaLogicalLeftShiftOp::default(), spirv::TosaLogicalLeftShiftOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogicalRightShiftOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogicalRightShiftOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogicalRightShiftOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaLogicalRightShiftOp::default(), spirv::TosaLogicalRightShiftOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogicalOrOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogicalOrOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogicalOrOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaLogicalOrOp::default(), spirv::TosaLogicalOrOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogicalXorOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogicalXorOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogicalXorOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaLogicalXorOp::default(), spirv::TosaLogicalXorOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::MaximumOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::MaximumOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaMaximumOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaMaximumOp { nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaMaximumOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::MinimumOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::MinimumOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaMinimumOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaMinimumOp { nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaMinimumOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::MulOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::MulOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaMulOpParts { input1: *g0.first()?, input2: *g1.first()?, shift: *g2.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), shift_ty: ty(rw, *g2.first()?), output };
        let v = rw.put(spirv::TosaMulOp::default(), spirv::TosaMulOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::PowOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::PowOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaPowOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaPowOp::default(), spirv::TosaPowOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::SubOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::SubOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaSubOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaSubOp::default(), spirv::TosaSubOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::TableOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::TableOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaTableOpParts { input1: *g0.first()?, table: *g1.first()?, input1_ty: ty(rw, *g0.first()?), table_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaTableOp::default(), spirv::TosaTableOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::AbsOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::AbsOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaAbsOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaAbsOp::default(), spirv::TosaAbsOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::BitwiseNotOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::BitwiseNotOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaBitwiseNotOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaBitwiseNotOp::default(), spirv::TosaBitwiseNotOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::CeilOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::CeilOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaCeilOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaCeilOp::default(), spirv::TosaCeilOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ClzOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ClzOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaClzOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaClzOp::default(), spirv::TosaClzOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::CosOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::CosOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaCosOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaCosOp::default(), spirv::TosaCosOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ExpOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ExpOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaExpOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaExpOp::default(), spirv::TosaExpOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::FloorOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::FloorOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaFloorOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaFloorOp::default(), spirv::TosaFloorOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaLogOp::default(), spirv::TosaLogOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::LogicalNotOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::LogicalNotOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaLogicalNotOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaLogicalNotOp::default(), spirv::TosaLogicalNotOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::NegateOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::NegateOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaNegateOpParts { input1: *g0.first()?, input1_zp: *g1.first()?, output_zp: *g2.first()?, input1_zp_ty: ty(rw, *g1.first()?), output_zp_ty: ty(rw, *g2.first()?), output };
        let v = rw.put(spirv::TosaNegateOp::default(), spirv::TosaNegateOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReciprocalOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReciprocalOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReciprocalOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaReciprocalOp::default(), spirv::TosaReciprocalOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::RsqrtOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::RsqrtOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaRsqrtOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaRsqrtOp::default(), spirv::TosaRsqrtOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::SinOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::SinOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaSinOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaSinOp::default(), spirv::TosaSinOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::SelectOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::SelectOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaSelectOpParts { condition: *g0.first()?, true_value: *g1.first()?, false_value: *g2.first()?, condition_ty: ty(rw, *g0.first()?), true_value_ty: ty(rw, *g1.first()?), false_value_ty: ty(rw, *g2.first()?), output };
        let v = rw.put(spirv::TosaSelectOp::default(), spirv::TosaSelectOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::EqualOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::EqualOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaEqualOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaEqualOp::default(), spirv::TosaEqualOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::GreaterOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::GreaterOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaGreaterOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaGreaterOp::default(), spirv::TosaGreaterOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::GreaterEqualOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::GreaterEqualOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaGreaterEqualOpParts { input1: *g0.first()?, input2: *g1.first()?, input1_ty: ty(rw, *g0.first()?), input2_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaGreaterEqualOp::default(), spirv::TosaGreaterEqualOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReduceAllOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReduceAllOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReduceAllOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaReduceAllOp { axis: t.axis.clone() }, spirv::TosaReduceAllOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReduceAnyOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReduceAnyOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReduceAnyOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaReduceAnyOp { axis: t.axis.clone() }, spirv::TosaReduceAnyOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReduceMaxOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReduceMaxOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReduceMaxOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaReduceMaxOp { axis: t.axis.clone(), nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaReduceMaxOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReduceMinOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReduceMinOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReduceMinOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaReduceMinOp { axis: t.axis.clone(), nan_mode: nan_mode(t.nan_mode.as_ref()) }, spirv::TosaReduceMinOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReduceProductOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReduceProductOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReduceProductOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaReduceProductOp { axis: t.axis.clone() }, spirv::TosaReduceProductOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReduceSumOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReduceSumOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReduceSumOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaReduceSumOp { axis: t.axis.clone() }, spirv::TosaReduceSumOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::PadOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::PadOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaPadOpParts { input1: *g0.first()?, padding: *g1.first()?, pad_const: *g2.first()?, input1_ty: ty(rw, *g0.first()?), padding_ty: ty(rw, *g1.first()?), pad_const_ty: ty(rw, *g2.first()?), output };
        let v = rw.put(spirv::TosaPadOp::default(), spirv::TosaPadOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReshapeOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReshapeOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReshapeOpParts { input1: *g0.first()?, shape: *g1.first()?, input1_ty: ty(rw, *g0.first()?), shape_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaReshapeOp::default(), spirv::TosaReshapeOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ReverseOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ReverseOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaReverseOpParts { input1: *g0.first()?, output };
        let v = rw.put(spirv::TosaReverseOp { axis: t.axis.clone() }, spirv::TosaReverseOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::SliceOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::SliceOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaSliceOpParts { input1: *g0.first()?, start: *g1.first()?, size: *g2.first()?, input1_ty: ty(rw, *g0.first()?), start_ty: ty(rw, *g1.first()?), size_ty: ty(rw, *g2.first()?), output };
        let v = rw.put(spirv::TosaSliceOp::default(), spirv::TosaSliceOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::TileOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::TileOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaTileOpParts { input1: *g0.first()?, multiples: *g1.first()?, input1_ty: ty(rw, *g0.first()?), multiples_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaTileOp::default(), spirv::TosaTileOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::TransposeOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::TransposeOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaTransposeOpParts { input1: *g0.first()?, input1_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaTransposeOp { perms: i32_tensor(Some(&t.perms))? }, spirv::TosaTransposeOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::GatherOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::GatherOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaGatherOpParts { values: *g0.first()?, indices: *g1.first()?, values_ty: ty(rw, *g0.first()?), indices_ty: ty(rw, *g1.first()?), output };
        let v = rw.put(spirv::TosaGatherOp::default(), spirv::TosaGatherOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ScatterOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ScatterOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaScatterOpParts { values_in: *g0.first()?, indices: *g1.first()?, input: *g2.first()?, indices_ty: ty(rw, *g1.first()?), input_ty: ty(rw, *g2.first()?), values_out: output };
        let v = rw.put(spirv::TosaScatterOp::default(), spirv::TosaScatterOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::ResizeOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::ResizeOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaResizeOpParts { input: *g0.first()?, scale: *g1.first()?, offset: *g2.first()?, border: *g3.first()?, input_ty: ty(rw, *g0.first()?), scale_ty: ty(rw, *g1.first()?), offset_ty: ty(rw, *g2.first()?), border_ty: ty(rw, *g3.first()?), output };
        let v = rw.put(spirv::TosaResizeOp { mode: enum_case("TosaExtResizeModeType", Some(&t.mode))? }, spirv::TosaResizeOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::RescaleOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::RescaleOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let g1 = group(rw, tc, op, 1)?;
        let g2 = group(rw, tc, op, 2)?;
        let g3 = group(rw, tc, op, 3)?;
        let g4 = group(rw, tc, op, 4)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaRescaleOpParts { input: *g0.first()?, multiplier: *g1.first()?, shift: *g2.first()?, input_zp: *g3.first()?, output_zp: *g4.first()?, input_ty: ty(rw, *g0.first()?), multiplier_ty: ty(rw, *g1.first()?), shift_ty: ty(rw, *g2.first()?), input_zp_ty: ty(rw, *g3.first()?), output_zp_ty: ty(rw, *g4.first()?), output };
        let v = rw.put(spirv::TosaRescaleOp { scale32: t.scale32.clone(), rounding_mode: enum_case("TosaExtRoundingModeType", Some(&t.rounding_mode))?, per_channel: t.per_channel.clone(), input_unsigned: t.input_unsigned.clone(), output_unsigned: t.output_unsigned.clone() }, spirv::TosaRescaleOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if rw.ssa().is::<tosa::CastOp<'a>>(op) {
        let t = rw.ssa().get::<tosa::CastOp<'a>>(op).cloned()?;
        let _ = &t;
        let g0 = group(rw, tc, op, 0)?;
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let parts = spirv::TosaCastOpParts { input: *g0.first()?, input_ty: ty(rw, *g0.first()?), output };
        let v = rw.put(spirv::TosaCastOp::default(), spirv::TosaCastOp::state(parts, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    None
}

/// Operand group `g` of `op`, each of the type `tc` makes of it
fn group<'a, O: TosaSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &TosaTypes, op: OpId, g: usize) -> Option<Vec<ValueId>> {
    let vs: Vec<ValueId> = rw.ssa().operand_group(op, g).to_vec();
    converted(rw, tc, &vs)
}

fn ty<'a, O: TosaSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, v: ValueId) -> Type<'a> {
    rw.ssa().value_type(v).clone()
}

/// The converted type of `op`'s result
fn result_type<'a, O: TosaSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, tc: &TosaTypes, op: OpId) -> Option<Type<'a>> {
    let r = *rw.ssa().results(op).first()?;
    tc.convert(rw.ssa().value_type(r))
}

/// The case of a tosa enum attribute (`#tosa.nan_mode<PROPAGATE>`, `PROPAGATE`) in CamelCase
/// (the SPIR-V TosaExt enum's of the same value: `Propagate`)
fn camel(a: &Attribute<'_>) -> Option<String> {
    let text = match a {
        Attribute::Extended { ext, .. } => String::from(ext.inner()?.trim()),
        Attribute::Str { lit, .. } => String::from(&**lit),
        other => format!("{other}"),
    };
    let word = text.rsplit([' ', '<']).next()?.trim_end_matches('>');
    Some(word.split('_').map(|w| {
        let mut c = w.chars();
        c.next().map(|f| format!("{}{}", f.to_ascii_uppercase(), c.as_str().to_ascii_lowercase())).unwrap_or_default()
    }).collect())
}

/// A `#spirv.<mnemonic>` attribute of SPIR-V enum `kind`'s case `case`
fn spirv_case<'a>(kind: &str, case: &str) -> Attribute<'a> {
    let mnemonic = mlirformat::spirv::enum_mnemonic(kind).unwrap_or(kind);
    Attribute::dialect(&format!("spirv.{mnemonic}"), &format!("<{case}>"))
}

/// A tosa enum attribute as the SPIR-V TosaExt `kind` of the same case
fn enum_case<'a>(kind: &str, a: Option<&Attribute<'a>>) -> Option<Attribute<'a>> {
    Some(spirv_case(kind, &camel(a?)?))
}

/// upstream's `getNanMode` (PROPAGATE where it has none)
fn nan_mode<'a>(a: Option<&Attribute<'a>>) -> Attribute<'a> {
    spirv_case("TosaExtNaNPropagationModeType", &a.and_then(camel).unwrap_or_else(|| String::from("Propagate")))
}

/// upstream's `getAccType`
fn acc_type<'a>(a: Option<&Attribute<'a>>) -> Option<Attribute<'a>> {
    let Attribute::Type(t) = a? else { return None };
    let case = match t {
        Type::Integer { width: 32, .. } => "INT32",
        Type::Integer { width: 48, .. } => "INT48",
        Type::Float(mlircontext::FloatKind::F16) => "FP16",
        Type::Float(mlircontext::FloatKind::F32) => "FP32",
        _ => return None,
    };
    Some(spirv_case("TosaExtAccType", case))
}

/// upstream's `getI32TensorArmAttr`: an i64 array as dense i32 elements of a 1-D arm tensor
fn i32_tensor<'a>(a: Option<&Attribute<'a>>) -> Option<Attribute<'a>> {
    let vs = a?.dense_values().or_else(|| a?.int_values())?;
    let ty: Type<'a> = SpirvType::TensorArm { shape: Some(vec![vs.len() as i64]), elem: Type::int(32).into() }.into();
    let values: Vec<Scalar> = if !vs.is_empty() && vs.iter().all(|v| *v == vs[0]) { vec![Scalar::Int(ApInt::new(32, i128::from(vs[0])))] } else { vs.iter().map(|v| Scalar::Int(ApInt::new(32, i128::from(*v)))).collect() };
    Some(Const { ty, values, elements: true }.into())
}

/// A unit / bool property as a bool (false where it has none)
fn flag<'a>(a: Option<&Attribute<'a>>) -> Attribute<'a> {
    Attribute::Bool(matches!(a, Some(Attribute::Unit | Attribute::Bool(true))))
}

/// The ops of more than one SPIR-V op, or none (upstream's concat split, FFT2d / RFFT2d, constants,
/// identity)
fn special<'a, O: TosaSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &TosaTypes, op: OpId) -> Option<bool> {
    let ssa = rw.ssa();
    if ssa.is::<tosa::IdentityOp<'a>>(op) {
        let g = group(rw, tc, op, 0)?;
        rw.replace_converted(op, &g);
        return Some(true);
    }
    // a constant: a graph constant where marked, else spirv.Constant of the converted values
    let values = ssa.get::<tosa::ConstOp<'a>>(op).map(|c| c.values.clone()).or_else(|| ssa.get::<tosa::ConstShapeOp<'a>>(op).map(|c| c.values.clone()));
    if let Some(values) = values {
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let id = rw.ssa().attrs(op).iter().find(|a| &*a.name == GRAPH_CONSTANT_ID).and_then(|a| a.value.clone());
        let v = if let Some(graph_constant_id) = id {
            rw.put(spirv::GraphConstantARMOp { graph_constant_id }, spirv::GraphConstantARMOp::state(spirv::GraphConstantARMOpParts { output }, Vec::new(), None))
        } else {
            let Ok(c) = Const::try_from(&values) else { return Some(false) };
            let Ok(SpirvType::TensorArm { elem, .. }) = SpirvType::try_from(&output) else { return Some(false) };
            let from = c.ty.element_type().clone();
            let converted = if from == *elem {
                c.map(output.clone(), Some)
            } else if let Type::Integer { width, .. } = &*elem {
                // upstream's convertDenseElementsAttr: integers sign-extended or truncated
                if c.values.is_empty() && from == Type::Index {
                    Some(Const { ty: output.clone(), values: vec![Scalar::Int(ApInt::new(*width, 1))], elements: true })
                } else {
                    c.map(output.clone(), |s| s.int().map(|i| Scalar::Int(ApInt::new(*width, i.signed()))))
                }
            } else {
                None
            };
            let Some(converted) = converted else { return Some(false) };
            let value: Attribute<'a> = converted.into();
            rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: output }, Vec::new(), None))
        };
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    // FFT2d / RFFT2d: a struct of the two outputs
    let fft = ssa.get::<tosa::FFT2dOp<'a>>(op).map(|f| (Some(f.inverse.clone()), flag(f.local_bound.as_ref())));
    let rfft = ssa.get::<tosa::RFFT2dOp<'a>>(op).map(|f| (None, flag(f.local_bound.as_ref())));
    if let Some((inverse, local_bound)) = fft.clone().or(rfft) {
        let results: Vec<ValueId> = ssa.results(op).to_vec();
        let Some(types) = results.iter().map(|r| tc.convert(rw.ssa().value_type(*r))).collect::<Option<Vec<_>>>() else { return Some(false) };
        let member = |t: &Type<'a>| mlirformat::spirv::SpirvMember { ty: t.clone(), offset: None, decorations: Vec::new() };
        let output: Type<'a> = SpirvType::Struct { name: None, members: Some(types.iter().map(member).collect()), decorations: Vec::new() }.into();
        let real = group(rw, tc, op, 0)?;
        let s = if let Some(inverse) = inverse {
            let imag = group(rw, tc, op, 1)?;
            let parts = spirv::TosaFFT2DOpParts { input_real: real[0], input_imag: imag[0], input_real_ty: ty(rw, real[0]), input_imag_ty: ty(rw, imag[0]), output: output.clone() };
            rw.put(spirv::TosaFFT2DOp { inverse, local_bound }, spirv::TosaFFT2DOp::state(parts, Vec::new(), None))
        } else {
            let parts = spirv::TosaRFFT2DOpParts { input_real: real[0], input_real_ty: ty(rw, real[0]), output: output.clone() };
            rw.put(spirv::TosaRFFT2DOp { local_bound }, spirv::TosaRFFT2DOp::state(parts, Vec::new(), None))
        };
        let extract = |rw: &mut Rewriter<'_, 'a, O>, i: usize| {
            let indices = Attribute::Array(vec![Attribute::integer(i as i128, Type::int(32))]);
            rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite: s, composite_ty: output.clone(), component: types[i].clone() }, Vec::new(), None))
        };
        let (a, b) = (extract(rw, 0), extract(rw, 1));
        rw.replace_converted(op, &[a, b]);
        return Some(true);
    }
    // a concat of more than 64 inputs: concats of 64 chained (upstream's splitConcat)
    if let Some(c) = ssa.get::<tosa::ConcatOp<'a>>(op).cloned()
        && ssa.operand_group(op, 0).len() > MAX_CONCAT_INPUTS
    {
        let Some(output) = result_type(rw, tc, op) else { return Some(false) };
        let Ok(SpirvType::TensorArm { shape: Some(rshape), elem }) = SpirvType::try_from(&output) else { return Some(false) };
        let axis = c.axis.int().ok()? as usize;
        let inputs = group(rw, tc, op, 0)?;
        let concat = |rw: &mut Rewriter<'_, 'a, O>, ins: Vec<ValueId>, out: Type<'a>| {
            let input1_ty = ins.iter().map(|v| ty(rw, *v)).collect();
            rw.put(spirv::TosaConcatOp { axis: c.axis.clone() }, spirv::TosaConcatOp::state(spirv::TosaConcatOpParts { input1: ins, input1_ty, output: out }, Vec::new(), None))
        };
        let mut shape = rshape.clone();
        *shape.get_mut(axis)? = 0;
        let mut pending: Vec<ValueId> = Vec::new();
        for (i, v) in inputs.iter().enumerate() {
            let Ok(SpirvType::TensorArm { shape: Some(s), .. }) = SpirvType::try_from(&ty(rw, *v)) else { return Some(false) };
            let d = *s.get(axis)?;
            shape[axis] = if d < 0 || shape[axis] < 0 { -1 } else { shape[axis] + d };
            pending.push(*v);
            if pending.len() != MAX_CONCAT_INPUTS || i == inputs.len() - 1 {
                continue;
            }
            let t: Type<'a> = SpirvType::TensorArm { shape: Some(shape.clone()), elem: elem.clone() }.into();
            let r = concat(rw, core::mem::take(&mut pending), t);
            pending.push(r);
        }
        let r = concat(rw, pending, output);
        rw.replace_converted(op, &[r]);
        return Some(true);
    }
    None
}

/// tosa's ops as SPIR-V Tosa ones
pub struct TosaOpsToSpirv;

impl<'a, O: TosaSpirvRegistry<'a>> Pattern<'a, O> for TosaOpsToSpirv {
    const NAME: &'static str = "TosaOpConvert";

    fn matches(op: &O) -> bool {
        mlirformat::Embed::<tosa::TosaDialect<'a>>::as_dialect(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = TosaTypes::at(rw.ssa(), op);
        rw.set_before(op);
        special(rw, &tc, op).or_else(|| one_to_one(rw, &tc, op)).unwrap_or(false)
    }
}

/// upstream's `encodeStringAsI8Array`: a string (a NUL where empty) as a spirv.Constant i8 array
fn i8_array<'a, O: TosaSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, text: &str) -> ValueId {
    let bytes: Vec<u8> = if text.is_empty() { vec![0] } else { text.bytes().collect() };
    let constant = SpirvType::array(bytes.len() as u32, Type::int(8), 0);
    let value = Attribute::Array(bytes.iter().map(|b| Attribute::integer(i128::from(*b as i8), Type::int(8))).collect());
    rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None))
}

/// upstream's `TosaCustomOpConvert`: each tosa.custom of a mapped domain as a
/// spirv.ExperimentalML.Call of the domain's opcode (its operator name and implementation attributes
/// as i8 arrays, then its inputs; several results through a struct). The option's map is the pass's,
/// so it runs before the patterns, on the types they will make
fn custom_ops<'a, O: TosaSpirvRegistry<'a>>(ssa: &mut SSA<'a, O>, root: OpId, map: &[(String, i64)]) -> Result<(), Error> {
    if map.is_empty() {
        return Ok(());
    }
    let ops: Vec<OpId> = ssa.preorder(root).filter(|o| ssa.is::<tosa::CustomOp<'a>>(*o)).collect();
    for op in ops {
        let tc = TosaTypes::at(ssa, op);
        let Some(c) = ssa.get::<tosa::CustomOp<'a>>(op).cloned() else { continue };
        let text = |a: &Attribute<'_>| match a {
            Attribute::Str { lit, .. } => String::from(&**lit),
            _ => String::new(),
        };
        // the last entry of a domain wins (upstream's StringMap filled in order)
        let Some(opcode) = map.iter().rev().find(|(d, _)| *d == text(&c.domain_name)).map(|(_, o)| *o) else { continue };
        let results: Vec<ValueId> = ssa.results(op).to_vec();
        if results.is_empty() {
            return Err(Error(String::from("'tosa.custom' op with mapped domain requires at least one result")));
        }
        let Some(types) = results.iter().map(|r| tc.convert(ssa.value_type(*r))).collect::<Option<Vec<_>>>() else { continue };
        let output: Type<'a> = if types.len() == 1 {
            types[0].clone()
        } else {
            SpirvType::Struct { name: None, members: Some(types.iter().map(|t| mlirformat::spirv::SpirvMember { ty: t.clone(), offset: None, decorations: Vec::new() }).collect()), decorations: Vec::new() }.into()
        };
        let inputs: Vec<ValueId> = ssa.operands(op).to_vec();
        let mut rw = Rewriter::new(ssa);
        rw.set_before(op);
        let Some(ins) = converted(&mut rw, &tc, &inputs) else { continue };
        let mut parameters = vec![i8_array(&mut rw, &text(&c.operator_name)), i8_array(&mut rw, &text(&c.implementation_attrs))];
        parameters.extend(ins);
        let parameters_ty = parameters.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let call = rw.put(spirv::ExperimentalMLCallOp { opcode: Attribute::integer(i128::from(opcode), Type::int(32)) }, spirv::ExperimentalMLCallOp::state(spirv::ExperimentalMLCallOpParts { parameters, parameters_ty, output: output.clone() }, Vec::new(), None));
        let vals: Vec<ValueId> = if types.len() == 1 {
            vec![call]
        } else {
            (0..types.len())
                .map(|i| {
                    let indices = Attribute::Array(vec![Attribute::integer(i as i128, Type::int(32))]);
                    rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite: call, composite_ty: output.clone(), component: types[i].clone() }, Vec::new(), None))
                })
                .collect()
        };
        rw.replace_converted(op, &vals);
    }
    Ok(())
}

/// The patterns
type PassPatterns = (FuncToGraph, (ReturnToGraphOutputs, (TosaOpsToSpirv, ())));

/// `tosa-to-spirv-tosa`, on any op
pub struct TosaToSpirvTosa;

impl<'a, O: TosaSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToSpirvTosa {
    const NAME: &'static str = "tosa-to-spirv-tosa";
    const OPTIONS: &'static [&'static str] = &["custom-op-domain-to-opcode"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        // option custom-op-domain-to-opcode: <domain>:<opcode> entries
        let mut map: Vec<(String, i64)> = Vec::new();
        for e in options.list("custom-op-domain-to-opcode") {
            let Some((d, o)) = e.trim().rsplit_once(':').filter(|(d, o)| !d.is_empty() && !o.is_empty()) else {
                return Err(Error(String::from("custom-op-domain-to-opcode: expected <domain>:<opcode>")));
            };
            let o = o.trim();
            let opcode = o.strip_prefix("0x").map_or_else(|| o.parse().ok(), |h| i64::from_str_radix(h, 16).ok()).filter(|v| i32::try_from(*v).is_ok());
            let Some(opcode) = opcode else { return Err(Error(String::from("invalid opcode in custom op domain mapping"))) };
            map.push((String::from(d), opcode));
        }
        // upstream's verifyGraphTargetEnv
        let env = TargetEnv::find(ssa, op).or_else(|| TargetEnv::parse(TOSA_TARGET_ENV)).unwrap_or_else(TargetEnv::default_env);
        if !(env.allows_cap("GraphARM") && env.allows_ext("SPV_ARM_graph") && env.allows_ext("SPV_ARM_tensors")) {
            return Err(Error(format!("'{}' op requires GraphARM capability and SPV_ARM_graph/SPV_ARM_tensors extensions in spirv.target_env", ssa.name(op))));
        }
        // verifyNoUnsupportedFuncOps / verifyGraphConstantIdAttrs
        for o in ssa.preorder(op) {
            if ssa.is::<func::Call<'a>>(o) || ssa.is::<func::CallIndirect<'a>>(o) {
                return Err(Error(format!("'{}' op is not supported in TOSA to SPIR-V Graph conversion; inline calls before running this pass", ssa.name(o))));
            }
            if ssa.is::<func::FuncOp<'a>>(o) {
                let mut p = ssa.parent_op(o);
                while let Some(x) = p {
                    if ssa.is::<func::FuncOp<'a>>(x) {
                        return Err(Error(String::from("'func.func' op nesting is not supported in TOSA to SPIR-V Graph conversion")));
                    }
                    p = ssa.parent_op(x);
                }
            }
            if (ssa.is::<tosa::ConstOp<'a>>(o) || ssa.is::<tosa::ConstShapeOp<'a>>(o))
                && let Some(a) = ssa.attrs(o).iter().find(|a| &*a.name == GRAPH_CONSTANT_ID).and_then(|a| a.value.as_ref())
                && !matches!(a, Attribute::Int { ty: Some(Type::Integer { width: 32, signedness: Signedness::Signless }), .. })
            {
                return Err(Error(format!("'{}' op requires `{GRAPH_CONSTANT_ID}` to be a signless i32 integer attribute", ssa.name(o))));
            }
        }
        custom_ops(ssa, op, &map)?;
        let patterns: Selection<'a, O, PassPatterns> = Selection::all();
        apply_type_conversion::<O, _, (IsOp<func::FuncOp<'a>>, (IsOp<func::Return<'a>>, ())), (InDialect<tosa::TosaDialect<'a>>, (IsOp<func::Call<'a>>, (IsOp<func::CallIndirect<'a>>, ())))>(ssa, op, &patterns)
    }
}
