//! `convert-gpu-to-spirv` (upstream `GPUToSPIRV.cpp` and `GPUToSPIRVPass.cpp`): each gpu.module
//! cloned (into itself on a kernel target, before it on a shader one), its memref memory spaces
//! made storage classes, the clone made a `spirv.module` (`__spv__<name>`) whose ops convert in
//! full with scf's, arith's, memref's, func's and vector's patterns; kernel gpu.funcs as entry
//! point spirv.funcs (their ABI attributes), launch configuration ops as builtin variables,
//! returns, barriers, shuffles / rotates / broadcasts / ballots as group non-uniform ops, all /
//! subgroup reductions as group ops, printf as a spec-constant string and spirv.CL.printf, WMMA
//! matrices as KHR cooperative matrices (gpu's types converted: SpirvGpu); on a kernel target the original gpu.funcs left as empty func.func kernels

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FunctionType, Mapping, NamedAttr, OpId, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{arith, builtin, func, gpu, spirv};
use moremath::Executor;

use super::arith_to_spirv::ArithSpirvRegistry;
use super::func_to_spirv::FuncSpirvRegistry;
use super::index_to_spirv::IndexSpirvRegistry;
use super::memref_to_spirv::MemrefSpirvRegistry;
use super::scf_to_spirv::ScfSpirvRegistry;
use super::ub_to_spirv::UbSpirvRegistry;
use super::vector_to_spirv::VectorSpirvRegistry;
use crate::dialects::{map_memref_storage, SpirvConfig, SpirvGpu, SpirvTypes, TargetEnv};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, BothPatterns, EveryOp, Except, InDialect, IsOp, Pattern, Rewriter, Selection};
use crate::symbols::{is_symbol_table, sym_name};

/// The ops the patterns look at or make
pub(crate) trait GpuSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<spirv::SpirvDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>>
    + Contains<gpu::GPUModuleOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::ReturnOp<'a>> + Contains<gpu::BarrierOp<'a>> + Contains<gpu::InitializeNamedBarrierOp<'a>> + Contains<gpu::ThreadIdOp<'a>> + Contains<gpu::BlockIdOp<'a>> + Contains<gpu::GridDimOp<'a>> + Contains<gpu::BlockDimOp<'a>> + Contains<gpu::GlobalIdOp<'a>> + Contains<gpu::SubgroupIdOp<'a>> + Contains<gpu::NumSubgroupsOp<'a>> + Contains<gpu::SubgroupSizeOp<'a>> + Contains<gpu::LaneIdOp<'a>>
    + Contains<spirv::ModuleOp<'a>> + Contains<spirv::FuncOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ControlBarrierOp<'a>> + Contains<spirv::MemoryNamedBarrierOp<'a>> + Contains<spirv::NamedBarrierInitializeOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::ConstantOp<'a>> + crate::rewrite::Rewrites<'a> + Contains<gpu::ShuffleOp<'a>> + Contains<gpu::RotateOp<'a>> + Contains<gpu::SubgroupBroadcastOp<'a>> + Contains<gpu::BallotOp<'a>> + Contains<gpu::AllReduceOp<'a>> + Contains<gpu::SubgroupReduceOp<'a>> + Contains<gpu::PrintfOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::CmpI<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::SpecConstantOp<'a>> + Contains<spirv::SpecConstantCompositeOp<'a>> + Contains<spirv::CLPrintfOp<'a>> + Contains<gpu::SubgroupMmaConstantMatrixOp<'a>> + Contains<gpu::SubgroupMmaExtractThreadLocalOp<'a>> + Contains<gpu::SubgroupMmaInsertThreadLocalOp<'a>> + Contains<gpu::SubgroupMmaElementwiseOp<'a>> + Contains<gpu::SubgroupMmaLoadMatrixOp<'a>> + Contains<gpu::SubgroupMmaStoreMatrixOp<'a>> + Contains<gpu::SubgroupMmaComputeOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeInsertOp<'a>> + Contains<spirv::MatrixTimesScalarOp<'a>> + Contains<spirv::KHRCooperativeMatrixLoadOp<'a>> + Contains<spirv::KHRCooperativeMatrixStoreOp<'a>> + Contains<spirv::KHRCooperativeMatrixMulAddOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FDivOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::UDivOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::SNegateOp<'a>> + Contains<spirv::FConvertOp<'a>> + Contains<spirv::GroupNonUniformShuffleOp<'a>> + Contains<spirv::GroupNonUniformShuffleXorOp<'a>> + Contains<spirv::GroupNonUniformShuffleDownOp<'a>> + Contains<spirv::GroupNonUniformShuffleUpOp<'a>> + Contains<spirv::GroupNonUniformRotateKHROp<'a>> + Contains<spirv::GroupNonUniformBroadcastOp<'a>> + Contains<spirv::GroupNonUniformBroadcastFirstOp<'a>> + Contains<spirv::GroupNonUniformBallotOp<'a>> + Contains<spirv::GroupIAddOp<'a>> + Contains<spirv::GroupNonUniformIAddOp<'a>> + Contains<spirv::GroupFAddOp<'a>> + Contains<spirv::GroupNonUniformFAddOp<'a>> + Contains<spirv::GroupIMulKHROp<'a>> + Contains<spirv::GroupNonUniformIMulOp<'a>> + Contains<spirv::GroupFMulKHROp<'a>> + Contains<spirv::GroupNonUniformFMulOp<'a>> + Contains<spirv::GroupUMinOp<'a>> + Contains<spirv::GroupNonUniformUMinOp<'a>> + Contains<spirv::GroupSMinOp<'a>> + Contains<spirv::GroupNonUniformSMinOp<'a>> + Contains<spirv::GroupFMinOp<'a>> + Contains<spirv::GroupNonUniformFMinOp<'a>> + Contains<spirv::GroupUMaxOp<'a>> + Contains<spirv::GroupNonUniformUMaxOp<'a>> + Contains<spirv::GroupSMaxOp<'a>> + Contains<spirv::GroupNonUniformSMaxOp<'a>> + Contains<spirv::GroupFMaxOp<'a>> + Contains<spirv::GroupNonUniformFMaxOp<'a>>
{
}

