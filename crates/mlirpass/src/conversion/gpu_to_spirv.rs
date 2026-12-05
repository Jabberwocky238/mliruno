//! `convert-gpu-to-spirv` (upstream `GPUToSPIRV.cpp` and `GPUToSPIRVPass.cpp`): each gpu.module
//! cloned (into itself on a kernel target, before it on a shader one), its memref memory spaces
//! made storage classes, the clone made a `spirv.module` (`__spv__<name>`) whose ops convert in
//! full with scf's, arith's, memref's, func's and vector's patterns; kernel gpu.funcs as entry
//! point spirv.funcs (their ABI attributes), launch configuration ops as builtin variables,
//! returns, barriers; on a kernel target the original gpu.funcs left as empty func.func kernels

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FunctionType, Mapping, NamedAttr, OpId, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{builtin, func, gpu, spirv};
use moremath::Executor;

use super::arith_to_spirv::ArithSpirvRegistry;
use super::func_to_spirv::FuncSpirvRegistry;
use super::index_to_spirv::IndexSpirvRegistry;
use super::memref_to_spirv::MemrefSpirvRegistry;
use super::scf_to_spirv::ScfSpirvRegistry;
use super::ub_to_spirv::UbSpirvRegistry;
use super::vector_to_spirv::VectorSpirvRegistry;
use crate::dialects::{map_memref_storage, SpirvConfig, SpirvDefaults, SpirvTypes, TargetEnv};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, BothPatterns, EveryOp, Except, InDialect, IsOp, Pattern, Rewriter, Selection};
use crate::symbols::{is_symbol_table, sym_name};

/// The ops the patterns look at or make
pub(crate) trait GpuSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<spirv::SpirvDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>>
    + Contains<gpu::GPUModuleOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::ReturnOp<'a>> + Contains<gpu::BarrierOp<'a>> + Contains<gpu::InitializeNamedBarrierOp<'a>> + Contains<gpu::ThreadIdOp<'a>> + Contains<gpu::BlockIdOp<'a>> + Contains<gpu::GridDimOp<'a>> + Contains<gpu::BlockDimOp<'a>> + Contains<gpu::GlobalIdOp<'a>> + Contains<gpu::SubgroupIdOp<'a>> + Contains<gpu::NumSubgroupsOp<'a>> + Contains<gpu::SubgroupSizeOp<'a>> + Contains<gpu::LaneIdOp<'a>>
    + Contains<spirv::ModuleOp<'a>> + Contains<spirv::FuncOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ControlBarrierOp<'a>> + Contains<spirv::MemoryNamedBarrierOp<'a>> + Contains<spirv::NamedBarrierInitializeOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::ConstantOp<'a>>
{
}

impl<'a, O> GpuSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<spirv::SpirvDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>>
        + Contains<gpu::GPUModuleOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::ReturnOp<'a>> + Contains<gpu::BarrierOp<'a>> + Contains<gpu::InitializeNamedBarrierOp<'a>> + Contains<gpu::ThreadIdOp<'a>> + Contains<gpu::BlockIdOp<'a>> + Contains<gpu::GridDimOp<'a>> + Contains<gpu::BlockDimOp<'a>> + Contains<gpu::GlobalIdOp<'a>> + Contains<gpu::SubgroupIdOp<'a>> + Contains<gpu::NumSubgroupsOp<'a>> + Contains<gpu::SubgroupSizeOp<'a>> + Contains<gpu::LaneIdOp<'a>>
        + Contains<spirv::ModuleOp<'a>> + Contains<spirv::FuncOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ControlBarrierOp<'a>> + Contains<spirv::MemoryNamedBarrierOp<'a>> + Contains<spirv::NamedBarrierInitializeOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::ConstantOp<'a>>
{
}

/// A discardable attribute of `op`
fn discardable<'a, O: GpuSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    ssa.attrs(op).iter().find(|a| &*a.name == name).and_then(|a| a.value.clone())
}

/// The x / y / z of a `#gpu<dim ..>`
fn dimension(a: &Attribute<'_>) -> Option<i64> {
    let Attribute::Extended { ext, .. } = a else { return None };
    let body = ext.inner().unwrap_or("");
    Some(match body.trim().rsplit(' ').next()? {
        "x" => 0,
        "y" => 1,
        "z" => 2,
        _ => return None,
    })
}

