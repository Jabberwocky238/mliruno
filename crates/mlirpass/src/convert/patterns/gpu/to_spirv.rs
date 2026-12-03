use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{gpu, gpu_hand};

use crate::patterns;
use mlirformat::{Attribute, FunctionType, NamedAttr, Type};

use crate::spirv_symbol_text as symbol_text;
use crate::{ConversionRewriter, OpData, OpId, SignatureConversion, ValueId};
use crate::prelude::*;
use mlirformat::{arith, spirv};
use mlirformat::func;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy)]
pub struct GpuSpirvOptions {
    pub index64: bool,
    pub shader: bool,
    pub kernel: bool,
    pub interface_abi: bool,
    pub subgroup_size: u32,
    pub addressing: &'static str,
}

impl GpuSpirvOptions {
    fn index<'a>(self) -> Type<'a> {
        Type::int(if self.index64 { 64 } else { 32 })
    }
}

pub struct GpuToSpirv;

#[patterns(converter, options = GpuSpirvOptions)]
impl GpuToSpirv {
    fn dim(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<i64> {
        let Some(Attribute::Extended { ext, .. }) = cr.rw.body[op].get("dimension") else { return None };
        match ext.body.as_deref()?.trim_start_matches('<').trim_end_matches('>').trim().strip_prefix("dim ")? {
            "x" => Some(0),
            "y" => Some(1),
            "z" => Some(2),
            _ => None,
        }
    }

    #[convert("gpu.block_id", "gpu.grid_dim", "gpu.block_dim", "gpu.thread_id", "gpu.global_id")]
    fn launch_config<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions) -> bool {
        let Some(d) = Self::dim(cr, op) else { return false };
        let name = alloc::string::String::from(cr.rw.body[op].name());
        if name == "gpu.block_dim"
            && let Some(size) = Self::workgroup_size(cr, op)
        {
            let r = cr.rw.body[op].results[0];
            let Some(t) = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[r].ty)) else { return false };
            let c = cr.spirv_const(t.clone(), Attribute::integer(i128::from(size[d as usize]), t));
            cr.replace_values(op, &[c]);
            return true;
        }
        let builtin = match &*name {
            "gpu.block_id" => "WorkgroupId",
            "gpu.grid_dim" => "NumWorkgroups",
            "gpu.block_dim" => "WorkgroupSize",
            "gpu.thread_id" => "LocalInvocationId",
            _ => "GlobalInvocationId",
        };
        let ty = if o.shader { Type::int(32) } else { o.index() };
        let Some(vector) = cr.builtin_value(op, builtin, ty.clone()) else { return false };
        let mut v = cr.emit(spirv::CompositeExtractOp::new(vector, Attribute::int_array_of(32, &[d]), cr.ty(vector), ty.clone()));
        if o.shader && ty != o.index() {
            v = cr.emit(spirv::UConvertOp::new(v, cr.ty(v), o.index()));
        }
        cr.replace_values(op, &[v]);
        true
    }

    fn workgroup_size(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<Vec<i64>> {
        let b = &cr.rw.body;
        let mut at = b.parent_op(op);
        while let Some(f) = at {
            if (b[f].is::<gpu_hand::Func>() || b[f].is::<spirv::FuncOp>() || b[f].is::<func::FuncOp>()) {
                let Some(Attribute::Extended { ext, .. }) = b[f].get("spirv.entry_point_abi") else { return None };
                let body = ext.body.as_deref()?;
                let list = body.split("workgroup_size").nth(1)?.split('[').nth(1)?.split(']').next()?;
                return list.split(',').map(|x| x.trim().parse().ok()).collect();
            }
            at = b.parent_op(f);
        }
        None
    }

    #[convert("gpu.subgroup_id", "gpu.num_subgroups", "gpu.subgroup_size", "gpu.lane_id")]
    fn single_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions) -> bool {
        let builtin = match &*cr.rw.body[op].name() {
            "gpu.subgroup_id" => "SubgroupId",
            "gpu.num_subgroups" => "NumSubgroups",
            "gpu.subgroup_size" => "SubgroupSize",
            _ => "SubgroupLocalInvocationId",
        };
        let Some(mut v) = cr.builtin_value(op, builtin, Type::int(32)) else { return false };
        if o.index() != Type::int(32) {
            v = cr.emit(spirv::UConvertOp::new(v, cr.ty(v), o.index()));
        }
        cr.replace_values(op, &[v]);
        true
    }

    fn gpu_case(cr: &Cr<'_, '_, '_>, op: OpId, name: &str) -> Option<alloc::string::String> {
        let Some(Attribute::Extended { ext, .. }) = cr.rw.body[op].get(name) else { return None };
        let body = ext.body.as_deref()?.trim_start_matches('<').trim_end_matches('>');
        Some(alloc::string::String::from(body.rsplit(' ').next()?.trim()))
    }

    fn cmpi<'a>(cr: &mut Cr<'_, 'a, '_>, p: i128, l: ValueId, r: ValueId) -> ValueId {
        cr.emit(arith::CmpI::new(arith::CmpIPredicate::try_from((p) as i64).expect("case"), l, r, cr.ty(l), Type::I1))
    }

    fn lane_id<'a>(cr: &mut Cr<'_, 'a, '_>, width: i128) -> ValueId {
        cr.emit(gpu::LaneIdOp::new(Some(Attribute::integer(width, Type::Index)), Type::Index))
    }

    #[convert(gpu::ShuffleOp)]
    fn shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::ShuffleOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let width_v = cr.rw.body[op].operands()[2];
        let Some(width) = cr.rw.body.int_constant(width_v).filter(|w| *w == i128::from(o.subgroup_size)) else { return false };
        let Some(mode) = Self::gpu_case(cr, op, "mode") else { return false };
        let (value, offset) = (ops[0], ops[1]);
        let ty = cr.rw.body[value].ty.clone();
        let target = match &*mode {
            "xor" => "spirv.GroupNonUniformShuffleXor",
            "idx" => "spirv.GroupNonUniformShuffle",
            "down" => "spirv.GroupNonUniformShuffleDown",
            "up" => "spirv.GroupNonUniformShuffleUp",
            _ => return false,
        };
        let r = cr.build(OpData::build(target).operands(&[value, offset]).with("execution_scope", Cr::spirv_enum("scope", "Subgroup")), ty);
        let valid = match &*mode {
            "down" => {
                let lane = Self::lane_id(cr, width);
                let sum = cr.emit(arith::AddI::new(lane, offset, None, Type::Index));
                Self::cmpi(cr, 6, sum, ops[2])
            }
            "up" => {
                let lane = Self::lane_id(cr, width);
                let diff = cr.emit(arith::SubI::new(lane, offset, None, Type::Index));
                let zero = cr.emit(arith::Constant::new(Attribute::i32(0), Type::int(32)));
                Self::cmpi(cr, 5, diff, zero)
            }
            _ => cr.spirv_int_like(&Type::I1, 1),
        };
        cr.replace_values(op, &[r, valid]);
        true
    }

    #[convert(gpu::RotateOp)]
    fn rotate<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::RotateOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let attr = |n: &str| cr.rw.body[op].get(n);
        let (Some(offset), Some(width_a)) = (attr("offset"), attr("width")) else { return false };
        let Some(width) = mlirformat::Const::try_from(&width_a).ok().and_then(|c| c.as_int()).map(|i| i.signed()) else { return false };
        if width > i128::from(o.subgroup_size) {
            return false;
        }
        let i32t = Type::int(32);
        let off = cr.emit(arith::Constant::new(offset, i32t.clone()));
        let wv = cr.emit(arith::Constant::new(width_a, i32t));
        let ty = cr.rw.body[ops[0]].ty.clone();
        let r = cr.emit(spirv::GroupNonUniformRotateKHROp::new(ops[0], off, alloc::vec![wv], Cr::spirv_enum("scope", "Subgroup"), cr.ty(off), alloc::vec![cr.ty(wv)], ty));
        let valid = if width == i128::from(o.subgroup_size) {
            cr.spirv_int_like(&Type::I1, 1)
        } else {
            let lane = Self::lane_id(cr, width);
            Self::cmpi(cr, 6, lane, wv)
        };
        cr.replace_values(op, &[r, valid]);
        true
    }

    fn group_reduce<'a>(cr: &mut Cr<'_, 'a, '_>, arg: ValueId, kind: &str, workgroup: bool, uniform: bool, cluster: Option<i128>) -> Option<ValueId> {
        let ty = cr.rw.body[arg].ty.clone();
        let float = matches!(ty, Type::Float(_));
        if !float && !matches!(ty, Type::Integer { .. }) || ty == Type::I1 {
            return None;
        }
        let (u, nu) = match (kind, float) {
            ("add", false) => ("IAdd", "IAdd"),
            ("add", true) => ("FAdd", "FAdd"),
            ("mul", false) => ("KHR.GroupIMul", "IMul"),
            ("mul", true) => ("KHR.GroupFMul", "FMul"),
            ("minui", false) => ("UMin", "UMin"),
            ("minsi", false) => ("SMin", "SMin"),
            ("minnumf" | "minimumf", true) => ("FMin", "FMin"),
            ("maxui", false) => ("UMax", "UMax"),
            ("maxsi", false) => ("SMax", "SMax"),
            ("maxnumf" | "maximumf", true) => ("FMax", "FMax"),
            _ => return None,
        };
        let scope = Cr::spirv_enum("scope", if workgroup { "Workgroup" } else { "Subgroup" });
        let group = Cr::spirv_enum("group_operation", if cluster.is_some() { "ClusteredReduce" } else { "Reduce" });
        if uniform {
            let name = if u.starts_with("KHR.") { format!("spirv.{u}") } else { format!("spirv.Group{u}") };
            return Some(cr.build(OpData::build(&name).operands(&[arg]).with("execution_scope", scope).with("group_operation", group), ty));
        }
        let mut operands = vec![arg];
        if let Some(c) = cluster {
            operands.push(cr.spirv_const(Type::int(32), Attribute::integer(c, Type::int(32))));
        }
        Some(cr.build(OpData::build(&format!("spirv.GroupNonUniform{nu}")).operands(&operands).with("execution_scope", scope).with("group_operation", group), ty))
    }

    #[convert(gpu::AllReduceOp)]
    fn all_reduce<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::AllReduceOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(kind) = Self::gpu_case(cr, op, "op") else { return false };
        let uniform = cr.rw.body[op].get("uniform").is_some();
        let Some(v) = Self::group_reduce(cr, ops[0], &kind, true, uniform, None) else { return false };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(gpu::SubgroupReduceOp)]
    fn subgroup_reduce<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::SubgroupReduceOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let int = |n: &str| cr.rw.body[op].get(n).and_then(|a| mlirformat::Const::try_from(&a).ok()).and_then(|c| c.as_int()).map(|i| i.signed());
        if int("cluster_stride").is_some_and(|s| s > 1) || !crate::TargetEnv::is_scalar(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        let cluster = int("cluster_size");
        let Some(kind) = Self::gpu_case(cr, op, "op") else { return false };
        let uniform = cr.rw.body[op].get("uniform").is_some();
        let Some(v) = Self::group_reduce(cr, ops[0], &kind, false, uniform, cluster) else { return false };
        cr.replace_values(op, &[v]);
        true
    }

    fn var_name(cr: &Cr<'_, '_, '_>, table: crate::BlockId, prefix: &str) -> alloc::string::String {
        let b = &cr.rw.body;
        let taken = |n: &str| b.block_ops(table).iter().any(|o| b[*o].get("sym_name").as_ref().and_then(symbol_text).as_deref() == Some(n));
        (0..).map(|i| format!("{prefix}{i}")).find(|n| !taken(n)).expect("a free name")
    }

    #[convert(gpu::PrintfOp)]
    fn printf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::PrintfOp<'a>) -> bool {
        let Some(args) = Cr::one_to_one(operands) else { return false };
        let b = &cr.rw.body;
        let mut at = b.parent_op(op);
        while let Some(o) = at.filter(|o| !b[*o].is::<spirv::ModuleOp>()) {
            at = b.parent_op(o);
        }
        let Some(module) = at else { return false };
        let table = b.top_block(module);
        let Some(Attribute::Str { lit, .. }) = b[op].get("format") else { return false };
        let mut bytes = crate::unescape(&lit);
        bytes.push(0);
        let var = Self::var_name(cr, table, "printfMsg");
        let i8t = Type::int(8);
        let saved = cr.rw.ip;
        cr.rw.set_start(table);
        let mut parts = Vec::new();
        for c in bytes {
            let name = Self::var_name(cr, table, &format!("{var}_sc"));
            cr.rw.emit_or_fold(spirv::SpecConstantOp::new(Attribute::str(&name), Attribute::integer(i128::from(c as i8), i8t.clone())));
            parts.push(Attribute::SymbolRef(vec![name.into()]));
        }
        let arr = mlirformat::spirv_types::SpirvType::array(parts.len() as u32, i8t.clone(), 0);
        let scc = format!("{var}_scc");
        cr.rw.emit_or_fold(spirv::SpecConstantCompositeOp::new(Attribute::Type(arr.clone()), Attribute::str(&scc), Attribute::Array(parts)));
        let ptr = mlirformat::spirv_types::SpirvType::ptr(arr, "UniformConstant");
        let mut g = OpData::build("spirv.GlobalVariable").with("type", Attribute::Type(ptr.clone())).with("sym_name", Attribute::str(&var)).with("initializer", Attribute::SymbolRef(vec![scc.into()]));
        g.attributes.push(NamedAttr { name: "Constant".into(), value: None });
        cr.rw.create(g, &[]);
        cr.rw.ip = saved;
        let addr = cr.emit(spirv::AddressOfOp::new(Attribute::SymbolRef(vec![var.into()]), ptr));
        let fmt = cr.emit(spirv::BitcastOp::new(addr, cr.ty(addr), mlirformat::spirv_types::SpirvType::ptr(i8t, "UniformConstant")));
        let mut ops = vec![fmt];
        ops.extend(args);
        cr.gen1::<spirv::CLPrintfOp>(&ops, Type::int(32));
        cr.erase(op);
        true
    }

    #[convert(gpu::BarrierOp)]
    fn barrier<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::BarrierOp<'a>) -> bool {
        let scope = match cr.rw.body[op].get("scope") {
            Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("cluster")) => return false,
            Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("subgroup")) => "Subgroup",
            _ => "Workgroup",
        };
        let memory = Cr::spirv_enum("scope", "Workgroup");
        let semantics = Cr::spirv_enum("memory_semantics", "AcquireRelease|WorkgroupMemory");
        match operands.first().and_then(|g| g.first()) {
            Some(named) => {
                let data = OpData::build("spirv.MemoryNamedBarrier").operands(&[*named]).with("memory_scope", memory).with("memory_semantics", semantics);
                cr.replace_new(op, data, &[]);
            }
            None => {
                let data = OpData::build("spirv.ControlBarrier").with("execution_scope", Cr::spirv_enum("scope", scope)).with("memory_scope", memory).with("memory_semantics", semantics);
                cr.replace_new(op, data, &[]);
            }
        }
        true
    }

    #[convert(gpu::InitializeNamedBarrierOp)]
    fn initialize_named_barrier<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::InitializeNamedBarrierOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        cr.replace_by(op, spirv::NamedBarrierInitializeOp::new(ops[0], Type::int(32), mlirformat::spirv_types::SpirvType::NamedBarrier.into()));
        true
    }

    #[convert(gpu::SubgroupBroadcastOp)]
    fn subgroup_broadcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::SubgroupBroadcastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(kind) = Self::gpu_case(cr, op, "broadcast_type") else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        let scope = Cr::spirv_enum("scope", "Subgroup");
        let data = match &*kind {
            "specific_lane" => OpData::build("spirv.GroupNonUniformBroadcast").operands(&ops),
            "first_active_lane" => OpData::build("spirv.GroupNonUniformBroadcastFirst").operands(&ops[..1]),
            _ => return false,
        };
        cr.replace_new(op, data.with("execution_scope", scope), &[ty]);
        true
    }

    #[convert(gpu::BallotOp)]
    fn ballot<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::BallotOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let width = match cr.rw.body[cr.rw.body[op].results[0]].ty {
            Type::Integer { width: w @ (32 | 64), .. } => w,
            _ => return false,
        };
        let words = Type::vector(&[4], &[false], Type::int(32));
        let ballot = cr.emit(spirv::GroupNonUniformBallotOp::new(ops[0], Cr::spirv_enum("scope", "Subgroup"), Type::I1, words));
        let word = |cr: &mut Cr<'_, 'a, '_>, i: i128| cr.emit(spirv::CompositeExtractOp::new(ballot, Attribute::Array(vec![Attribute::integer(i, Type::int(32))]), cr.ty(ballot), Type::int(32)));
        let low = word(cr, 0);
        if width == 32 {
            cr.replace_values(op, &[low]);
            return true;
        }
        let high = word(cr, 1);
        let i64t = Type::int(64);
        let low = cr.emit(spirv::UConvertOp::new(low, cr.ty(low), i64t.clone()));
        let high = cr.emit(spirv::UConvertOp::new(high, cr.ty(high), i64t.clone()));
        let shift = cr.emit(spirv::ConstantOp::new(Attribute::integer(32, i64t.clone()), i64t.clone()));
        let high = cr.emit(spirv::ShiftLeftLogicalOp::new(high, shift, cr.ty(shift), i64t.clone()));
        let r = cr.emit(spirv::BitwiseOrOp::new(low, high, i64t));
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(gpu::ReturnOp)]
    fn ret<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::ReturnOp<'a>) -> bool {
        if !operands.is_empty() {
            return false;
        }
        cr.replace_by(op, spirv::ReturnOp::new());
        true
    }

    #[convert(gpu::GPUModuleOp)]
    fn module<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::GPUModuleOp<'a>) -> bool {
        let memory = if o.kernel {
            "OpenCL"
        } else if o.shader {
            "GLSL450"
        } else {
            return false;
        };
        let addressing = o.addressing;
        let Some(name) = cr.rw.body[op].get("sym_name").as_ref().and_then(symbol_text) else { return false };
        let mut data = OpData::build("spirv.module")
            .with("addressing_model", Cr::spirv_enum("addressing_model", addressing))
            .with("memory_model", Cr::spirv_enum("memory_model", memory))
            .with("sym_name", Attribute::str(&format!("__spv__{name}")));
        let env = cr.rw.body[op].get("spirv.target_env").or_else(|| match cr.rw.body[op].get("targets") {
            Some(Attribute::Array(ts)) => ts.iter().find(|t| matches!(t, Attribute::Extended { ext, .. } if ext.name == "spirv.target_env")).cloned(),
            _ => None,
        });
        if let Some(env) = env {
            data.set("spirv.target_env", env);
        }
        let region = cr.rw.body[op].regions()[0];
        cr.rw.set_before(op);
        let new = cr.rw.create_with(data, &[], |b, m| {
            b.add_region(m);
        });
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(region, into, None);
        cr.erase(op);
        true
    }

    fn arg_abi<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, inputs: &[Type<'a>], o: GpuSpirvOptions) -> Option<Vec<Option<Attribute<'a>>>> {
        let given: Vec<Option<Attribute<'a>>> = (0..inputs.len()).map(|i| Self::arg_attr(cr, op, i, "spirv.interface_var_abi")).collect();
        if o.interface_abi && given.iter().all(Option::is_none) {
            return Some(
                inputs
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        let scalar = matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_));
                        let sc = if scalar { ", StorageBuffer" } else { "" };
                        Some(Attribute::dialect_with("spirv.interface_var_abi", format_args!("(0, {i}){sc}")))
                    })
                    .collect(),
            );
        }
        if !o.interface_abi && given.iter().all(Option::is_none) {
            return Some(Vec::new());
        }
        given.iter().all(Option::is_some).then_some(given)
    }

    fn arg_attr<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, i: usize, name: &str) -> Option<Attribute<'a>> {
        let Some(Attribute::Array(dicts)) = cr.rw.body[op].get("arg_attrs") else { return None };
        let Some(Attribute::Dict(d)) = dicts.get(i) else { return None };
        d.iter().find(|a| a.name == name).and_then(|a| a.value.clone())
    }

    #[convert(gpu_hand::Func)]
    fn func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu_hand::Func<'a>) -> bool {
        if !cr.rw.body[op].gpu_kernel() {
            return false;
        }
        let Some(Attribute::Type(Type::Function(fty))) = cr.rw.body[op].get("function_type") else { return false };
        let Some(abi) = Self::arg_abi(cr, op, &fty.inputs, o) else { return false };
        let Some(entry) = cr.rw.body[op].get("spirv.entry_point_abi") else { return false };
        if !fty.results.is_empty() || (!abi.is_empty() && abi.len() != fty.inputs.len()) {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let mut sig = SignatureConversion::new(fty.inputs.len());
        for (i, t) in fty.inputs.iter().enumerate() {
            let Some(c) = tc.convert(t) else { return false };
            sig.add_inputs(i, vec![c]);
        }
        let new_ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs: sig.converted_types().to_vec(), results: Vec::new() }));
        let mut data = OpData::build("spirv.func")
            .with("sym_name", cr.rw.body[op].get("sym_name").unwrap_or(Attribute::Unit))
            .with("function_type", Attribute::Type(new_ty))
            .with("function_control", Cr::spirv_enum("function_control", "None"));
        for a in cr.all_attrs(op) {
            if !matches!(&*a.name, "function_type" | "sym_name" | "gpu.kernel") {
                data.set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
        }
        if !abi.is_empty() {
            let mut dicts: Vec<Attribute<'a>> = match data.get("arg_attrs") {
                Some(Attribute::Array(d)) => d.clone(),
                _ => vec![Attribute::Dict(Vec::new()); fty.inputs.len()],
            };
            for (d, a) in dicts.iter_mut().zip(abi) {
                let Attribute::Dict(entries) = d else { return false };
                entries.retain(|e| e.name != "spirv.interface_var_abi");
                entries.push(NamedAttr { name: "spirv.interface_var_abi".into(), value: a });
                entries.sort_by(|x, y| x.name.cmp(&y.name));
            }
            data.set("arg_attrs", Attribute::Array(dicts));
        }
        data.set("spirv.entry_point_abi", entry);
        let region = cr.rw.body[op].regions()[0];
        cr.rw.set_before(op);
        let new = cr.rw.create_with(data, &[], |b, f| {
            b.add_region(f);
        });
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(region, into, None);
        let Some(current) = cr.current else { return false };
        if cr.convert_region_types(into, current, Some(&sig)).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }
}
