use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::gpu;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, Type};

use crate::{AddressSpace, Dimension, ShuffleMode};
use crate::patterns;
use crate::{CConv, ConversionRewriter, LlvmOptions, OpId, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

struct SpirvFn<'s, 'a> {
    name: &'s str,
    params: Vec<Type<'a>>,
    ret: Type<'a>,
    mem_none: bool,
    convergent: bool,
}

impl<'a> SpirvFn<'_, 'a> {
    fn call(&self, cr: &mut Cr<'_, 'a, '_>, op: OpId, args: &[ValueId]) -> Option<OpId> {
        let module = cr.module_of(op)?;
        let found = cr.rw.body.lookup(module, self.name).and_then(|f| cr.rw.body[f].typed::<llvm::LLVMFuncOp>().cloned());
        let func = match found {
            Some(f) => f,
            None => {
                let fty: Type<'a> = LlvmType::Func { ret: self.ret.clone().into(), params: self.params.clone(), vararg: false }.into();
                let saved = cr.rw.ip;
                let block = cr.rw.body.top_block(module);
                cr.rw.set_start(block);
                let body = cr.rw.new_region();
                let mem_none = Attribute::dialect("llvm.memory_effects", "<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>");
                let func = llvm::LLVMFuncOp {
                    linkage: Some(Attribute::dialect("llvm.linkage", "<external>")),
                    c_conv: Some(CConv::SpirFunc.into()),
                    no_unwind: true,
                    will_return: true,
                    memory_effects: self.mem_none.then_some(mem_none),
                    convergent: self.convergent,
                    loc: cr.rw.body[module].loc().clone(),
                    ..crate::func_op(self.name, fty, body)
                };
                cr.rw.emit(func.clone());
                cr.rw.ip = saved;
                func
            }
        };
        let Attribute::Type(fty) = &func.function_type else { return None };
        let ret = match LlvmType::try_from(fty) {
            Ok(LlvmType::Func { ret, .. }) if !matches!(LlvmType::try_from(&*ret), Ok(LlvmType::Void)) => vec![*ret],
            _ => Vec::new(),
        };
        // the call carries the function's calling convention and attributes
        let call = llvm::CallOp {
            c_conv: func.c_conv,
            convergent: func.convergent,
            no_unwind: func.no_unwind,
            will_return: func.will_return,
            memory_effects: func.memory_effects,
            ..crate::call_op(self.name, args.to_vec(), cr.rw.body.types(args), ret)
        };
        Some(cr.rw.emit(call))
    }
}

/// The OpenCL built-in a shuffle of this mode calls.
const fn spirv_builtin(mode: ShuffleMode) -> &'static str {
    match mode {
        ShuffleMode::Idx => "sub_group_shuffle",
        ShuffleMode::Xor => "sub_group_shuffle_xor",
        ShuffleMode::Up => "sub_group_shuffle_up",
        ShuffleMode::Down => "sub_group_shuffle_down",
    }
}

pub struct GpuToLlvmSpv;

const LOCAL_MEM_FENCE: i64 = 1;
const GLOBAL_MEM_FENCE: i64 = 2;