impl<'a, O> GpuSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<spirv::SpirvDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>>
        + Contains<gpu::GPUModuleOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::ReturnOp<'a>> + Contains<gpu::BarrierOp<'a>> + Contains<gpu::InitializeNamedBarrierOp<'a>> + Contains<gpu::ThreadIdOp<'a>> + Contains<gpu::BlockIdOp<'a>> + Contains<gpu::GridDimOp<'a>> + Contains<gpu::BlockDimOp<'a>> + Contains<gpu::GlobalIdOp<'a>> + Contains<gpu::SubgroupIdOp<'a>> + Contains<gpu::NumSubgroupsOp<'a>> + Contains<gpu::SubgroupSizeOp<'a>> + Contains<gpu::LaneIdOp<'a>>
        + Contains<spirv::ModuleOp<'a>> + Contains<spirv::FuncOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ControlBarrierOp<'a>> + Contains<spirv::MemoryNamedBarrierOp<'a>> + Contains<spirv::NamedBarrierInitializeOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::ConstantOp<'a>> + crate::rewrite::Rewrites<'a> + Contains<gpu::ShuffleOp<'a>> + Contains<gpu::RotateOp<'a>> + Contains<gpu::SubgroupBroadcastOp<'a>> + Contains<gpu::BallotOp<'a>> + Contains<gpu::AllReduceOp<'a>> + Contains<gpu::SubgroupReduceOp<'a>> + Contains<gpu::PrintfOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::CmpI<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::SpecConstantOp<'a>> + Contains<spirv::SpecConstantCompositeOp<'a>> + Contains<spirv::CLPrintfOp<'a>> + Contains<gpu::SubgroupMmaConstantMatrixOp<'a>> + Contains<gpu::SubgroupMmaExtractThreadLocalOp<'a>> + Contains<gpu::SubgroupMmaInsertThreadLocalOp<'a>> + Contains<gpu::SubgroupMmaElementwiseOp<'a>> + Contains<gpu::SubgroupMmaLoadMatrixOp<'a>> + Contains<gpu::SubgroupMmaStoreMatrixOp<'a>> + Contains<gpu::SubgroupMmaComputeOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeInsertOp<'a>> + Contains<spirv::MatrixTimesScalarOp<'a>> + Contains<spirv::KHRCooperativeMatrixLoadOp<'a>> + Contains<spirv::KHRCooperativeMatrixStoreOp<'a>> + Contains<spirv::KHRCooperativeMatrixMulAddOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FDivOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::UDivOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::SNegateOp<'a>> + Contains<spirv::FConvertOp<'a>> + Contains<spirv::GroupNonUniformShuffleOp<'a>> + Contains<spirv::GroupNonUniformShuffleXorOp<'a>> + Contains<spirv::GroupNonUniformShuffleDownOp<'a>> + Contains<spirv::GroupNonUniformShuffleUpOp<'a>> + Contains<spirv::GroupNonUniformRotateKHROp<'a>> + Contains<spirv::GroupNonUniformBroadcastOp<'a>> + Contains<spirv::GroupNonUniformBroadcastFirstOp<'a>> + Contains<spirv::GroupNonUniformBallotOp<'a>> + Contains<spirv::GroupIAddOp<'a>> + Contains<spirv::GroupNonUniformIAddOp<'a>> + Contains<spirv::GroupFAddOp<'a>> + Contains<spirv::GroupNonUniformFAddOp<'a>> + Contains<spirv::GroupIMulKHROp<'a>> + Contains<spirv::GroupNonUniformIMulOp<'a>> + Contains<spirv::GroupFMulKHROp<'a>> + Contains<spirv::GroupNonUniformFMulOp<'a>> + Contains<spirv::GroupUMinOp<'a>> + Contains<spirv::GroupNonUniformUMinOp<'a>> + Contains<spirv::GroupSMinOp<'a>> + Contains<spirv::GroupNonUniformSMinOp<'a>> + Contains<spirv::GroupFMinOp<'a>> + Contains<spirv::GroupNonUniformFMinOp<'a>> + Contains<spirv::GroupUMaxOp<'a>> + Contains<spirv::GroupNonUniformUMaxOp<'a>> + Contains<spirv::GroupSMaxOp<'a>> + Contains<spirv::GroupNonUniformSMaxOp<'a>> + Contains<spirv::GroupFMaxOp<'a>> + Contains<spirv::GroupNonUniformFMaxOp<'a>>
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

