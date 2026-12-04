use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{gpu, gpu_hand};

use crate::patterns;
use mlirformat::{Attribute, FunctionType, NamedAttr, Type};

use crate::spirv_symbol_text as symbol_text;
use crate::{ConversionRewriter, OpId, SignatureConversion, ValueId};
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
    fn dim(dimension: &Attribute<'_>) -> Option<i64> {
        let Attribute::Extended { ext, .. } = dimension else { return None };
        match ext.body.as_deref()?.trim_start_matches('<').trim_end_matches('>').trim().strip_prefix("dim ")? {
            "x" => Some(0),
            "y" => Some(1),
            "z" => Some(2),
            _ => None,
        }
    }

    #[convert(gpu::BlockIdOp)]
    fn block_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, g: gpu::BlockIdOp<'a>) -> bool {
        Self::launch_config(cr, op, o, &g.dimension, "WorkgroupId")
    }

    #[convert(gpu::GridDimOp)]
    fn grid_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, g: gpu::GridDimOp<'a>) -> bool {
        Self::launch_config(cr, op, o, &g.dimension, "NumWorkgroups")
    }

    #[convert(gpu::BlockDimOp)]
    fn block_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, g: gpu::BlockDimOp<'a>) -> bool {
        Self::launch_config(cr, op, o, &g.dimension, "WorkgroupSize")
    }

    #[convert(gpu::ThreadIdOp)]
    fn thread_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, g: gpu::ThreadIdOp<'a>) -> bool {
        Self::launch_config(cr, op, o, &g.dimension, "LocalInvocationId")
    }

    #[convert(gpu::GlobalIdOp)]
    fn global_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, g: gpu::GlobalIdOp<'a>) -> bool {
        Self::launch_config(cr, op, o, &g.dimension, "GlobalInvocationId")
    }

    #[convert(gpu::SubgroupIdOp)]
    fn subgroup_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::SubgroupIdOp<'a>) -> bool {
        Self::single_dim(cr, op, o, "SubgroupId")
    }

    #[convert(gpu::NumSubgroupsOp)]
    fn num_subgroups<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::NumSubgroupsOp<'a>) -> bool {
        Self::single_dim(cr, op, o, "NumSubgroups")
    }

    #[convert(gpu::SubgroupSizeOp)]
    fn subgroup_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::SubgroupSizeOp<'a>) -> bool {
        Self::single_dim(cr, op, o, "SubgroupSize")
    }

    #[convert(gpu::LaneIdOp)]
    fn lane_id_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::LaneIdOp<'a>) -> bool {
        Self::single_dim(cr, op, o, "SubgroupLocalInvocationId")
    }

    /// A launch-configuration op of `dimension`, as the `builtin` vector's element
    fn launch_config<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: GpuSpirvOptions, dimension: &Attribute<'a>, builtin: &str) -> bool {
        let Some(d) = Self::dim(dimension) else { return false };
        if builtin == "WorkgroupSize"
            && let Some(size) = Self::workgroup_size(cr, op)
        {
            let r = cr.rw.body[op].results[0];
            let Some(t) = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[r].ty)) else { return false };
            let c = cr.spirv_const(t.clone(), Attribute::integer(i128::from(size[d as usize]), t));
            cr.replace_values(op, &[c]);
            return true;
        }
        let ty = if o.shader { Type::int(32) } else { o.index() };
        let Some(vector) = cr.builtin_value(op, builtin, ty.clone()) else { return false };
        let mut v = cr.emit(spirv::CompositeExtractOp::new(vector, Attribute::int_array_of(32, &[d]), cr.ty(vector), ty.clone()));
        if o.shader && ty != o.index() {
            v = cr.emit(spirv::UConvertOp { operand: v, operand_ty: cr.ty(v), result: o.index(), ..Default::default() });
        }
        cr.replace_values(op, &[v]);
        true
    }

    fn workgroup_size(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<Vec<i64>> {
        let b = &cr.rw.body;
        let mut at = b.parent_op(op);
        while let Some(f) = at {
            if b[f].is::<gpu_hand::Func>() || b[f].is::<spirv::FuncOp>() || b[f].is::<func::FuncOp>() {
                let Some(Attribute::Extended { ext, .. }) = b[f].get("spirv.entry_point_abi") else { return None };
                let body = ext.body.as_deref()?;
                let list = body.split("workgroup_size").nth(1)?.split('[').nth(1)?.split(']').next()?;
                return list.split(',').map(|x| x.trim().parse().ok()).collect();
            }
            at = b.parent_op(f);
        }
        None
    }

    /// A subgroup query op, as the 32-bit `builtin` scalar
    fn single_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: GpuSpirvOptions, builtin: &str) -> bool {
        let Some(mut v) = cr.builtin_value(op, builtin, Type::int(32)) else { return false };
        if o.index() != Type::int(32) {
            v = cr.emit(spirv::UConvertOp { operand: v, operand_ty: cr.ty(v), result: o.index(), ..Default::default() });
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
        cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((p) as i64).expect("case"), lhs: l, rhs: r, ty: cr.ty(l), result: Type::I1, ..Default::default() })
    }

    fn lane_id<'a>(cr: &mut Cr<'_, 'a, '_>, width: i128) -> ValueId {
        cr.emit(gpu::LaneIdOp { upper_bound: Some(Attribute::integer(width, Type::Index)), result: Type::Index, ..Default::default() })
    }

    #[convert(gpu::ShuffleOp)]
    fn shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuSpirvOptions, _: gpu::ShuffleOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let width_v = cr.rw.body[op].operands()[2];
        let Some(width) = cr.rw.body.int_constant(width_v).filter(|w| *w == i128::from(o.subgroup_size)) else { return false };
        let Some(mode) = Self::gpu_case(cr, op, "mode") else { return false };
        let (value, offset) = (ops[0], ops[1]);
        let ty = cr.rw.body[value].ty.clone();
        let (scope, ot) = (Cr::spirv_enum("scope", "Subgroup"), cr.ty(offset));
        let r = match &*mode {
            "xor" => cr.emit(spirv::GroupNonUniformShuffleXorOp { value, mask: offset, execution_scope: scope, mask_ty: ot, result: ty, ..Default::default() }),
            "idx" => cr.emit(spirv::GroupNonUniformShuffleOp { value, id: offset, execution_scope: scope, id_ty: ot, result: ty, ..Default::default() }),
            "down" => cr.emit(spirv::GroupNonUniformShuffleDownOp { value, delta: offset, execution_scope: scope, delta_ty: ot, result: ty, ..Default::default() }),
            "up" => cr.emit(spirv::GroupNonUniformShuffleUpOp { value, delta: offset, execution_scope: scope, delta_ty: ot, result: ty, ..Default::default() }),
            _ => return false,
        };
        let valid = match &*mode {
            "down" => {
                let lane = Self::lane_id(cr, width);
                let sum = cr.emit(arith::AddI { lhs: lane, rhs: offset, result: Type::Index, ..Default::default() });
                Self::cmpi(cr, 6, sum, ops[2])
            }
            "up" => {
                let lane = Self::lane_id(cr, width);
                let diff = cr.emit(arith::SubI { lhs: lane, rhs: offset, result: Type::Index, ..Default::default() });
                let zero = cr.emit(arith::Constant { value: Attribute::i32(0), result: Type::int(32), ..Default::default() });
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
        let off = cr.emit(arith::Constant { value: offset, result: i32t.clone(), ..Default::default() });
        let wv = cr.emit(arith::Constant { value: width_a, result: i32t, ..Default::default() });
        let ty = cr.rw.body[ops[0]].ty.clone();
        let r = cr.emit(spirv::GroupNonUniformRotateKHROp { value: ops[0], delta: off, cluster_size: alloc::vec![wv], execution_scope: Cr::spirv_enum("scope", "Subgroup"), delta_ty: cr.ty(off), cluster_size_ty: alloc::vec![cr.ty(wv)], result: ty, ..Default::default() });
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
        let scope = Cr::spirv_enum("scope", if workgroup { "Workgroup" } else { "Subgroup" });
        let group = Cr::spirv_enum("group_operation", if cluster.is_some() { "ClusteredReduce" } else { "Reduce" });
        let clusters: Vec<ValueId> = match cluster {
            Some(c) if !uniform => vec![cr.spirv_const(Type::int(32), Attribute::integer(c, Type::int(32)))],
            _ => Vec::new(),
        };
        let cluster_tys = cr.rw.body.types(&clusters);
        let t = ty.clone();
        macro_rules! reduce {
            ($u:ident, $nu:ident) => {
                if uniform {
                    alloc::boxed::Box::new(spirv::$u::new(arg, scope, group, t)) as alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>
                } else {
                    alloc::boxed::Box::new(spirv::$nu::new(arg, clusters, scope, group, ty, cluster_tys, t))
                }
            };
        }
        let new = match (kind, float) {
            ("add", false) => reduce!(GroupIAddOp, GroupNonUniformIAddOp),
            ("add", true) => reduce!(GroupFAddOp, GroupNonUniformFAddOp),
            ("mul", false) => reduce!(GroupIMulKHROp, GroupNonUniformIMulOp),
            ("mul", true) => reduce!(GroupFMulKHROp, GroupNonUniformFMulOp),
            ("minui", false) => reduce!(GroupUMinOp, GroupNonUniformUMinOp),
            ("minsi", false) => reduce!(GroupSMinOp, GroupNonUniformSMinOp),
            ("minnumf" | "minimumf", true) => reduce!(GroupFMinOp, GroupNonUniformFMinOp),
            ("maxui", false) => reduce!(GroupUMaxOp, GroupNonUniformUMaxOp),
            ("maxsi", false) => reduce!(GroupSMaxOp, GroupNonUniformSMaxOp),
            ("maxnumf" | "maximumf", true) => reduce!(GroupFMaxOp, GroupNonUniformFMaxOp),
            _ => return None,
        };
        let o = cr.rw.emit_box(new);
        Some(cr.rw.body[o].results[0])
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
        let g = cr.rw.emit(spirv::GlobalVariableOp::new(Attribute::Type(ptr.clone()), Attribute::str(&var), Some(Attribute::SymbolRef(vec![scc.into()])), None, None, None, None, None));
        cr.rw.body[g].set("Constant", Attribute::Unit);
        cr.rw.ip = saved;
        let addr = cr.emit(spirv::AddressOfOp { variable: Attribute::SymbolRef(vec![var.into()]), pointer: ptr, ..Default::default() });
        let fmt = cr.emit(spirv::BitcastOp { operand: addr, operand_ty: cr.ty(addr), result: mlirformat::spirv_types::SpirvType::ptr(i8t, "UniformConstant"), ..Default::default() });
        let mut ops = vec![fmt];
        ops.extend(args);
        { let o_: &[ValueId] = &ops; cr.emit(spirv::CLPrintfOp { format: o_[0], arguments: o_[1..].to_vec(), format_ty: cr.ty(o_[0]), arguments_ty: cr.rw.body.types(&o_[1..]), result: Type::int(32), ..Default::default() }) };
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
                cr.replace_by(op, spirv::MemoryNamedBarrierOp { named_barrier: *named, memory_scope: memory, memory_semantics: semantics, named_barrier_ty: cr.ty(*named), ..Default::default() });
            }
            None => {
                cr.replace_by(op, spirv::ControlBarrierOp { execution_scope: Cr::spirv_enum("scope", scope), memory_scope: memory, memory_semantics: semantics, ..Default::default() });
            }
        }
        true
    }

    #[convert(gpu::InitializeNamedBarrierOp)]
    fn initialize_named_barrier<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::InitializeNamedBarrierOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        cr.replace_by(op, spirv::NamedBarrierInitializeOp { subgroup_count: ops[0], subgroup_count_ty: Type::int(32), result: mlirformat::spirv_types::SpirvType::NamedBarrier.into(), ..Default::default() });
        true
    }

    #[convert(gpu::SubgroupBroadcastOp)]
    fn subgroup_broadcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::SubgroupBroadcastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(kind) = Self::gpu_case(cr, op, "broadcast_type") else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        let scope = Cr::spirv_enum("scope", "Subgroup");
        match &*kind {
            "specific_lane" => {
                let it = cr.ty(ops[1]);
                cr.replace_by(op, spirv::GroupNonUniformBroadcastOp { value: ops[0], id: ops[1], execution_scope: scope, id_ty: it, result: ty, ..Default::default() })
            }
            "first_active_lane" => cr.replace_by(op, spirv::GroupNonUniformBroadcastFirstOp { value: ops[0], execution_scope: scope, result: ty, ..Default::default() }),
            _ => return false,
        };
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
        let ballot = cr.emit(spirv::GroupNonUniformBallotOp { predicate: ops[0], execution_scope: Cr::spirv_enum("scope", "Subgroup"), predicate_ty: Type::I1, result: words, ..Default::default() });
        let word = |cr: &mut Cr<'_, 'a, '_>, i: i128| cr.emit(spirv::CompositeExtractOp::new(ballot, Attribute::Array(vec![Attribute::integer(i, Type::int(32))]), cr.ty(ballot), Type::int(32)));
        let low = word(cr, 0);
        if width == 32 {
            cr.replace_values(op, &[low]);
            return true;
        }
        let high = word(cr, 1);
        let i64t = Type::int(64);
        let low = cr.emit(spirv::UConvertOp { operand: low, operand_ty: cr.ty(low), result: i64t.clone(), ..Default::default() });
        let high = cr.emit(spirv::UConvertOp { operand: high, operand_ty: cr.ty(high), result: i64t.clone(), ..Default::default() });
        let shift = cr.emit(spirv::ConstantOp::new(Attribute::integer(32, i64t.clone()), i64t.clone()));
        let high = cr.emit(spirv::ShiftLeftLogicalOp { operand1: high, operand2: shift, operand2_ty: cr.ty(shift), result: i64t.clone(), ..Default::default() });
        let r = cr.emit(spirv::BitwiseOrOp { operand1: low, operand2: high, result: i64t, ..Default::default() });
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(gpu::ReturnOp)]
    fn ret<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuSpirvOptions, _: gpu::ReturnOp<'a>) -> bool {
        if !operands.is_empty() {
            return false;
        }
        cr.replace_by(op, spirv::ReturnOp { ..Default::default() });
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
        let env = cr.rw.body[op].get("spirv.target_env").or_else(|| match cr.rw.body[op].get("targets") {
            Some(Attribute::Array(ts)) => ts.iter().find(|t| matches!(t, Attribute::Extended { ext, .. } if ext.name == "spirv.target_env")).cloned(),
            _ => None,
        });
        let region = cr.rw.body[op].regions()[0];
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let module = spirv::ModuleOp { addressing_model: Cr::spirv_enum("addressing_model", addressing), memory_model: Cr::spirv_enum("memory_model", memory), sym_name: Some(Attribute::str(&format!("__spv__{name}"))), region: body, ..Default::default() };
        let new = cr.rw.emit_with(alloc::boxed::Box::new(module), |b, m| {
            if let Some(env) = env {
                b[m].set("spirv.target_env", env);
            }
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
        let name = cr.rw.body[op].get("sym_name").unwrap_or(Attribute::Unit);
        let attrs: Vec<_> = cr.all_attrs(op).into_iter().filter(|a| !matches!(&*a.name, "function_type" | "sym_name" | "gpu.kernel" | "arg_attrs")).collect();
        let mut arg_attrs = cr.rw.body[op].get("arg_attrs");
        if !abi.is_empty() {
            let mut dicts: Vec<Attribute<'a>> = match arg_attrs {
                Some(Attribute::Array(d)) => d.clone(),
                _ => vec![Attribute::Dict(Vec::new()); fty.inputs.len()],
            };
            for (d, a) in dicts.iter_mut().zip(abi) {
                let Attribute::Dict(entries) = d else { return false };
                entries.retain(|e| e.name != "spirv.interface_var_abi");
                entries.push(NamedAttr { name: "spirv.interface_var_abi".into(), value: a });
                entries.sort_by(|x, y| x.name.cmp(&y.name));
            }
            arg_attrs = Some(Attribute::Array(dicts));
        }
        let region = cr.rw.body[op].regions()[0];
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let func = spirv::FuncOp { function_type: Attribute::Type(new_ty), arg_attrs, sym_name: name, function_control: Cr::spirv_enum("function_control", "None"), body, ..Default::default() };
        let new = cr.rw.emit_with(alloc::boxed::Box::new(func), |b, f| {
            for a in attrs {
                b[f].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
            b[f].set("spirv.entry_point_abi", entry);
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
