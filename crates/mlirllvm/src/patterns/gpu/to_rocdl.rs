use alloc::vec;
use crate::{LlvmAttrs, LlvmTarget};
use alloc::vec::Vec;
use mlirformat::gpu;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, ShapedKind, Type};

use crate::{AddressSpace, BarrierScope, BroadcastType, Dimension, ShuffleMode};
use super::index::{constant_range, IndexKind, IndexLowering};
use crate::patterns;
use crate::{AmdChipset, ConversionRewriter, LlvmOptions, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{arith, llvm, rocdl};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const THREAD_ID: IndexLowering = IndexLowering { axes: crate::index_axes!(rocdl::ThreadIdXOp, rocdl::ThreadIdYOp, rocdl::ThreadIdZOp), kind: IndexKind::Block, dim: false };
const BLOCK_ID: IndexLowering = IndexLowering { axes: crate::index_axes!(rocdl::BlockIdXOp, rocdl::BlockIdYOp, rocdl::BlockIdZOp), kind: IndexKind::Grid, dim: false };

#[derive(Debug, Clone, Copy)]
pub struct GpuRocdlOptions {
    pub llvm: LlvmOptions,
    pub chipset: AmdChipset,
}

const GFX12: u32 = 12;

const CLUSTER_BARRIERS: AmdChipset = AmdChipset { major: 12, minor: 5, stepping: 0 };

const WHOLE_WORKGROUP_BARRIER: i64 = -1;
const WHOLE_CLUSTER_BARRIER: i64 = -3;

const NAMED_BARRIER_WAIT: i64 = 1;

const NAMED_BARRIER_GLOBAL: &str = "__named_barrier";
const NAMED_BARRIER_TYPE: &str = "amdgcn.named.barrier";

const LDS_ADDRESS_SPACE: u32 = 3;
const ORDERING_RELEASE: i64 = 5;
const ORDERING_ACQUIRE: i64 = 4;

const LLVM_NSW_NUW: i64 = 3;

const MAX_THREADS_PER_BLOCK_DIM: i64 = 1024;

pub struct GpuToRocdl;

#[patterns(converter, options = GpuRocdlOptions)]
impl GpuToRocdl {
    #[convert(gpu::ThreadIdOp)]
    fn thread_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, index: gpu::ThreadIdOp<'a>) -> bool {
        cr.gpu_index(op, o.llvm, &THREAD_ID, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::BlockIdOp)]
    fn block_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, index: gpu::BlockIdOp<'a>) -> bool {
        cr.gpu_index(op, o.llvm, &BLOCK_ID, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::BlockDimOp)]
    fn block_dim<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, dim: gpu::BlockDimOp<'a>) -> bool {
        Self::dim_call(cr, op, o, IndexKind::Block, &dim.dimension, dim.upper_bound.as_ref())
    }

    #[convert(gpu::GridDimOp)]
    fn grid_dim<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, dim: gpu::GridDimOp<'a>) -> bool {
        Self::dim_call(cr, op, o, IndexKind::Grid, &dim.dimension, dim.upper_bound.as_ref())
    }

    #[convert(gpu::BarrierOp)]
    fn barrier<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRocdlOptions, barrier: gpu::BarrierOp<'a>) -> bool {
        let scope = barrier.scope.as_ref().and_then(|a| BarrierScope::try_from(a).ok()).unwrap_or(BarrierScope::Workgroup);
        let spaces: Option<Vec<AddressSpace>> = match &barrier.address_spaces {
            Some(Attribute::Array(xs)) => xs.iter().map(|x| AddressSpace::try_from(x).ok()).collect(),
            _ => None,
        };
        let gfx12 = o.chipset.major >= GFX12;
        if let Some(named) = operands.iter().find_map(|v| v.first().copied()) {
            if scope != BarrierScope::Workgroup || !gfx12 {
                return false;
            }
            cr.rw.set_before(op);
            Self::fence(cr, spaces.as_deref(), "workgroup", ORDERING_RELEASE);
            cr.rw.emit(rocdl::BarrierJoinOp { ptr: named, ptr_ty: cr.rw.body[named].ty.clone(), ..Default::default() });
            cr.rw.emit(rocdl::BarrierSignalVarOp { ptr: named, member_cnt: Attribute::i32(0), ptr_ty: cr.rw.body[named].ty.clone(), ..Default::default() });
            cr.rw.emit(rocdl::BarrierWaitOp { id: Attribute::of_int(NAMED_BARRIER_WAIT.into(), Type::int(16)), ..Default::default() });
            Self::fence(cr, spaces.as_deref(), "workgroup", ORDERING_ACQUIRE);
            cr.erase(op);
            return true;
        }
        let (sync, ops): (&str, Vec<alloc::boxed::Box<dyn mlirformat::Op<'_> + '_>>) = match scope {
            BarrierScope::Subgroup => ("wavefront", vec![alloc::boxed::Box::new(rocdl::WaveBarrierOp::default())]),
            BarrierScope::Cluster => {
                if o.chipset < CLUSTER_BARRIERS {
                    return false;
                }
                ("cluster", Self::signal_wait(WHOLE_CLUSTER_BARRIER))
            }
            BarrierScope::Workgroup if gfx12 => ("workgroup", Self::signal_wait(WHOLE_WORKGROUP_BARRIER)),
            BarrierScope::Workgroup => ("workgroup", vec![alloc::boxed::Box::new(rocdl::SBarrierOp::default())]),
        };
        cr.rw.set_before(op);
        Self::fence(cr, spaces.as_deref(), sync, ORDERING_RELEASE);
        for o in ops {
            cr.rw.emit_box(o);
        }
        Self::fence(cr, spaces.as_deref(), sync, ORDERING_ACQUIRE);
        cr.erase(op);
        true
    }

    #[convert(gpu::InitializeNamedBarrierOp)]
    fn initialize_named_barrier<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, _: gpu::InitializeNamedBarrierOp<'a>) -> bool {
        if o.chipset.major < GFX12 {
            return false;
        }
        let b = &*cr.rw.body;
        let Some(count) = b.int_constant(b[op].operands()[0]) else { return false };
        let mut func = b.parent_op(op);
        while let Some(f) = func.filter(|f| !b.has(*f, mlirformat::Trait::FunctionOpInterface)) {
            func = b.parent_op(f);
        }
        let Some(table) = func.and_then(|f| b.parent_op(f)).filter(|t| b.is_symbol_table(*t)) else { return false };
        let name = b.unique_symbol(table, NAMED_BARRIER_GLOBAL, None);
        let target = Type::Extended(alloc::boxed::Box::new(mlirformat::Extended { name: "llvm.target".into(), body: Some(alloc::format!("<\"{NAMED_BARRIER_TYPE}\", 0>").into()), params: Vec::new() }));
        let lds = Type::from(LlvmType::Ptr(LDS_ADDRESS_SPACE));
        let loc = b[op].loc().clone();
        let saved = cr.rw.ip;
        let block = cr.rw.body.top_block(table);
        cr.rw.set_end(block);
        let initializer = cr.rw.new_region();
        cr.rw.emit(llvm::GlobalOp {
            addr_space: Some(Attribute::i32(LDS_ADDRESS_SPACE.into())),
            global_type: Attribute::Type(target.clone()),
            linkage: Attribute::dialect("llvm.linkage", "<internal>"),
            sym_name: Attribute::str(&name),
            initializer,
            loc: loc.clone(),
            ..Default::default()
        });
        let init = cr.rw.body.add_block(initializer, &[]);
        cr.rw.set_start(init);
        let pv = cr.emit(llvm::PoisonOp { res: target, loc: loc.clone(), ..Default::default() });
        cr.rw.emit(llvm::ReturnOp { arg: vec![pv], arg_ty: vec![cr.ty(pv)], loc, ..Default::default() });
        cr.rw.ip = saved;
        cr.rw.set_before(op);
        let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![name.into()]), res: lds, ..Default::default() });
        cr.rw.emit(rocdl::BarrierInitOp { ptr: addr, member_cnt: Attribute::of_int(count, Type::int(32)), ptr_ty: cr.rw.body[addr].ty.clone(), ..Default::default() });
        cr.replace(op, vec![vec![addr]]);
        true
    }

    #[convert(gpu::SubgroupIdOp)]
    fn subgroup_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, id: gpu::SubgroupIdOp<'a>) -> bool {
        let i32t = Type::int(32);
        cr.rw.set_before(op);
        let id = if o.chipset.major >= GFX12 {
            let range = match &id.upper_bound {
                Some(Attribute::Int { lit, .. }) => Some(constant_range(0, lit.parse().unwrap_or(0))),
                _ => None,
            };
            cr.emit(rocdl::WaveId { range, res: i32t.clone(), ..Default::default() })
        } else {
            let mut tid = Vec::new();
            for d in [Dimension::X, Dimension::Y, Dimension::Z] {
                let range = cr.known_bound(op, IndexKind::Block, d).map(|ub| constant_range(0, ub));
                tid.push(match d {
                    Dimension::X => cr.emit(rocdl::ThreadIdXOp { range, res: i32t.clone(), ..Default::default() }),
                    Dimension::Y => cr.emit(rocdl::ThreadIdYOp { range, res: i32t.clone(), ..Default::default() }),
                    Dimension::Z => cr.emit(rocdl::ThreadIdZOp { range, res: i32t.clone(), ..Default::default() }),
                });
            }
            let flags = || Attribute::i32(LLVM_NSW_NUW);
            let mut dim = Vec::new();
            for d in [Dimension::X, Dimension::Y] {
                let v = Self::known_or_ockl(cr, op, IndexKind::Block, d, None);
                dim.push(cr.emit(llvm::TruncOp { arg: v, overflow_flags: Some(flags()), arg_ty: cr.ty(v), res: i32t.clone(), ..Default::default() }));
            }
            /// `to` of `a` and `b`, an i32 with no signed or unsigned wrap
            fn arith<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, b: ValueId) -> ValueId {
                cr.llvm_op(to, &[a, b], Type::int(32), &LlvmAttrs { overflow: Some(Attribute::i32(LLVM_NSW_NUW)), ..LlvmAttrs::default() })
            }
            let yz = arith(cr, crate::map_target!(mlirformat::llvm::MulOp), dim[1], tid[2]);
            let inner = arith(cr, crate::map_target!(mlirformat::llvm::AddOp), tid[1], yz);
            let xi = arith(cr, crate::map_target!(mlirformat::llvm::MulOp), dim[0], inner);
            let linear = arith(cr, crate::map_target!(mlirformat::llvm::AddOp), tid[0], xi);
            let size = cr.emit(rocdl::WavefrontSizeOp { res: i32t.clone(), ..Default::default() });
            cr.emit(llvm::UDivOp { lhs: linear, rhs: size, res: i32t, ..Default::default() })
        };
        let r = cr.fit_index(id, o.llvm);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(gpu::BallotOp)]
    fn ballot<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRocdlOptions, _: gpu::BallotOp<'a>) -> bool {
        let t = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        if !matches!(t.bit_width(), Some(32 | 64)) || !matches!(t, Type::Integer { .. }) {
            return false;
        }
        cr.replace_by(op, rocdl::BallotOp { pred: operands[0][0], pred_ty: Type::I1, res: t, ..Default::default() });
        true
    }

    fn lane(cr: &mut Cr<'_, '_, '_>) -> ValueId {
        let i32t = Type::int(32);
        let zero = cr.emit(arith::Constant { value: Attribute::of_int(0, i32t.clone()), result: i32t.clone(), ..Default::default() });
        let minus1 = cr.emit(arith::Constant { value: Attribute::of_int(-1, i32t.clone()), result: i32t.clone(), ..Default::default() });
        let res_attrs = |hi: i64| Attribute::Array(vec![Attribute::Dict(vec![
            mlirformat::NamedAttr { name: "llvm.noundef".into(), value: None },
            mlirformat::NamedAttr { name: "llvm.range".into(), value: Some(constant_range(0, hi)) },
        ])]);
        let lo = cr.emit(rocdl::MbcntLoOp { in0: minus1, in1: zero, res_attrs: Some(res_attrs(32)), in0_ty: cr.ty(minus1), in1_ty: cr.ty(zero), res: i32t.clone(), ..Default::default() });
        cr.emit(rocdl::MbcntHiOp { in0: minus1, in1: lo, res_attrs: Some(res_attrs(64)), in0_ty: cr.ty(minus1), in1_ty: cr.ty(lo), res: i32t, ..Default::default() })
    }

    #[convert(gpu::LaneIdOp)]
    fn lane_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, _: gpu::LaneIdOp<'a>) -> bool {
        cr.rw.set_before(op);
        let l = Self::lane(cr);
        let l = cr.fit_index(l, o.llvm);
        cr.replace(op, vec![vec![l]]);
        true
    }

    #[convert(gpu::SubgroupSizeOp)]
    fn subgroup_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuRocdlOptions, size: gpu::SubgroupSizeOp<'a>) -> bool {
        let range = match size.upper_bound {
            Some(Attribute::Int { lit, .. }) => Some(constant_range(if o.chipset.major < 10 { 64 } else { 32 }, lit.parse::<i64>().unwrap_or(0) + 1)),
            _ => None,
        };
        cr.rw.set_before(op);
        let r = cr.emit(rocdl::WavefrontSizeOp { range, res: Type::int(32), ..Default::default() });
        let r = cr.fit_index(r, o.llvm);
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn readlane_type(t: &Type<'_>) -> bool {
        match t {
            Type::Float(FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64) => true,
            Type::Integer { width, .. } => matches!(width, 16 | 32 | 64),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                let n: i64 = s.dims().unwrap_or_default().iter().product();
                matches!(*s.elem, Type::Integer { width: 32, .. }) || (n == 2 && matches!(*s.elem, Type::Float(FloatKind::F16 | FloatKind::BF16) | Type::Integer { width: 16, .. }))
            }
            t => matches!(LlvmType::try_from(t), Ok(LlvmType::Ptr(_))),
        }
    }

    #[convert(gpu::SubgroupBroadcastOp)]
    fn subgroup_broadcast<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRocdlOptions, broadcast: gpu::SubgroupBroadcastOp<'a>) -> bool {
        let src = operands[0][0];
        let lane = operands.get(1).and_then(|l| l.first()).copied();
        let specific = BroadcastType::try_from(&broadcast.broadcast_type).ok() == Some(BroadcastType::SpecificLane);
        cr.rw.set_before(op);
        let read = |cr: &mut Cr<'_, '_, '_>, v: ValueId| {
            let t = cr.rw.body[v].ty.clone();
            match (specific, lane) {
                (true, Some(l)) => cr.emit(rocdl::ReadlaneOp { src0: v, src1: l, src1_ty: Type::int(32), res: t, ..Default::default() }),
                _ => cr.emit(rocdl::ReadfirstlaneOp { src: v, res: t, ..Default::default() }),
            }
        };
        let ty = cr.rw.body[src].ty.clone();
        let r = if Self::readlane_type(&ty) {
            read(cr, src)
        } else {
            let Some(parts) = cr.decompose(src, Type::int(32), true) else { return false };
            let read: Vec<ValueId> = parts.into_iter().map(|p| read(cr, p)).collect();
            cr.compose(&read, ty)
        };
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(gpu::ShuffleOp)]
    fn shuffle<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRocdlOptions, shuffle: gpu::ShuffleOp<'a>) -> bool {
        let Ok(mode) = ShuffleMode::try_from(&shuffle.mode) else { return false };
        let (value, offset, width) = (operands[0][0], operands[1][0], operands[2][0]);
        let i32t = Type::int(32);
        cr.rw.set_before(op);
        let src_lane = Self::lane(cr);
        let c = |cr: &mut Cr<'_, '_, '_>, v: i64| cr.llvm_constant(Attribute::i32(v), Type::int(32));
        /// `to` of `a` and `b`, an i32
        fn bin<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, b: ValueId) -> ValueId {
            cr.llvm_op(to, &[a, b], Type::int(32), &LlvmAttrs::default())
        }
        let zero = c(cr, 0);
        let negw = bin(cr, crate::map_target!(mlirformat::llvm::SubOp), zero, width);
        let add = bin(cr, crate::map_target!(mlirformat::llvm::AddOp), src_lane, width);
        let bound = bin(cr, crate::map_target!(mlirformat::llvm::AndOp), add, negw);
        let dst = match mode {
            ShuffleMode::Up => bin(cr, crate::map_target!(mlirformat::llvm::SubOp), src_lane, offset),
            ShuffleMode::Down => bin(cr, crate::map_target!(mlirformat::llvm::AddOp), src_lane, offset),
            ShuffleMode::Xor => bin(cr, crate::map_target!(mlirformat::llvm::XOrOp), src_lane, offset),
            ShuffleMode::Idx => offset,
        };
        let active = cr.emit(llvm::ICmpOp { lhs: dst, rhs: bound, predicate: llvm::ICmpPredicate::Slt, lhs_ty: cr.ty(dst), res: Type::int(1), ..Default::default() });
        let sel = cr.emit(llvm::SelectOp { condition: active, true_value: dst, false_value: src_lane, condition_ty: cr.ty(active), res: i32t.clone(), ..Default::default() });
        let two = c(cr, 2);
        let aligned = bin(cr, crate::map_target!(mlirformat::llvm::ShlOp), sel, two);
        let Some(parts) = cr.decompose(value, i32t.clone(), false) else { return false };
        let swizzled: Vec<ValueId> = parts.into_iter().map(|p| cr.emit(rocdl::DsBpermuteOp { index: aligned, src: p, index_ty: Type::int(32), src_ty: Type::int(32), res: Type::int(32), ..Default::default() })).collect();
        let ty = cr.rw.body[value].ty.clone();
        let r = cr.compose(&swizzled, ty);
        cr.replace(op, vec![vec![r], vec![active]]);
        true
    }
}