/// upstream's `getOrInsertBuiltinVariable` and `getBuiltinVariableValue`: the value of builtin
/// variable `builtin` (a vector of 3 `ty`s, or one) loaded before `op`, the variable made at the
/// start of the nearest symbol table where it has none
fn builtin_value<'a, O: GpuSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, builtin: &str, ty: &Type<'a>) -> Option<ValueId> {
    let ssa = rw.ssa();
    let mut at = ssa.parent_op(op);
    while let Some(o) = at {
        if is_symbol_table(ssa, o) {
            break;
        }
        at = ssa.parent_op(o);
    }
    let table = at?;
    let body = *ssa.blocks(*ssa.regions(table).first()?).first()?;
    let vector = matches!(builtin, "NumWorkgroups" | "WorkgroupSize" | "WorkgroupId" | "LocalInvocationId" | "GlobalInvocationId");
    let pointee = if vector { Type::vector(&[3], &[false], ty.clone()) } else { ty.clone() };
    let pointer = SpirvType::ptr(pointee.clone(), "Input");
    let existing = ssa.block_ops(body).find(|v| ssa.get::<spirv::GlobalVariableOp<'a>>(*v).is_some_and(|g| matches!(&g.built_in, Some(Attribute::Str { lit, .. }) if &**lit == builtin)));
    let name = match existing {
        Some(v) => sym_name(ssa, v)?,
        None => {
            let name = format!("__builtin__{builtin}__");
            rw.set_start(body);
            let var = spirv::GlobalVariableOp { type_: Attribute::Type(pointer.clone()), sym_name: Attribute::str(&name), built_in: Some(Attribute::str(builtin)), ..Default::default() };
            rw.create(var, spirv::GlobalVariableOp::state(spirv::GlobalVariableOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
            name
        }
    };
    rw.set_before(op);
    let addr = rw.put(spirv::AddressOfOp { variable: Attribute::SymbolRef(vec![name.into()]) }, spirv::AddressOfOp::state(spirv::AddressOfOpParts { pointer: pointer.clone() }, Vec::new(), None));
    Some(rw.put(spirv::LoadOp::default(), spirv::LoadOp::state(spirv::LoadOpParts { ptr: addr, ptr_ty: pointer, value: pointee }, Vec::new(), None)))
}

/// The `spirv.entry_point_abi` workgroup size of the function around `op`
fn local_workgroup_size<'a, O: GpuSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<i64>> {
    let mut at = ssa.parent_op(op);
    while let Some(o) = at {
        if ssa.is::<spirv::FuncOp<'a>>(o) || ssa.is::<gpu::Func<'a>>(o) || ssa.is::<func::FuncOp<'a>>(o) {
            let Some(Attribute::Extended { ext, .. }) = discardable(ssa, o, "spirv.entry_point_abi") else { return None };
            let body = ext.inner()?;
            let w = body.split("workgroup_size").nth(1)?;
            let list = w.split_once('[')?.1.split_once(']')?.0;
            return list.split(',').map(|x| x.trim().parse().ok()).collect();
        }
        at = ssa.parent_op(o);
    }
    None
}

/// upstream's `needsInterfaceVarABIAttrs`: a shader target (its first of Kernel / Shader)
fn needs_abi(env: &TargetEnv) -> bool {
    env.given_caps.iter().find_map(|c| match &**c {
        "Kernel" => Some(false),
        "Shader" => Some(true),
        _ => None,
    }) == Some(true)
}

/// upstream's `GPUFuncOpConversion` / `lowerAsEntryFunction`: a kernel gpu.func as an entry point
/// spirv.func of the converted signature
fn kernel_func<'a, O: GpuSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(f) = ssa.get::<gpu::Func<'a>>(op).cloned() else { return false };
    if !f.kernel {
        return false;
    }
    let Type::Function(fty) = &f.function_type else { return false };
    if !fty.results.is_empty() {
        return false;
    }
    let Some(name) = sym_name(ssa, op) else { return false };
    let arg_abi = |i: usize| -> Option<Attribute<'a>> {
        let Some(Attribute::Array(ds)) = &f.arg_attrs else { return None };
        let Some(Attribute::Dict(d)) = ds.get(i) else { return None };
        d.iter().find(|a| &*a.name == "spirv.interface_var_abi").and_then(|a| a.value.clone())
    };
    let n = fty.inputs.len();
    let given = (0..n).any(|i| arg_abi(i).is_some());
    let abis: Vec<Attribute<'a>> = if needs_abi(&tc.env) && !given {
        fty.inputs
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let sc = if matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_)) { ", StorageBuffer" } else { "" };
                Attribute::dialect("spirv.interface_var_abi", &format!("<(0, {i}){sc}>"))
            })
            .collect()
    } else if given {
        let Some(v) = (0..n).map(arg_abi).collect::<Option<Vec<_>>>() else { return false };
        v
    } else {
        Vec::new()
    };
    if discardable(ssa, op, "spirv.entry_point_abi").is_none() {
        return false;
    }
    let Some(inputs) = fty.inputs.iter().map(|t| tc.convert(t)).collect::<Option<Vec<_>>>() else { return false };
    // the argument attributes, each with its interface_var_abi
    let arg_attrs = if abis.is_empty() {
        f.arg_attrs.clone()
    } else {
        let dicts: Vec<Attribute<'a>> = (0..n)
            .map(|i| {
                let mut d: Vec<NamedAttr<'a>> = match &f.arg_attrs {
                    Some(Attribute::Array(ds)) => match ds.get(i) {
                        Some(Attribute::Dict(d)) => d.iter().filter(|a| &*a.name != "spirv.interface_var_abi").cloned().collect(),
                        _ => Vec::new(),
                    },
                    _ => Vec::new(),
                };
                d.push(NamedAttr { name: "spirv.interface_var_abi".into(), value: Some(abis[i].clone()) });
                d.sort_by(|a, b| a.name.cmp(&b.name));
                Attribute::Dict(d)
            })
            .collect();
        Some(Attribute::Array(dicts))
    };
    let attrs: Vec<NamedAttr<'a>> = ssa.attrs(op).iter().filter(|a| &*a.name != "gpu.kernel").cloned().collect();
    let region = ssa.regions(op)[0];
    rw.set_before(op);
    let body = rw.modify(op, |s| s.create_region());
    let new_ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results: Vec::new() }));
    let new_op = spirv::FuncOp { function_type: Attribute::Type(new_ty), arg_attrs, res_attrs: f.res_attrs.clone(), sym_name: Attribute::str(&name), function_control: Attribute::dialect("spirv.function_control", "<None>"), ..Default::default() };
    let new = rw.create(new_op, spirv::FuncOp::state(spirv::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None));
    let into = rw.ssa().regions(new)[0];
    rw.inline_region(region, into, 0);
    if let Some(&entry) = rw.ssa().blocks(into).first()
        && rw.convert_block_args_by(entry, |t| tc.convert(t)).is_none()
    {
        return false;
    }
    rw.erase_op(op);
    true
}