/// A SPIR-V group op the lowerings make
#[derive(Clone, Copy, PartialEq, Eq)]
enum G {
    GroupNonUniformShuffle,
    GroupNonUniformShuffleXor,
    GroupNonUniformShuffleDown,
    GroupNonUniformShuffleUp,
    GroupNonUniformRotateKHR,
    GroupNonUniformBroadcast,
    GroupNonUniformBroadcastFirst,
    GroupNonUniformBallot,
    GroupIAdd,
    GroupNonUniformIAdd,
    GroupFAdd,
    GroupNonUniformFAdd,
    GroupIMulKHR,
    GroupNonUniformIMul,
    GroupFMulKHR,
    GroupNonUniformFMul,
    GroupUMin,
    GroupNonUniformUMin,
    GroupSMin,
    GroupNonUniformSMin,
    GroupFMin,
    GroupNonUniformFMin,
    GroupUMax,
    GroupNonUniformUMax,
    GroupSMax,
    GroupNonUniformSMax,
    GroupFMax,
    GroupNonUniformFMax,
}

impl<'a, O: GpuSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    /// `to` of `ops` (a trailing variadic group takes the rest), of type `result`, at scope `scope`
    /// (and group operation `group`, where it has one)
    fn group(&mut self, to: G, ops: &[ValueId], result: Type<'a>, scope: &str, group: &str) -> ValueId {
        let rw = &mut *self.rw;
        let ty = |rw: &Rewriter<'_, 'a, O>, v: ValueId| rw.ssa().value_type(v).clone();
        let execution_scope = Attribute::dialect("spirv.scope", &format!("<{scope}>"));
        let group_operation = Attribute::dialect("spirv.group_operation", &format!("<{group}>"));
        let _ = &group_operation;
        match to {
            G::GroupNonUniformShuffle => {
                let parts = spirv::GroupNonUniformShuffleOpParts { value: ops[0], id: ops[1], id_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::GroupNonUniformShuffleOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformShuffleOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformShuffleXor => {
                let parts = spirv::GroupNonUniformShuffleXorOpParts { value: ops[0], mask: ops[1], mask_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::GroupNonUniformShuffleXorOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformShuffleXorOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformShuffleDown => {
                let parts = spirv::GroupNonUniformShuffleDownOpParts { value: ops[0], delta: ops[1], delta_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::GroupNonUniformShuffleDownOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformShuffleDownOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformShuffleUp => {
                let parts = spirv::GroupNonUniformShuffleUpOpParts { value: ops[0], delta: ops[1], delta_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::GroupNonUniformShuffleUpOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformShuffleUpOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformRotateKHR => {
                let parts = spirv::GroupNonUniformRotateKHROpParts { value: ops[0], delta: ops[1], cluster_size: ops[2..].to_vec(), delta_ty: ty(rw, ops[1]), cluster_size_ty: ops[2..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformRotateKHROp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformRotateKHROp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformBroadcast => {
                let parts = spirv::GroupNonUniformBroadcastOpParts { value: ops[0], id: ops[1], id_ty: ty(rw, ops[1]), result: result.clone() };
                rw.put(spirv::GroupNonUniformBroadcastOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformBroadcastOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformBroadcastFirst => {
                let parts = spirv::GroupNonUniformBroadcastFirstOpParts { value: ops[0], result: result.clone() };
                rw.put(spirv::GroupNonUniformBroadcastFirstOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformBroadcastFirstOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformBallot => {
                let parts = spirv::GroupNonUniformBallotOpParts { predicate: ops[0], predicate_ty: ty(rw, ops[0]), result: result.clone() };
                rw.put(spirv::GroupNonUniformBallotOp { execution_scope: execution_scope.clone() }, spirv::GroupNonUniformBallotOp::state(parts, Vec::new(), None))
            }
            G::GroupIAdd => {
                let parts = spirv::GroupIAddOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupIAddOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupIAddOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformIAdd => {
                let parts = spirv::GroupNonUniformIAddOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformIAddOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformIAddOp::state(parts, Vec::new(), None))
            }
            G::GroupFAdd => {
                let parts = spirv::GroupFAddOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupFAddOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupFAddOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformFAdd => {
                let parts = spirv::GroupNonUniformFAddOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformFAddOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformFAddOp::state(parts, Vec::new(), None))
            }
            G::GroupIMulKHR => {
                let parts = spirv::GroupIMulKHROpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupIMulKHROp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupIMulKHROp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformIMul => {
                let parts = spirv::GroupNonUniformIMulOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformIMulOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformIMulOp::state(parts, Vec::new(), None))
            }
            G::GroupFMulKHR => {
                let parts = spirv::GroupFMulKHROpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupFMulKHROp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupFMulKHROp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformFMul => {
                let parts = spirv::GroupNonUniformFMulOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformFMulOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformFMulOp::state(parts, Vec::new(), None))
            }
            G::GroupUMin => {
                let parts = spirv::GroupUMinOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupUMinOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupUMinOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformUMin => {
                let parts = spirv::GroupNonUniformUMinOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformUMinOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformUMinOp::state(parts, Vec::new(), None))
            }
            G::GroupSMin => {
                let parts = spirv::GroupSMinOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupSMinOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupSMinOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformSMin => {
                let parts = spirv::GroupNonUniformSMinOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformSMinOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformSMinOp::state(parts, Vec::new(), None))
            }
            G::GroupFMin => {
                let parts = spirv::GroupFMinOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupFMinOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupFMinOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformFMin => {
                let parts = spirv::GroupNonUniformFMinOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformFMinOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformFMinOp::state(parts, Vec::new(), None))
            }
            G::GroupUMax => {
                let parts = spirv::GroupUMaxOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupUMaxOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupUMaxOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformUMax => {
                let parts = spirv::GroupNonUniformUMaxOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformUMaxOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformUMaxOp::state(parts, Vec::new(), None))
            }
            G::GroupSMax => {
                let parts = spirv::GroupSMaxOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupSMaxOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupSMaxOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformSMax => {
                let parts = spirv::GroupNonUniformSMaxOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformSMaxOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformSMaxOp::state(parts, Vec::new(), None))
            }
            G::GroupFMax => {
                let parts = spirv::GroupFMaxOpParts { x: ops[0], result: result.clone() };
                rw.put(spirv::GroupFMaxOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupFMaxOp::state(parts, Vec::new(), None))
            }
            G::GroupNonUniformFMax => {
                let parts = spirv::GroupNonUniformFMaxOpParts { value: ops[0], cluster_size: ops[1..].to_vec(), value_ty: ty(rw, ops[0]), cluster_size_ty: ops[1..].iter().map(|v| ty(rw, *v)).collect(), result: result.clone() };
                rw.put(spirv::GroupNonUniformFMaxOp { execution_scope: execution_scope.clone(), group_operation: group_operation.clone() }, spirv::GroupNonUniformFMaxOp::state(parts, Vec::new(), None))
            }
        }
    }
}

/// The uniform and non-uniform group ops of an all-reduce operation on integers / floats
fn reduce_ops(op: &str, float: bool) -> Option<(G, G)> {
    Some(match (op, float) {
        ("add", false) => (G::GroupIAdd, G::GroupNonUniformIAdd),
        ("add", true) => (G::GroupFAdd, G::GroupNonUniformFAdd),
        ("mul", false) => (G::GroupIMulKHR, G::GroupNonUniformIMul),
        ("mul", true) => (G::GroupFMulKHR, G::GroupNonUniformFMul),
        ("minui", false) => (G::GroupUMin, G::GroupNonUniformUMin),
        ("minsi", false) => (G::GroupSMin, G::GroupNonUniformSMin),
        ("minnumf" | "minimumf", true) => (G::GroupFMin, G::GroupNonUniformFMin),
        ("maxui", false) => (G::GroupUMax, G::GroupNonUniformUMax),
        ("maxsi", false) => (G::GroupSMax, G::GroupNonUniformSMax),
        ("maxnumf" | "maximumf", true) => (G::GroupFMax, G::GroupNonUniformFMax),
        _ => return None,
    })
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: GpuSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn spirv_constant(&mut self, value: Attribute<'a>, constant: Type<'a>) -> ValueId {
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None))
    }

    fn arith_constant(&mut self, value: Attribute<'a>, result: Type<'a>) -> ValueId {
        self.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None))
    }

    /// `gpu.lane_id upper_bound <bound>` (the conversion lowers it in turn)
    fn lane_id(&mut self, bound: Option<Attribute<'a>>) -> ValueId {
        self.rw.put(gpu::LaneIdOp { upper_bound: bound }, gpu::LaneIdOp::state(gpu::LaneIdOpParts { result: Type::Index }, Vec::new(), None))
    }

    fn cmpi(&mut self, predicate: arith::CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let ty = self.ty(lhs);
        let result = ty.i1_like();
        self.rw.put(arith::CmpI { predicate, ..Default::default() }, arith::CmpI::state(arith::CmpIParts { lhs, rhs, ty, result }, Vec::new(), None))
    }
}

/// The case of a gpu enum attribute (`#gpu<shuffle_mode xor>`: `xor`)
fn case_of(a: Option<&Attribute<'_>>) -> String {
    match a {
        Some(Attribute::Extended { ext, .. }) => String::from(ext.inner().unwrap_or("").trim().rsplit(' ').next().unwrap_or("")),
        _ => String::new(),
    }
}

fn int_of(a: Option<&Attribute<'_>>) -> Option<i64> {
    a.and_then(|a| a.int().ok()).map(|v| v as i64)
}

/// Each of `vs` as the type `tc` makes of it
fn converted<'a, O: GpuSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    vs.iter()
        .map(|v| {
            let to = tc.convert(rw.ssa().value_type(*v))?;
            Some(rw.materialize(*v, to))
        })
        .collect()
}

/// A symbol name `prefix<N>` no op of `module`'s body has
fn fresh_name<'a, O: GpuSpirvRegistry<'a>>(ssa: &SSA<'a, O>, module: OpId, prefix: &str) -> String {
    let body = ssa.regions(module).first().and_then(|r| ssa.blocks(*r).first().copied());
    let taken = |n: &str| body.is_some_and(|b| ssa.block_ops(b).any(|o| sym_name(ssa, o).as_deref() == Some(n)));
    let mut i = 0;
    loop {
        let n = format!("{prefix}{i}");
        if !taken(&n) {
            return n;
        }
        i += 1;
    }
}

/// gpu's subgroup and group ops (part 2 of upstream's patterns)
fn lower_group<'a, O: GpuSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> Option<bool> {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let subgroup = i64::from(tc.env.subgroup_size());
    if let Some(sh) = ssa.get::<gpu::ShuffleOp<'a>>(op).cloned() {
        // the width must be the target's subgroup size
        let def = ssa.defining_op(operands[2]);
        let width = def.and_then(|d| rw.modify(op, |s| crate::rewrite::constant_value(s, d)));
        let w = width.as_ref().and_then(|a| a.int().ok()).map(|v| v as i64);
        if w != Some(subgroup) {
            return Some(false);
        }
        let ops = converted(rw, tc, &operands)?;
        let mut s = S { rw };
        let result = s.ty(ops[0]);
        let (r, valid) = match case_of(Some(&sh.mode)).as_str() {
            "xor" | "idx" => {
                let g = if case_of(Some(&sh.mode)) == "xor" { G::GroupNonUniformShuffleXor } else { G::GroupNonUniformShuffle };
                let r = s.group(g, &[ops[0], ops[1]], result, "Subgroup", "");
                (r, s.spirv_constant(Attribute::Bool(true), Type::I1))
            }
            "down" => {
                let r = s.group(G::GroupNonUniformShuffleDown, &[ops[0], ops[1]], result, "Subgroup", "");
                let lane = s.lane_id(width.clone());
                let sum = s.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: lane, rhs: ops[1], result: Type::Index }, Vec::new(), None));
                (r, s.cmpi(arith::CmpIPredicate::ult, sum, ops[2]))
            }
            "up" => {
                let r = s.group(G::GroupNonUniformShuffleUp, &[ops[0], ops[1]], result, "Subgroup", "");
                let lane = s.lane_id(width.clone());
                let diff = s.rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: lane, rhs: ops[1], result: Type::Index }, Vec::new(), None));
                let zero = s.arith_constant(Attribute::integer(0, Type::int(32)), Type::int(32));
                (r, s.cmpi(arith::CmpIPredicate::sge, diff, zero))
            }
            _ => return Some(false),
        };
        s.rw.replace_converted(op, &[r, valid]);
        return Some(true);
    }
    if let Some(ro) = ssa.get::<gpu::RotateOp<'a>>(op).cloned() {
        let width = int_of(Some(&ro.width))?;
        if width > subgroup {
            return Some(false);
        }
        let ops = converted(rw, tc, &operands)?;
        let mut s = S { rw };
        let offset = s.arith_constant(ro.offset.clone(), Type::int(32));
        let wv = s.arith_constant(ro.width.clone(), Type::int(32));
        let result = s.ty(ops[0]);
        let r = s.group(G::GroupNonUniformRotateKHR, &[ops[0], offset, wv], result, "Subgroup", "");
        let valid = if width == subgroup {
            s.spirv_constant(Attribute::Bool(true), Type::I1)
        } else {
            let lane = s.lane_id(Some(ro.width.clone()));
            s.cmpi(arith::CmpIPredicate::ult, lane, wv)
        };
        s.rw.replace_converted(op, &[r, valid]);
        return Some(true);
    }
    if let Some(b) = ssa.get::<gpu::SubgroupBroadcastOp<'a>>(op).cloned() {
        let ops = converted(rw, tc, &operands)?;
        let mut s = S { rw };
        let result = s.ty(ops[0]);
        let r = match case_of(Some(&b.broadcast_type)).as_str() {
            "specific_lane" => s.group(G::GroupNonUniformBroadcast, &ops, result, "Subgroup", ""),
            "first_active_lane" => s.group(G::GroupNonUniformBroadcastFirst, &ops[..1], result, "Subgroup", ""),
            _ => return Some(false),
        };
        s.rw.replace_converted(op, &[r]);
        return Some(true);
    }
    if ssa.is::<gpu::BallotOp<'a>>(op) {
        let width = ssa.value_type(ssa.result(op, 0)).bit_width();
        let ops = converted(rw, tc, &operands)?;
        let mut s = S { rw };
        let v4 = Type::vector(&[4], &[false], Type::int(32));
        let ballot = s.group(G::GroupNonUniformBallot, &ops, v4.clone(), "Subgroup", "");
        let extract = |s: &mut S<'_, '_, 'a, O>, i: i128| {
            let indices = Attribute::Array(vec![Attribute::integer(i, Type::int(32))]);
            s.rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite: ballot, composite_ty: v4.clone(), component: Type::int(32) }, Vec::new(), None))
        };
        let r = match width {
            Some(32) => extract(&mut s, 0),
            Some(64) => {
                let (lo, hi) = (extract(&mut s, 0), extract(&mut s, 1));
                let i64t = Type::int(64);
                let conv = |s: &mut S<'_, '_, 'a, O>, v: ValueId| s.rw.put(spirv::UConvertOp::default(), spirv::UConvertOp::state(spirv::UConvertOpParts { operand: v, operand_ty: Type::int(32), result: Type::int(64) }, Vec::new(), None));
                let (lo, hi) = (conv(&mut s, lo), conv(&mut s, hi));
                let sh = s.spirv_constant(Attribute::integer(32, i64t.clone()), i64t.clone());
                let hs = s.rw.put(spirv::ShiftLeftLogicalOp::default(), spirv::ShiftLeftLogicalOp::state(spirv::ShiftLeftLogicalOpParts { operand1: hi, operand2: sh, operand2_ty: i64t.clone(), result: i64t.clone() }, Vec::new(), None));
                s.rw.put(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(spirv::BitwiseOrOpParts { operand1: lo, operand2: hs, result: i64t }, Vec::new(), None))
            }
            _ => return Some(false),
        };
        s.rw.replace_converted(op, &[r]);
        return Some(true);
    }
    // all_reduce (workgroup) / subgroup_reduce (subgroup)
    let red = if let Some(a) = ssa.get::<gpu::AllReduceOp<'a>>(op) {
        Some((case_of(a.op.as_ref()), a.uniform, true, None, None))
    } else {
        ssa.get::<gpu::SubgroupReduceOp<'a>>(op).map(|r| (case_of(Some(&r.op)), r.uniform, false, int_of(r.cluster_size.as_ref()), int_of(r.cluster_stride.as_ref())))
    };
    if let Some((kind, uniform, workgroup, cluster, stride)) = red {
        if kind.is_empty() || stride.is_some_and(|s| s > 1) {
            return Some(false);
        }
        let ops = converted(rw, tc, &operands[..1])?;
        let mut s = S { rw };
        let t = s.ty(ops[0]);
        if !workgroup && !TargetEnv::is_scalar(&t) {
            return Some(false);
        }
        let float = match &t {
            Type::Float(_) => true,
            Type::Integer { width, .. } if *width != 1 => false,
            _ => return Some(false),
        };
        let (uniform_op, non_uniform_op) = reduce_ops(&kind, float)?;
        let scope = if workgroup { "Workgroup" } else { "Subgroup" };
        let group = if cluster.is_some() { "ClusteredReduce" } else { "Reduce" };
        let r = if uniform {
            s.group(uniform_op, &ops, t, scope, group)
        } else {
            let mut args = ops.clone();
            if let Some(c) = cluster {
                args.push(s.spirv_constant(Attribute::integer(i128::from(c), Type::int(32)), Type::int(32)));
            }
            s.group(non_uniform_op, &args, t, scope, group)
        };
        s.rw.replace_converted(op, &[r]);
        return Some(true);
    }
    if let Some(p) = ssa.get::<gpu::PrintfOp<'a>>(op).cloned() {
        let format = match &p.format {
            Attribute::Str { lit, .. } => String::from(&**lit),
            _ => return Some(false),
        };
        let mut module = ssa.parent_op(op);
        while let Some(m) = module {
            if ssa.is::<spirv::ModuleOp<'a>>(m) {
                break;
            }
            module = ssa.parent_op(m);
        }
        let module = module?;
        let body = *ssa.blocks(*ssa.regions(module).first()?).first()?;
        let gv = fresh_name(ssa, module, "printfMsg");
        let i8t = Type::int(8);
        rw.set_start(body);
        let mut constituents = Vec::new();
        let mut bytes: Vec<u8> = format.bytes().collect();
        bytes.push(0);
        for c in &bytes {
            let name = fresh_name(rw.ssa(), module, &format!("{gv}_sc"));
            let sc = spirv::SpecConstantOp { sym_name: Attribute::str(&name), default_value: Attribute::integer(i128::from(*c as i8), i8t.clone()) };
            rw.create(sc, spirv::SpecConstantOp::state(spirv::SpecConstantOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
            constituents.push(Attribute::SymbolRef(vec![name.into()]));
        }
        let array = SpirvType::array(bytes.len() as u32, i8t.clone(), 0);
        let scc_name = format!("{gv}_scc");
        let scc = spirv::SpecConstantCompositeOp { type_: Attribute::Type(array.clone()), sym_name: Attribute::str(&scc_name), constituents: Attribute::Array(constituents) };
        rw.create(scc, spirv::SpecConstantCompositeOp::state(spirv::SpecConstantCompositeOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        let ptr = SpirvType::ptr(array, "UniformConstant");
        let var = spirv::GlobalVariableOp { type_: Attribute::Type(ptr.clone()), sym_name: Attribute::str(&gv), initializer: Some(Attribute::SymbolRef(vec![scc_name.into()])), ..Default::default() };
        let attrs = vec![NamedAttr { name: "Constant".into(), value: None }];
        rw.create(var, spirv::GlobalVariableOp::state(spirv::GlobalVariableOpParts { __lifetime: core::marker::PhantomData }, attrs, None));
        rw.set_before(op);
        let args = converted(rw, tc, &operands)?;
        let addr = rw.put(spirv::AddressOfOp { variable: Attribute::SymbolRef(vec![gv.into()]) }, spirv::AddressOfOp::state(spirv::AddressOfOpParts { pointer: ptr.clone() }, Vec::new(), None));
        let i8ptr = SpirvType::ptr(i8t, "UniformConstant");
        let fmt = rw.put(spirv::BitcastOp::default(), spirv::BitcastOp::state(spirv::BitcastOpParts { operand: addr, operand_ty: ptr, result: i8ptr.clone() }, Vec::new(), None));
        let arguments_ty = args.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        rw.create(spirv::CLPrintfOp::default(), spirv::CLPrintfOp::state(spirv::CLPrintfOpParts { format: fmt, arguments: args, format_ty: i8ptr, arguments_ty, result: Type::int(32) }, Vec::new(), None));
        rw.erase_op(op);
        return Some(true);
    }
    None
}

/// The i32 array of indices each an `arith.constant` index (upstream's `ConstantIndexOp`)
fn constant_indices<'a, O: GpuSpirvRegistry<'a>>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Option<Attribute<'a>> {
    let mut out = Vec::new();
    for v in vs {
        let d = ssa.defining_op(*v)?;
        let c = ssa.get::<arith::Constant<'a>>(d)?;
        if !matches!(ssa.value_type(*v), Type::Index) {
            return None;
        }
        out.push(Attribute::integer(c.value.int().ok()?, Type::int(32)));
    }
    Some(Attribute::Array(out))
}

/// A `#spirv.coopmatrix_layout<..>`-style case of enum `kind`
fn spirv_enum<'a>(kind: &str, case: &str) -> Attribute<'a> {
    let mnemonic = mlirformat::spirv::enum_mnemonic(kind).unwrap_or(kind);
    Attribute::dialect(&format!("spirv.{mnemonic}"), &format!("<{case}>"))
}

/// The element type of a cooperative matrix type
fn coop_elem<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    match SpirvType::try_from(t) {
        Ok(SpirvType::CoopMatrix { elem, .. }) => Some((*elem).clone()),
        _ => None,
    }
}