impl GpuToRocdl {
    fn signal_wait<'a>(id: i64) -> Vec<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        vec![
            alloc::boxed::Box::new(rocdl::BarrierSignalOp { id: Attribute::i32(id), ..Default::default() }),
            alloc::boxed::Box::new(rocdl::BarrierWaitOp { id: Attribute::of_int(id.into(), Type::int(16)), ..Default::default() }),
        ]
    }

    fn fence(cr: &mut Cr<'_, '_, '_>, spaces: Option<&[AddressSpace]>, scope: &str, ordering: i64) {
        let (global, lds) = match spaces {
            Some(s) => (s.contains(&AddressSpace::Global), s.contains(&AddressSpace::Workgroup)),
            None => (true, true),
        };
        if !global && !lds {
            return;
        }
        let mmra = match (global, lds) {
            (false, true) => Some("<\"amdgpu-synchronize-as\":\"local\">"),
            (true, false) => Some("<\"amdgpu-synchronize-as\":\"global\">"),
            _ => None,
        };
        // `llvm.mmra` is discardable: the memory model relaxation the fence carries
        let attrs = mmra.map(|tag| mlirformat::NamedAttr { name: "llvm.mmra".into(), value: Some(Attribute::dialect("llvm.mmra_tag", tag)) }).into_iter().collect();
        let ordering = llvm::AtomicOrdering::try_from(ordering).expect("an atomic ordering");
        cr.rw.emit(llvm::FenceOp { ordering, syncscope: Some(Attribute::str(scope)), attrs, ..Default::default() });
    }

    fn known_or_ockl(cr: &mut Cr<'_, '_, '_>, op: OpId, kind: IndexKind, d: Dimension, bound: Option<i64>) -> ValueId {
        let i64t = Type::int(64);
        if let Some(k) = cr.known_bound(op, kind, d) {
            return cr.llvm_constant(Attribute::of_int(k.into(), i64t.clone()), i64t);
        }
        let name = if kind == IndexKind::Block { "__ockl_get_local_size" } else { "__ockl_get_num_groups" };
        if let Some(module) = cr.module_of(op) {
            if cr.rw.body.lookup(module, name).is_none() {
                let loc = cr.rw.body[op].loc().clone();
                if let Some(f) = cr.llvm_func(module, name, vec![Type::int(32)], i64t.clone(), false) {
                    cr.rw.body[f].set_loc(loc);
                }
            }
        }
        let arg = cr.llvm_constant(Attribute::i32(d as i64), Type::int(32));
        let call = cr.llvm_call(name, &[arg], &[i64t]);
        let hi = match (bound, kind) {
            (Some(b), _) => Some(b + 1),
            (None, IndexKind::Block) => Some(MAX_THREADS_PER_BLOCK_DIM + 1),
            _ => None,
        };
        if let Some(hi) = hi {
            let range = Attribute::dialect_with("llvm.constant_range", format_args!("i64, 1, {hi}"));
            cr.rw.body[call].set("res_attrs", Attribute::Array(vec![Attribute::Dict(vec![mlirformat::NamedAttr { name: "llvm.range".into(), value: Some(range) }])]));
        }
        cr.rw.body[call].results[0]
    }

    fn dim_call(cr: &mut Cr<'_, '_, '_>, op: OpId, o: GpuRocdlOptions, kind: IndexKind, dimension: &Attribute<'_>, upper_bound: Option<&Attribute<'_>>) -> bool {
        let Ok(d) = Dimension::try_from(dimension) else { return false };
        let bound = match upper_bound {
            Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
            _ => None,
        };
        cr.rw.set_before(op);
        let v = Self::known_or_ockl(cr, op, kind, d, bound);
        let r = match o.llvm.index_bitwidth {
            64 => v,
            w => cr.emit(llvm::TruncOp { arg: v, arg_ty: cr.ty(v), res: Type::int(w), ..Default::default() }),
        };
        cr.replace(op, vec![vec![r]]);
        true
    }
}