/// Lowers gpu op `op` on the type converter `tc`
fn lower<'a, O: GpuSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    if ssa.is::<gpu::Func<'a>>(op) {
        return kernel_func(rw, tc, op);
    }
    rw.set_before(op);
    let ssa = rw.ssa();
    if ssa.is::<gpu::ReturnOp<'a>>(op) {
        if !ssa.operands(op).is_empty() {
            return false;
        }
        rw.replace_with(op, spirv::ReturnOp::default(), spirv::ReturnOp::state(spirv::ReturnOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        return true;
    }
    if let Some(b) = ssa.get::<gpu::BarrierOp<'a>>(op) {
        let scope = match &b.scope {
            Some(Attribute::Extended { ext, .. }) => String::from(ext.inner().unwrap_or("workgroup").trim()),
            _ => String::from("workgroup"),
        };
        let exec = match scope.as_str() {
            "subgroup" => "Subgroup",
            "workgroup" => "Workgroup",
            _ => return false,
        };
        let memory_scope = Attribute::dialect("spirv.scope", "<Workgroup>");
        let memory_semantics = Attribute::dialect("spirv.memory_semantics", "<AcquireRelease|WorkgroupMemory>");
        let named: Vec<ValueId> = ssa.operands(op).to_vec();
        if let Some(&nb) = named.first() {
            let Some(to) = tc.convert(rw.ssa().value_type(nb)) else { return false };
            let named_barrier = rw.materialize(nb, to.clone());
            rw.create(spirv::MemoryNamedBarrierOp { memory_scope, memory_semantics }, spirv::MemoryNamedBarrierOp::state(spirv::MemoryNamedBarrierOpParts { named_barrier, named_barrier_ty: to }, Vec::new(), None));
            rw.erase_op(op);
        } else {
            rw.replace_with(op, spirv::ControlBarrierOp { execution_scope: Attribute::dialect("spirv.scope", &format!("<{exec}>")), memory_scope, memory_semantics }, spirv::ControlBarrierOp::state(spirv::ControlBarrierOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        }
        return true;
    }
    if ssa.is::<gpu::InitializeNamedBarrierOp<'a>>(op) {
        let c = ssa.operand(op, 0);
        let Some(to) = tc.convert(ssa.value_type(c)) else { return false };
        let subgroup_count = rw.materialize(c, to.clone());
        let result: Type<'a> = SpirvType::NamedBarrier.into();
        let v = rw.put(spirv::NamedBarrierInitializeOp::default(), spirv::NamedBarrierInitializeOp::state(spirv::NamedBarrierInitializeOpParts { subgroup_count, subgroup_count_ty: to, result }, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return true;
    }
    let index = tc.index();
    let i32t = Type::int(32);
    // the launch configuration of three dimensions
    let three = if let Some(o) = ssa.get::<gpu::ThreadIdOp<'a>>(op) {
        Some(("LocalInvocationId", o.dimension.clone()))
    } else if let Some(o) = ssa.get::<gpu::BlockIdOp<'a>>(op) {
        Some(("WorkgroupId", o.dimension.clone()))
    } else if let Some(o) = ssa.get::<gpu::GridDimOp<'a>>(op) {
        Some(("NumWorkgroups", o.dimension.clone()))
    } else if let Some(o) = ssa.get::<gpu::BlockDimOp<'a>>(op) {
        Some(("WorkgroupSize", o.dimension.clone()))
    } else {
        ssa.get::<gpu::GlobalIdOp<'a>>(op).map(|o| ("GlobalInvocationId", o.dimension.clone()))
    };
    if let Some((builtin, dim)) = three {
        let Some(d) = dimension(&dim) else { return false };
        // WorkGroupSizeConversion (benefit 10): the entry point's workgroup size
        if builtin == "WorkgroupSize"
            && let Some(sizes) = local_workgroup_size(rw.ssa(), op)
            && let Some(&size) = sizes.get(d as usize)
        {
            let Some(t) = tc.convert(&Type::Index) else { return false };
            let v = rw.put(spirv::ConstantOp { value: Attribute::integer(i128::from(size), t.clone()) }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: t }, Vec::new(), None));
            rw.replace_converted(op, &[v]);
            return true;
        }
        let shader = tc.env.allows_cap("Shader");
        let bt = if shader { i32t.clone() } else { index.clone() };
        let Some(vector) = builtin_value(rw, op, builtin, &bt) else { return false };
        let composite_ty = rw.ssa().value_type(vector).clone();
        let indices = Attribute::Array(vec![Attribute::integer(i128::from(d), Type::int(32))]);
        let mut v = rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite: vector, composite_ty, component: bt.clone() }, Vec::new(), None));
        if shader && bt != index {
            v = rw.put(spirv::UConvertOp::default(), spirv::UConvertOp::state(spirv::UConvertOpParts { operand: v, operand_ty: bt, result: index }, Vec::new(), None));
        }
        rw.replace_converted(op, &[v]);
        return true;
    }
    let single = if ssa.is::<gpu::SubgroupIdOp<'a>>(op) {
        Some("SubgroupId")
    } else if ssa.is::<gpu::NumSubgroupsOp<'a>>(op) {
        Some("NumSubgroups")
    } else if ssa.is::<gpu::SubgroupSizeOp<'a>>(op) {
        Some("SubgroupSize")
    } else if ssa.is::<gpu::LaneIdOp<'a>>(op) {
        Some("SubgroupLocalInvocationId")
    } else {
        None
    };
    if let Some(builtin) = single {
        let Some(mut v) = builtin_value(rw, op, builtin, &i32t) else { return false };
        if i32t != index {
            v = rw.put(spirv::UConvertOp::default(), spirv::UConvertOp::state(spirv::UConvertOpParts { operand: v, operand_ty: i32t, result: index }, Vec::new(), None));
        }
        rw.replace_converted(op, &[v]);
        return true;
    }
    false
}