/// upstream's WMMA patterns (`WmmaOpsToSPIRV.cpp`, the KHR cooperative matrix ones)
fn lower_wmma<'a, O: GpuSpirvRegistry<'a> + MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> Option<bool> {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let result = ssa.results(op).first().map(|r| ssa.value_type(*r).clone());
    let dst = result.as_ref().and_then(|t| tc.convert(t));
    if ssa.is::<gpu::SubgroupMmaConstantMatrixOp<'a>>(op) {
        let Some(coop) = dst else { return Some(false) };
        let ops = converted(rw, tc, &operands)?;
        let constituents_ty = vec![rw.ssa().value_type(ops[0]).clone()];
        let v = rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents: ops, constituents_ty, result: coop }, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if ssa.is::<gpu::SubgroupMmaExtractThreadLocalOp<'a>>(op) {
        let Some(indices) = constant_indices(ssa, &operands[1..]) else { return Some(false) };
        let ops = converted(rw, tc, &operands[..1])?;
        let composite_ty = rw.ssa().value_type(ops[0]).clone();
        let Some(component) = coop_elem(&composite_ty) else { return Some(false) };
        let v = rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite: ops[0], composite_ty, component }, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if ssa.is::<gpu::SubgroupMmaInsertThreadLocalOp<'a>>(op) {
        let Some(indices) = constant_indices(ssa, &operands[2..]) else { return Some(false) };
        let Some(coop) = tc.convert(ssa.value_type(operands[1])) else { return Some(false) };
        let ops = converted(rw, tc, &operands[..2])?;
        let (object_ty, composite_ty) = (rw.ssa().value_type(ops[0]).clone(), rw.ssa().value_type(ops[1]).clone());
        let v = rw.put(spirv::CompositeInsertOp { indices }, spirv::CompositeInsertOp::state(spirv::CompositeInsertOpParts { object: ops[0], composite: ops[1], object_ty, composite_ty, result: coop }, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    if let Some(e) = ssa.get::<gpu::SubgroupMmaElementwiseOp<'a>>(op).cloned() {
        let Some(coop) = dst else { return Some(false) };
        let kind = case_of(Some(&e.op_type));
        let consts: Vec<bool> = operands.iter().map(|v| ssa.defining_op(*v).is_some_and(|d| ssa.is::<gpu::SubgroupMmaConstantMatrixOp<'a>>(d))).collect();
        let ops = converted(rw, tc, &operands)?;
        let tys: Vec<Type<'a>> = ops.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        if tys.is_empty() || tys.iter().any(|t| *t != tys[0]) || coop_elem(&tys[0]).is_none() {
            return Some(false);
        }
        // WmmaElementwiseOpToSPIRVScalarMulLowering (benefit 2): a mulf by a constant matrix
        if kind == "mulf" && ops.len() == 2 {
            let (splat, matrix) = if consts[0] { (Some(ops[0]), ops[1]) } else if consts[1] { (Some(ops[1]), ops[0]) } else { (None, ops[0]) };
            let ssa = rw.ssa();
            let scalar = splat.and_then(|s| ssa.defining_op(s)).filter(|d| ssa.is::<spirv::CompositeConstructOp<'a>>(*d)).and_then(|d| match ssa.operands(d) {
                [x] => Some(*x),
                _ => None,
            });
            if let Some(scalar) = scalar {
                let scalar_ty = rw.ssa().value_type(scalar).clone();
                let v = rw.put(spirv::MatrixTimesScalarOp::default(), spirv::MatrixTimesScalarOp::state(spirv::MatrixTimesScalarOpParts { matrix, scalar, scalar_ty, result: coop }, Vec::new(), None));
                rw.replace_converted(op, &[v]);
                return Some(true);
            }
        }
        let bin = |rw: &mut Rewriter<'_, 'a, O>, k: &str, operand1: ValueId, operand2: ValueId, result: Type<'a>| -> Option<ValueId> {
            Some(match k {
                "addf" => rw.put(spirv::FAddOp::default(), spirv::FAddOp::state(spirv::FAddOpParts { operand1, operand2, result }, Vec::new(), None)),
                "addi" => rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1, operand2, result }, Vec::new(), None)),
                "subf" => rw.put(spirv::FSubOp::default(), spirv::FSubOp::state(spirv::FSubOpParts { operand1, operand2, result }, Vec::new(), None)),
                "subi" => rw.put(spirv::ISubOp::default(), spirv::ISubOp::state(spirv::ISubOpParts { operand1, operand2, result }, Vec::new(), None)),
                "mulf" => rw.put(spirv::FMulOp::default(), spirv::FMulOp::state(spirv::FMulOpParts { operand1, operand2, result }, Vec::new(), None)),
                "divf" => rw.put(spirv::FDivOp::default(), spirv::FDivOp::state(spirv::FDivOpParts { operand1, operand2, result }, Vec::new(), None)),
                "divs" => rw.put(spirv::SDivOp::default(), spirv::SDivOp::state(spirv::SDivOpParts { operand1, operand2, result }, Vec::new(), None)),
                "divu" => rw.put(spirv::UDivOp::default(), spirv::UDivOp::state(spirv::UDivOpParts { operand1, operand2, result }, Vec::new(), None)),
                _ => return None,
            })
        };
        let v = match (kind.as_str(), &ops[..]) {
            ("negatef", [x]) => rw.put(spirv::FNegateOp::default(), spirv::FNegateOp::state(spirv::FNegateOpParts { operand: *x, result: coop }, Vec::new(), None)),
            ("negates", [x]) => rw.put(spirv::SNegateOp::default(), spirv::SNegateOp::state(spirv::SNegateOpParts { operand: *x, result: coop }, Vec::new(), None)),
            ("extf" | "truncf", [x]) => rw.put(spirv::FConvertOp::default(), spirv::FConvertOp::state(spirv::FConvertOpParts { operand: *x, operand_ty: tys[0].clone(), result: coop }, Vec::new(), None)),
            (k, [a, b]) => match bin(rw, k, *a, *b, coop) {
                Some(v) => v,
                None => return Some(false),
            },
            _ => return Some(false),
        };
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    let load = ssa.get::<gpu::SubgroupMmaLoadMatrixOp<'a>>(op).map(|l| (l.lead_dimension.clone(), l.transpose));
    let store = ssa.get::<gpu::SubgroupMmaStoreMatrixOp<'a>>(op).map(|l| (l.lead_dimension.clone(), l.transpose));
    if let Some((lead, transpose)) = load.or(store.clone()) {
        let is_store = store.is_some();
        let mi = usize::from(is_store);
        let mt = ssa.value_type(operands[mi]).clone();
        let Type::Shaped(ms) = &mt else { return Some(false) };
        let ms = (**ms).clone();
        let stride = lead.int().ok()?;
        let ops = converted(rw, tc, &operands)?;
        let ptr = super::memref_to_spirv::element_ptr_with(rw, tc, &ms, ops[mi], &ops[mi + 1..])?;
        let i32t = Type::int(32);
        let sv = rw.put(spirv::ConstantOp { value: Attribute::integer(stride, i32t.clone()) }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: i32t.clone() }, Vec::new(), None));
        let layout = spirv_enum("CooperativeMatrixLayoutKHR", if transpose { "ColumnMajor" } else { "RowMajor" });
        let pointer_ty = rw.ssa().value_type(ptr).clone();
        if is_store {
            let object_ty = rw.ssa().value_type(ops[0]).clone();
            let st = spirv::KHRCooperativeMatrixStoreOp { matrix_layout: layout, memory_operand: None, alignment: None };
            rw.create(st, spirv::KHRCooperativeMatrixStoreOp::state(spirv::KHRCooperativeMatrixStoreOpParts { pointer: ptr, object: ops[0], stride: sv, pointer_ty, object_ty, stride_ty: i32t }, Vec::new(), None));
            rw.erase_op(op);
        } else {
            let Some(coop) = dst else { return Some(false) };
            let ld = spirv::KHRCooperativeMatrixLoadOp { matrix_layout: layout, memory_operand: None, alignment: None };
            let v = rw.put(ld, spirv::KHRCooperativeMatrixLoadOp::state(spirv::KHRCooperativeMatrixLoadOpParts { pointer: ptr, stride: sv, pointer_ty, stride_ty: i32t, result: coop }, Vec::new(), None));
            rw.replace_converted(op, &[v]);
        }
        return Some(true);
    }
    if ssa.is::<gpu::SubgroupMmaComputeOp<'a>>(op) {
        let ops = converted(rw, tc, &operands)?;
        let tys: Vec<Type<'a>> = ops.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let Some(res) = dst else { return Some(false) };
        let elems: Vec<Option<Type<'a>>> = tys.iter().chain(core::iter::once(&res)).map(coop_elem).collect();
        if elems.iter().any(Option::is_none) {
            return Some(false);
        }
        let signed = |t: &Option<Type<'a>>| matches!(t, Some(Type::Integer { signedness: mlircontext::Signedness::Signed, .. }));
        let names: Vec<&str> = ["ASigned", "BSigned", "CSigned", "ResultSigned"].iter().zip(&elems).filter(|(_, t)| signed(t)).map(|(n, _)| *n).collect();
        let matrix_operands = (!names.is_empty()).then(|| spirv_enum("CooperativeMatrixOperandsKHR", &names.join("|")));
        let v = rw.put(spirv::KHRCooperativeMatrixMulAddOp { matrix_operands }, spirv::KHRCooperativeMatrixMulAddOp::state(spirv::KHRCooperativeMatrixMulAddOpParts { a: ops[0], b: ops[1], c: ops[2], a_ty: tys[0].clone(), b_ty: tys[1].clone(), result: res }, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        return Some(true);
    }
    None
}

/// Lowers gpu op `op` on the type converter `tc`
fn lower<'a, O: GpuSpirvRegistry<'a> + MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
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
    if let Some(done) = lower_group(rw, tc, op) {
        return done;
    }
    if let Some(done) = lower_wmma(rw, tc, op) {
        return done;
    }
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

impl<'a, O: GpuSpirvRegistry<'a> + MemrefSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for GpuToSpirv<C> {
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
            || Contains::<gpu::ShuffleOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::RotateOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupBroadcastOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::BallotOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::AllReduceOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupReduceOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::PrintfOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaConstantMatrixOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaExtractThreadLocalOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaInsertThreadLocalOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaElementwiseOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaLoadMatrixOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaStoreMatrixOp<'a>>::as_op(op).is_some()
            || Contains::<gpu::SubgroupMmaComputeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, &tc, op)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (GpuToSpirv<C>, ());

/// The patterns upstream's pass runs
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
            let patterns: Selection<'a, O, PassPatterns<SpirvGpu<false>>> = Selection::all();
            if index64 {
                let patterns: Selection<'a, O, PassPatterns<SpirvGpu<true>>> = Selection::all();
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
