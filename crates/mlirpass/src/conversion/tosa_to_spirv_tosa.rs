//! `tosa-to-spirv-tosa-mark-graph-constants` (upstream `TosaToSPIRVTosaConstants.cpp`): the used
//! `tosa.const` of more than 16 elements and `tosa.const_shape` of more than 32 marked
//! `grapharm.graph_constant_id` (in order from 0), for the TOSA-to-SPIR-V Graph conversion to make
//! them `spirv.ARM.GraphConstant`.
//!
//! `tosa-to-spirv-tosa` (upstream `TosaToSPIRVTosa*.cpp`): each func.func a `spirv.ARM.Graph`
//! entry point in a `spirv.module` of its own (`_spirv_tosa_<name>`, the target env given or a
//! TOSA one), its arguments and results given interface_var_abi bindings, its return the graph's
//! outputs; tensors as `!spirv.arm.tensor`, `!tosa.shape<N>` as a tensor of N i32, i4 / i48
//! widened to i8 / i64

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FunctionType, NamedAttr, OpId, ShapedKind, Signedness, Type, ValueId, SSA};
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

/// upstream's `constructTargetEnvAttrWithCapExtDefaults`
const TOSA_TARGET_ENV: &str = "#spirv.target_env<#spirv.vce<v1.5, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, BFloat16TypeKHR, Float8EXT, TensorsARM, GraphARM, ReplicatedCompositesEXT], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model, SPV_EXT_replicated_composites, SPV_KHR_bfloat16, SPV_EXT_float8, SPV_KHR_non_semantic_info]>, #spirv.resource_limits<>>";

/// The ops the patterns look at or make
pub(crate) trait TosaSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<tosa::TosaDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<func::CallIndirect<'a>> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GraphARMOp<'a>> + Contains<spirv::GraphOutputsARMOp<'a>>
{
}

impl<'a, O> TosaSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<tosa::TosaDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<func::CallIndirect<'a>> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GraphARMOp<'a>> + Contains<spirv::GraphOutputsARMOp<'a>>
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

/// The patterns (tosa's ops to join)
type PassPatterns = (FuncToGraph, (ReturnToGraphOutputs, ()));

/// `tosa-to-spirv-tosa`, on any op
pub struct TosaToSpirvTosa;

impl<'a, O: TosaSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToSpirvTosa {
    const NAME: &'static str = "tosa-to-spirv-tosa";
    const OPTIONS: &'static [&'static str] = &["custom-op-domain-to-opcode"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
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
        let patterns: Selection<'a, O, PassPatterns> = Selection::all();
        apply_type_conversion::<O, _, (IsOp<func::FuncOp<'a>>, (IsOp<func::Return<'a>>, ())), (InDialect<tosa::TosaDialect<'a>>, (IsOp<func::Call<'a>>, (IsOp<func::CallIndirect<'a>>, ())))>(ssa, op, &patterns)
    }
}