/// The lowering of gpu's ops (in a converted module), on options `C`
pub struct GpuToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: GpuSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for GpuToSpirv<C> {
    const NAME: &'static str = "GpuToSpirv";

    fn matches(op: &O) -> bool {
        Contains::<gpu::Func<'a>>::as_op(op).is_some()
            || Contains::<gpu::ReturnOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::BarrierOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::InitializeNamedBarrierOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::ThreadIdOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::BlockIdOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::GridDimOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::BlockDimOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::GlobalIdOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupIdOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::NumSubgroupsOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupSizeOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::LaneIdOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, &tc, op)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (GpuToSpirv<C>, ());

/// The patterns upstream's pass runs (WMMA's to join)
type PassPatterns<C> = BothPatterns<PatternsOf<C>, BothPatterns<super::scf_to_spirv::PatternsOf<C>, BothPatterns<super::arith_to_spirv::PatternsOf<C>, BothPatterns<super::memref_to_spirv::PatternsOf<C>, BothPatterns<super::func_to_spirv::PatternsOf<C>, super::vector_to_spirv::PatternsOf<C>>>>>>;

/// The `#spirv.target_env` among a gpu.module's targets
fn target_in_targets<'a, O: GpuSpirvRegistry<'a>>(ssa: &SSA<'a, O>, m: OpId) -> Option<Attribute<'a>> {
    let targets = ssa.get::<gpu::GPUModuleOp<'a>>(m)?.targets.clone();
    let Some(Attribute::Array(ts)) = targets else { return None };
    ts.into_iter().find(|t| matches!(t, Attribute::Extended { ext, .. } if ext.name == "spirv.target_env"))
}

/// upstream's `lookupTargetEnvOrDefault` of the pass: a gpu.module's targets first
fn module_env<'a, O: GpuSpirvRegistry<'a>>(ssa: &SSA<'a, O>, m: OpId) -> TargetEnv {
    target_in_targets(ssa, m).and_then(|a| TargetEnv::parse(&format!("{a}"))).unwrap_or_else(|| TargetEnv::lookup(ssa, m))
}

/// upstream's `GPUModuleConversion`: gpu.module `m` made a `spirv.module`
fn convert_module<'a, O: GpuSpirvRegistry<'a>>(ssa: &mut SSA<'a, O>, m: OpId, env: &TargetEnv, index64: bool) -> Result<OpId, Error> {
    let memory_model = env.given_caps.iter().find_map(|c| match &**c {
        "Kernel" => Some("OpenCL"),
        "Shader" => Some("GLSL450"),
        _ => None,
    });
    let Some(memory_model) = memory_model else { return Err(Error(String::from("cannot deduce memory model from 'spirv.target_env'"))) };
    let name = sym_name(ssa, m).unwrap_or_default();
    let target = target_in_targets(ssa, m).or_else(|| discardable(ssa, m, "spirv.target_env"));
    let region = ssa.regions(m)[0];
    let mut rw = Rewriter::new(ssa);
    rw.set_before(m);
    let body = rw.modify(m, |s| s.create_region());
    let module = spirv::ModuleOp {
        addressing_model: Attribute::dialect("spirv.addressing_model", &format!("<{}>", env.addressing_model(index64))),
        memory_model: Attribute::dialect("spirv.memory_model", &format!("<{memory_model}>")),
        vce_triple: None,
        sym_name: Some(Attribute::str(&format!("__spv__{name}"))),
    };
    let attrs: Vec<NamedAttr<'a>> = target.into_iter().map(|t| NamedAttr { name: "spirv.target_env".into(), value: Some(t) }).collect();
    let new = rw.create(module, spirv::ModuleOp::state(spirv::ModuleOpParts { region: body, __lifetime: core::marker::PhantomData }, attrs, None));
    let into = rw.ssa().regions(new)[0];
    rw.inline_region(region, into, 0);
    rw.erase_op(m);
    Ok(new)
}

/// `convert-gpu-to-spirv`, on a builtin.module: option `use-64bit-index`
pub struct ConvertGpuToSpirv;

impl<'a, O: GpuSpirvRegistry<'a> + ScfSpirvRegistry<'a> + ArithSpirvRegistry<'a> + IndexSpirvRegistry<'a> + FuncSpirvRegistry<'a> + MemrefSpirvRegistry<'a> + VectorSpirvRegistry<'a> + UbSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertGpuToSpirv {
    const NAME: &'static str = "convert-gpu-to-spirv";
    const OPTIONS: &'static [&'static str] = &["use-64bit-index"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let index64 = options.flag("use-64bit-index", false)?;
        let modules: Vec<OpId> = ssa.preorder(op).filter(|o| ssa.is::<gpu::GPUModuleOp<'a>>(*o)).collect();
        // each module cloned: into itself on a kernel target, before it else
        let mut clones = Vec::new();
        for m in &modules {
            let kernel = module_env(ssa, *m).allows_cap("Kernel");
            let body = ssa.blocks(ssa.regions(*m)[0]).first().copied();
            let mut rw = Rewriter::new(ssa);
            match (kernel, body) {
                (true, Some(b)) => rw.set_start(b),
                _ => rw.set_before(*m),
            }
            let mut map = Mapping::default();
            clones.push(rw.clone_op(*m, &mut map));
        }
        for c in clones {
            let env = module_env(ssa, c);
            let kernel = env.allows_cap("Kernel");
            if let Some(&bad) = map_memref_storage(ssa, c, kernel).first() {
                return Err(Error(format!("'{}' op failed to legalize memory space", ssa.name(bad))));
            }
            let module = convert_module(ssa, c, &env, index64)?;
            let patterns: Selection<'a, O, PassPatterns<SpirvDefaults<false>>> = Selection::all();
            if index64 {
                let patterns: Selection<'a, O, PassPatterns<SpirvDefaults<true>>> = Selection::all();
                apply_type_conversion::<O, _, (), (Except<EveryOp, (InDialect<spirv::SpirvDialect<'a>>, (IsOp<builtin::UnrealizedConversionCast<'a>>, ()))>, ())>(ssa, module, &patterns)?;
            } else {
                apply_type_conversion::<O, _, (), (Except<EveryOp, (InDialect<spirv::SpirvDialect<'a>>, (IsOp<builtin::UnrealizedConversionCast<'a>>, ()))>, ())>(ssa, module, &patterns)?;
            }
        }
        // on a kernel target, each gpu.func left as an empty func.func kernel
        for m in &modules {
            if !ssa.contains(*m) || !module_env(ssa, *m).allows_cap("Kernel") {
                continue;
            }
            let funcs: Vec<OpId> = ssa.preorder(*m).filter(|o| ssa.is::<gpu::Func<'a>>(*o)).collect();
            for f in funcs {
                let Some(fty) = ssa.get::<gpu::Func<'a>>(f).map(|g| g.function_type.clone()) else { continue };
                let Type::Function(ft) = &fty else { continue };
                let inputs = ft.inputs.clone();
                let name = sym_name(ssa, f).unwrap_or_default();
                let mut rw = Rewriter::new(ssa);
                rw.set_before(f);
                let body = rw.modify(f, |s| s.create_region());
                let attrs = vec![NamedAttr { name: "gpu.kernel".into(), value: None }];
                let new = rw.create(func::FuncOp { sym_name: name, function_type: fty.clone(), ..Default::default() }, func::FuncOp::state(func::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None));
                let region = rw.ssa().regions(new)[0];
                let entry = rw.create_block(region, &inputs);
                rw.set_end(entry);
                rw.create(func::Return::default(), func::Return::state(func::ReturnParts { operands: Vec::new(), types: Vec::new() }, Vec::new(), None));
                rw.erase_op(f);
            }
        }
        Ok(())
    }
}