#[patterns(converter, options = LlvmOptions)]
impl GpuToLlvmSpv {
    #[convert(gpu::BarrierOp)]
    fn barrier<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, barrier: gpu::BarrierOp<'a>) -> bool {
        let i32t = Type::int(32);
        let flags = match &barrier.address_spaces {
            Some(Attribute::Array(xs)) => xs.iter().filter_map(|x| AddressSpace::try_from(x).ok()).fold(0, |f, s| match s {
                AddressSpace::Global => f | GLOBAL_MEM_FENCE,
                AddressSpace::Workgroup => f | LOCAL_MEM_FENCE,
                AddressSpace::Private | AddressSpace::Constant => f,
            }),
            _ => LOCAL_MEM_FENCE | GLOBAL_MEM_FENCE,
        };
        let f = SpirvFn { name: "_Z7barrierj", params: vec![i32t.clone()], ret: LlvmType::void(), mem_none: false, convergent: true };
        cr.rw.set_before(op);
        let flag = cr.llvm_constant(Attribute::of_int(flags.into(), i32t.clone()), i32t);
        if f.call(cr, op, &[flag]).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }

    fn launch(cr: &mut Cr<'_, '_, '_>, op: OpId, o: LlvmOptions, name: &str, dimension: &Attribute<'_>) -> bool {
        let Ok(dim) = Dimension::try_from(dimension) else { return false };
        let i32t = Type::int(32);
        let f = SpirvFn { name, params: vec![i32t.clone()], ret: o.index(), mem_none: true, convergent: false };
        cr.rw.set_before(op);
        let d = cr.llvm_constant(Attribute::of_int(dim as i128, i32t.clone()), i32t);
        let Some(call) = f.call(cr, op, &[d]) else { return false };
        let r = cr.rw.body[call].results[0];
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(gpu::BlockIdOp)]
    fn block_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::BlockIdOp<'a>) -> bool {
        Self::launch(cr, op, o, "_Z12get_group_idj", &index.dimension)
    }

    #[convert(gpu::GridDimOp)]
    fn grid_dim<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::GridDimOp<'a>) -> bool {
        Self::launch(cr, op, o, "_Z14get_num_groupsj", &index.dimension)
    }

    #[convert(gpu::BlockDimOp)]
    fn block_dim<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::BlockDimOp<'a>) -> bool {
        Self::launch(cr, op, o, "_Z14get_local_sizej", &index.dimension)
    }

    #[convert(gpu::ThreadIdOp)]
    fn thread_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::ThreadIdOp<'a>) -> bool {
        Self::launch(cr, op, o, "_Z12get_local_idj", &index.dimension)
    }

    #[convert(gpu::GlobalIdOp)]
    fn global_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::GlobalIdOp<'a>) -> bool {
        Self::launch(cr, op, o, "_Z13get_global_idj", &index.dimension)
    }

    fn mangling(t: &Type<'_>) -> Option<&'static str> {
        Some(match t {
            Type::Float(FloatKind::F16) => "Dhj",
            Type::Float(FloatKind::F32) => "fj",
            Type::Float(FloatKind::F64) => "dj",
            Type::Integer { width: 8, .. } => "cj",
            Type::Integer { width: 16, .. } => "sj",
            Type::Integer { width: 32, .. } => "ij",
            Type::Integer { width: 64, .. } => "lj",
            _ => return None,
        })
    }

    fn subgroup_size(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<i128> {
        let b = &*cr.rw.body;
        let mut at = b.parent_op(op);
        while let Some(o) = at.filter(|o| b[*o].typed::<llvm::LLVMFuncOp>().is_none()) {
            at = b.parent_op(o);
        }
        match b[at?].typed::<llvm::LLVMFuncOp>()?.intel_reqd_sub_group_size.as_ref()? {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }

    #[convert(gpu::ShuffleOp)]
    fn shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, shuffle: gpu::ShuffleOp<'a>) -> bool {
        let width = cr.rw.body[op].operands()[2];
        if Self::subgroup_size(cr, op).is_some_and(|n| cr.rw.body.int_constant(width) != Some(n)) {
            return false;
        }
        let Ok(mode) = ShuffleMode::try_from(&shuffle.mode) else { return false };
        let (value, offset) = (operands[0][0], operands[1][0]);
        let result_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let bitcast = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, to: Type<'a>| cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: to, ..Default::default() });
        let zext = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, to: Type<'a>| cr.emit(llvm::ZExtOp { arg: v, arg_ty: cr.ty(v), res: to, ..Default::default() });
        let trunc = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, to: Type<'a>| cr.emit(llvm::TruncOp { arg: v, arg_ty: cr.ty(v), res: to, ..Default::default() });
        cr.rw.set_before(op);
        let v_ty = cr.rw.body[value].ty.clone();
        let input = match &v_ty {
            Type::Float(FloatKind::BF16) => bitcast(cr, value, Type::int(16)),
            Type::Integer { width: 1, .. } => zext(cr, value, Type::int(8)),
            _ => value,
        };
        let in_ty = cr.rw.body[input].ty.clone();
        let Some(mangle) = Self::mangling(&in_ty) else { return false };
        let base = spirv_builtin(mode);
        let name = format!("_Z{}{base}{mangle}", base.len());
        let offset_ty = cr.rw.body[offset].ty.clone();
        let f = SpirvFn { name: &name, params: vec![in_ty.clone(), offset_ty], ret: in_ty, mem_none: false, convergent: true };
        let Some(call) = f.call(cr, op, &[input, offset]) else { return false };
        let r = cr.rw.body[call].results[0];
        let r = match &result_ty {
            Type::Float(FloatKind::BF16) => bitcast(cr, r, result_ty.clone()),
            Type::Integer { width: 1, .. } => trunc(cr, r, result_ty.clone()),
            _ => r,
        };
        let valid = cr.llvm_constant(Attribute::Bool(true), Type::int(1));
        cr.replace(op, vec![vec![r], vec![valid]]);
        true
    }

    fn subgroup(cr: &mut Cr<'_, '_, '_>, op: OpId, o: LlvmOptions, name: &str) -> bool {
        if o.index_bitwidth < 32 {
            return false;
        }
        let f = SpirvFn { name, params: Vec::new(), ret: Type::int(32), mem_none: false, convergent: false };
        cr.rw.set_before(op);
        let Some(call) = f.call(cr, op, &[]) else { return false };
        let mut r = cr.rw.body[call].results[0];
        if o.index_bitwidth > 32 {
            r = cr.emit(llvm::ZExtOp { arg: r, arg_ty: cr.ty(r), res: o.index(), ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(gpu::SubgroupIdOp)]
    fn subgroup_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, _: gpu::SubgroupIdOp<'a>) -> bool {
        Self::subgroup(cr, op, o, "_Z16get_sub_group_id")
    }

    #[convert(gpu::LaneIdOp)]
    fn lane_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, _: gpu::LaneIdOp<'a>) -> bool {
        Self::subgroup(cr, op, o, "_Z22get_sub_group_local_id")
    }

    #[convert(gpu::NumSubgroupsOp)]
    fn num_subgroups<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, _: gpu::NumSubgroupsOp<'a>) -> bool {
        Self::subgroup(cr, op, o, "_Z18get_num_sub_groups")
    }

    #[convert(gpu::SubgroupSizeOp)]
    fn subgroup_size_op<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, _: gpu::SubgroupSizeOp<'a>) -> bool {
        Self::subgroup(cr, op, o, "_Z18get_sub_group_size")
    }
}
