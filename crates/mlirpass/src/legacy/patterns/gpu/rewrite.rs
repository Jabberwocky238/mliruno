use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{gpu, gpu_hand};
use mlirformat::{amdgpu, cf};

use mlirformat::{Attribute, Dim, Shaped, ShapedKind, Type};

use super::attrs::{AllReduceOp, Dimension};
use crate::{BlockId, Mapping, OpId, RegionId, Rewriter, ValueId};
use mlirformat::{arith, memref};

type Rw<'r, 'a> = Rewriter<'r, 'a>;

const SUBGROUP: i64 = 32;

#[derive(Clone, Copy)]
enum Accum<'k> {
    Kind(&'k str),
    Body(RegionId),
}

struct AllReduce<'k> {
    func: OpId,
    op: OpId,
    value_ty: Type<'static>,
    accum: Accum<'k>,
}

fn int<'a>(rw: &mut Rw<'_, 'a>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::i32(v), result: Type::int(32), ..Default::default() })
}

fn cmp<'a>(rw: &mut Rw<'_, 'a>, pred: i64, a: ValueId, b: ValueId) -> ValueId {
    rw.put(arith::CmpI { predicate: arith::CmpIPredicate::try_from((pred) as i64).expect("case"), lhs: a, rhs: b, ty: rw.body[a].ty.clone(), result: Type::int(1), ..Default::default() })
}

fn split_here(rw: &mut Rw<'_, '_>) -> BlockId {
    let ip = rw.ip.expect("an insertion point");
    match ip.before {
        Some(at) => rw.split_block(ip.block, at),
        None => {
            let region = rw.body[ip.block].parent.expect("in a region");
            let new = rw.body.add_block(region, &[]);
            let blocks = &mut rw.body[region].blocks;
            blocks.pop();
            let pos = blocks.iter().position(|b| *b == ip.block).expect("in region");
            blocks.insert(pos + 1, new);
            new
        }
    }
}

fn br<'a>(rw: &mut Rw<'_, 'a>, dest: BlockId, args: &[ValueId]) {
    let t = rw.body.types(args);
    rw.emit(cf::Br { dest, dest_operands: args.to_vec(), dest_types: t, ..Default::default() });
}

impl<'k> AllReduce<'k> {
    /// The `d` component of the thread id (`thread`) or block size, as an i32
    fn dim<'a>(rw: &mut Rw<'_, 'a>, thread: bool, d: &str) -> ValueId {
        let dimension = Attribute::dialect_with("gpu", format_args!("dim {d}"));
        let v = if thread { rw.put(gpu::ThreadIdOp { dimension, result: Type::Index, ..Default::default() }) } else { rw.put(gpu::BlockDimOp { dimension, result: Type::Index, ..Default::default() }) };
        rw.put(arith::IndexCast { input: v, in_ty: rw.body[v].ty.clone(), out: Type::int(32), ..Default::default() })
    }

    fn create_if<'a>(rw: &mut Rw<'_, 'a>, cond: ValueId, then: &mut dyn FnMut(&mut Rw<'_, 'a>) -> Vec<ValueId>, other: &mut dyn FnMut(&mut Rw<'_, 'a>) -> Vec<ValueId>) {
        let current = rw.ip.expect("an insertion point").block;
        let then_b = split_here(rw);
        rw.set_start(then_b);
        let else_b = split_here(rw);
        rw.set_start(else_b);
        let cont = split_here(rw);
        rw.set_end(current);
        let ct = rw.body[cond].ty.clone();
        rw.emit(cf::CondBr { condition: cond, true_dest: then_b, false_dest: else_b, condition_ty: ct, ..Default::default() });
        rw.set_start(then_b);
        let t = then(rw);
        br(rw, cont, &t);
        rw.set_start(else_b);
        let e = other(rw);
        br(rw, cont, &e);
        rw.set_start(cont);
        for v in t {
            let ty = rw.body[v].ty.clone();
            let loc = rw.body[v].loc.clone();
            let a = rw.body.add_arg(cont, ty);
            rw.body[a].loc = loc;
        }
    }

    fn barrier(rw: &mut Rewriter<'_, '_>, buffer: ValueId) {
        let space = match &rw.body[buffer].ty {
            Type::Shaped(s) => s.extras.iter().find(|a| matches!(a, Attribute::Extended { ext, .. } if ext.name == "gpu.address_space")).map(Attribute::owned),
            _ => None,
        };
        let spaces = space.map(|sp| Attribute::Array(alloc::vec![sp]));
        rw.emit(gpu::BarrierOp { address_spaces: spaces, scope: Some(Attribute::dialect("gpu.barrier_scope", "<workgroup>")), ..Default::default() });
    }

    fn predicated<'a>(rw: &mut Rw<'_, 'a>, cond: ValueId, f: &mut dyn FnMut(&mut Rw<'_, 'a>)) {
        Self::create_if(
            rw,
            cond,
            &mut |rw| {
                f(rw);
                Vec::new()
            },
            &mut |_| Vec::new(),
        );
    }

    fn accumulate<'a>(&self, rw: &mut Rw<'_, 'a>, lhs: ValueId, rhs: ValueId) -> ValueId {
        match self.accum {
            Accum::Kind(k) => Self::combine(rw, k, lhs, rhs),
            Accum::Body(body) => {
                let block = rw.ip.expect("an insertion point").block;
                let split = split_here(rw);
                let region = rw.body[block].parent.expect("in a region");
                let entry = rw.body[body].blocks[0];
                let mut map = Mapping::default();
                let args = rw.body[entry].args.clone();
                map.map(args[0], lhs);
                map.map(args[1], rhs);
                rw.clone_region_before(body, region, Some(split), &mut map);
                let blocks = rw.body[region].blocks.clone();
                let at = blocks.iter().position(|b| *b == block).expect("in region");
                rw.set_end(block);
                br(rw, blocks[at + 1], &[]);
                for b in &blocks[at + 1..] {
                    if *b == split {
                        break;
                    }
                    let Some(term) = rw.body.last_op(*b) else { continue };
                    if !rw.body[term].is::<gpu::YieldOp>() {
                        continue;
                    }
                    let v = rw.body[term].operands()[0];
                    rw.set_end(*b);
                    let vt = rw.body[v].ty.clone();
                    rw.replace_by(term, cf::Br { dest: split, dest_operands: alloc::vec![v], dest_types: alloc::vec![vt], ..Default::default() });
                }
                rw.set_start(split);
                let ty = rw.body[lhs].ty.clone();
                let loc = rw.body[lhs].loc.clone();
                let a = rw.body.add_arg(split, ty);
                rw.body[a].loc = loc;
                a
            }
        }
    }

    fn combine<'a>(rw: &mut Rw<'_, 'a>, kind: &str, a: ValueId, b: ValueId) -> ValueId {
        let ty = rw.body[a].ty.clone();
        let float = matches!(ty, Type::Float(_));
        let op: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> = match (kind, float) {
            ("add", false) => alloc::boxed::Box::new(arith::AddI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("add", true) => alloc::boxed::Box::new(arith::AddF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("mul", false) => alloc::boxed::Box::new(arith::MulI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("mul", true) => alloc::boxed::Box::new(arith::MulF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("and", _) => alloc::boxed::Box::new(arith::AndI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("or", _) => alloc::boxed::Box::new(arith::OrI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("xor", _) => alloc::boxed::Box::new(arith::XOrI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("maxnumf", _) => alloc::boxed::Box::new(arith::MaxNumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("maximumf", _) => alloc::boxed::Box::new(arith::MaximumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("minnumf", _) => alloc::boxed::Box::new(arith::MinNumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("minimumf", _) => alloc::boxed::Box::new(arith::MinimumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("maxsi", _) => alloc::boxed::Box::new(arith::MaxSI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("minsi", _) => alloc::boxed::Box::new(arith::MinSI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            ("maxui", _) => alloc::boxed::Box::new(arith::MaxUI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            _ => alloc::boxed::Box::new(arith::MinUI { lhs: a, rhs: b, result: ty, ..Default::default() }),
        };
        rw.emit_boxed_or_fold(op)[0]
    }

    fn shuffle<'a>(&self, rw: &mut Rw<'_, 'a>, value: ValueId, offset: ValueId, width: ValueId) -> (ValueId, ValueId) {
        let o = rw.emit(gpu::ShuffleOp { value, offset, width, mode: Attribute::dialect("gpu", "<shuffle_mode xor>"), offset_ty: Type::int(32), width_ty: Type::int(32), shuffle_result: self.value_ty.clone(), valid: Type::int(1), ..Default::default() });
        (rw.body[o].results[0], rw.body[o].results[1])
    }

    fn subgroup_reduce<'a>(&self, rw: &mut Rw<'_, 'a>, active: ValueId, operand: ValueId) -> ValueId {
        let size = int(rw, SUBGROUP);
        let partial = cmp(rw, 2, active, size);
        Self::create_if(
            rw,
            partial,
            &mut |rw| {
                let mut value = operand;
                let mut i = 1;
                while i < SUBGROUP {
                    let offset = int(rw, i);
                    let (v, valid) = self.shuffle(rw, value, offset, active);
                    let cur = value;
                    Self::create_if(rw, valid, &mut |rw| vec![self.accumulate(rw, cur, v)], &mut |_| vec![cur]);
                    let blk = rw.ip.expect("an insertion point").block;
                    value = rw.body[blk].args[0];
                    i <<= 1;
                }
                vec![value]
            },
            &mut |rw| {
                let mut value = operand;
                let mut i = 1;
                while i < SUBGROUP {
                    let offset = int(rw, i);
                    let (v, _) = self.shuffle(rw, value, offset, size);
                    value = self.accumulate(rw, value, v);
                    i <<= 1;
                }
                vec![value]
            },
        );
        let blk = rw.ip.expect("an insertion point").block;
        rw.body[blk].args[0]
    }

    fn div_subgroup<'a>(rw: &mut Rw<'_, 'a>, v: ValueId) -> ValueId {
        let s = int(rw, SUBGROUP);
        rw.put(arith::DivSI { lhs: v, rhs: s, result: rw.body[v].ty.clone(), ..Default::default() })
    }

    fn workgroup_buffer<'a>(&self, rw: &mut Rw<'_, 'a>) -> ValueId {
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Dim::Static(SUBGROUP)]), elem: self.value_ty.clone().into(), extras: vec![Attribute::dialect("gpu.address_space", "<workgroup>")] }));
        let b = &*rw.body;
        let Some(Attribute::Type(Type::Function(fty))) = b[self.func].get("function_type") else { unreachable!("gpu.func") };
        let n_in = fty.inputs.len();
        let n_wg: usize = match b[self.func].get("workgroup_attributions") {
            Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(0),
            _ => 0,
        };
        let entry = b[b[self.func].regions()[0]].blocks[0];
        let v = rw.body.insert_arg(entry, n_in + n_wg, ty, Some("unknown".into()));
        let f = self.func;
        rw.modify(f, |b| b[f].set("workgroup_attributions", Attribute::i64((n_wg + 1) as i64)));
        v
    }

    fn rewrite(&self, rw: &mut Rw<'_, '_>) {
        rw.set_before(self.op);
        let value = rw.body[self.op].operands()[0];
        let [dim_x, dim_y, dim_z] = ["x", "y", "z"].map(|d| Self::dim(rw, false, d));
        let [tid_x, tid_y, tid_z] = ["x", "y", "z"].map(|d| Self::dim(rw, true, d));
        let t1 = rw.put(arith::MulI { lhs: tid_z, rhs: dim_y, result: rw.body[tid_z].ty.clone(), ..Default::default() });
        let t2 = rw.put(arith::AddI { lhs: t1, rhs: tid_y, result: rw.body[t1].ty.clone(), ..Default::default() });
        let t3 = rw.put(arith::MulI { lhs: t2, rhs: dim_x, result: rw.body[t2].ty.clone(), ..Default::default() });
        let t4 = rw.put(arith::MulI { lhs: dim_x, rhs: dim_y, result: rw.body[dim_x].ty.clone(), ..Default::default() });
        let invocation = rw.put(arith::AddI { lhs: t3, rhs: tid_x, result: rw.body[t3].ty.clone(), ..Default::default() });
        let wg_size = rw.put(arith::MulI { lhs: t4, rhs: dim_z, result: rw.body[t4].ty.clone(), ..Default::default() });
        let mask = int(rw, SUBGROUP - 1);
        let lane = rw.put(arith::AndI { lhs: invocation, rhs: mask, result: rw.body[invocation].ty.clone(), ..Default::default() });
        let zero32 = int(rw, 0);
        let first = cmp(rw, 0, lane, zero32);
        let smaller = rw.put(arith::SubI { lhs: invocation, rhs: lane, result: rw.body[invocation].ty.clone(), ..Default::default() });
        let active = rw.put(arith::SubI { lhs: wg_size, rhs: smaller, result: rw.body[wg_size].ty.clone(), ..Default::default() });
        let reduced = self.subgroup_reduce(rw, active, value);
        let buffer = self.workgroup_buffer(rw);
        let vt = self.value_ty.clone();
        Self::predicated(rw, first, &mut |rw| {
            let sid = Self::div_subgroup(rw, invocation);
            let idx = rw.put(arith::IndexCast { input: sid, in_ty: rw.body[sid].ty.clone(), out: Type::Index, ..Default::default() });
            rw.emit(memref::StoreOp { value: reduced, memref: buffer, indices: alloc::vec![idx], value_ty: rw.body[reduced].ty.clone(), memref_ty: rw.body[buffer].ty.clone(), indices_ty: Type::Index, ..Default::default() });
        });
        Self::barrier(rw, buffer);
        let biased = rw.put(arith::AddI { lhs: wg_size, rhs: mask, result: rw.body[wg_size].ty.clone(), ..Default::default() });
        let n_sub = Self::div_subgroup(rw, biased);
        let valid = cmp(rw, 2, invocation, n_sub);
        let zero = rw.put(arith::Constant { value: Attribute::index(0), result: Type::Index, ..Default::default() });
        Self::predicated(rw, valid, &mut |rw| {
            let idx = rw.put(arith::IndexCast { input: invocation, in_ty: rw.body[invocation].ty.clone(), out: Type::Index, ..Default::default() });
            let v = rw.put(memref::LoadOp { memref: buffer, indices: alloc::vec![idx], memref_ty: rw.body[buffer].ty.clone(), indices_ty: Type::Index, result: vt.clone(), ..Default::default() });
            let r = self.subgroup_reduce(rw, n_sub, v);
            rw.emit(memref::StoreOp { value: r, memref: buffer, indices: alloc::vec![zero], value_ty: rw.body[r].ty.clone(), memref_ty: rw.body[buffer].ty.clone(), indices_ty: Type::Index, ..Default::default() });
        });
        Self::barrier(rw, buffer);
        let r = rw.put(memref::LoadOp { memref: buffer, indices: alloc::vec![zero], memref_ty: rw.body[buffer].ty.clone(), indices_ty: Type::Index, result: self.value_ty.clone(), ..Default::default() });
        rw.replace_op(self.op, &[r]);
    }
}

pub struct GpuRewrite;

#[crate::patterns]
impl GpuRewrite {
    #[rewrite(gpu_hand::Func)]
    fn gpu_all_reduce_rewrite<'a>(rw: &mut Rw<'_, 'a>, func: OpId, _: gpu_hand::Func<'a>) -> bool {
        let mut reduces = Vec::new();
        for o in rw.body.ops_in(func) {
            if !rw.body[o].is::<gpu::AllReduceOp>() {
                continue;
            }
            if rw.body[o].get("uniform").is_none() {
                return false;
            }
            reduces.push(o);
        }
        if reduces.is_empty() {
            return false;
        }
        for op in reduces {
            let value_ty = rw.body[rw.body[op].operands()[0]].ty.clone().owned();
            let body = rw.body[op].regions()[0];
            let kind = rw.body[op].get("op").and_then(|a| AllReduceOp::try_from(&a).ok());
            let accum = if !rw.body[body].blocks.is_empty() {
                Accum::Body(body)
            } else if let Some(k) = kind {
                Accum::Kind(k.name())
            } else {
                return false;
            };
            let r = AllReduce { func, op, value_ty, accum };
            r.rewrite(rw);
        }
        true
    }

    #[rewrite(gpu::GlobalIdOp)]
    fn gpu_global_id_rewriter<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: gpu::GlobalIdOp<'a>) -> bool {
        let Some(d) = rw.body[op].get("dimension") else { return false };
        if Dimension::try_from(&d).is_err() {
            return false;
        }
        rw.set_before(op);
        let id = rw.put(gpu::BlockIdOp { dimension: d.clone(), result: Type::Index, ..Default::default() });
        let dim = rw.put(gpu::BlockDimOp { dimension: d.clone(), result: Type::Index, ..Default::default() });
        let tmp = rw.put(arith::MulI { lhs: id, rhs: dim, result: rw.body[id].ty.clone(), ..Default::default() });
        let tid = rw.put(gpu::ThreadIdOp { dimension: d, result: Type::Index, ..Default::default() });
        rw.replace_by(op, arith::AddI { lhs: tid, rhs: tmp, result: Type::Index, ..Default::default() });
        true
    }

    #[rewrite(gpu::ShuffleOp)]
    fn gpu_shuffle_rewriter<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: gpu::ShuffleOp<'a>) -> bool {
        let ops = rw.body[op].operands();
        let vt = rw.body[ops[0]].ty.clone();
        if !matches!(vt, Type::Integer { .. } | Type::Float(_)) || vt.bit_width() != Some(64) {
            return false;
        }
        let mode = rw.body[op].get("mode");
        let (i32t, i64t) = (Type::int(32), Type::int(64));
        rw.set_before(op);
        let float = matches!(vt, Type::Float(_));
        let mut value = ops[0];
        if float {
            value = rw.put(arith::Bitcast { input: value, in_ty: rw.body[value].ty.clone(), out: i64t.clone(), ..Default::default() });
        }
        let lo = rw.put(arith::TruncI { input: value, in_ty: rw.body[value].ty.clone(), out: i32t.clone(), ..Default::default() });
        let c32 = rw.put(arith::Constant { value: Attribute::of_int(32, i64t.clone()), result: i64t.clone(), ..Default::default() });
        let hi = rw.put(arith::ShRUI { lhs: value, rhs: c32, result: rw.body[value].ty.clone(), ..Default::default() });
        let hi = rw.put(arith::TruncI { input: hi, in_ty: rw.body[hi].ty.clone(), out: i32t.clone(), ..Default::default() });
        let shuffle = |rw: &mut Rw<'_, 'a>, v: ValueId| {
            let (ot, wt) = (rw.body[ops[1]].ty.clone(), rw.body[ops[2]].ty.clone());
            let o = rw.emit(gpu::ShuffleOp { value: v, offset: ops[1], width: ops[2], mode: mode.clone().unwrap_or(Attribute::Unit), offset_ty: ot, width_ty: wt, shuffle_result: Type::int(32), valid: Type::int(1), ..Default::default() });
            (rw.body[o].results[0], rw.body[o].results[1])
        };
        let (lo_v, lo_ok) = shuffle(rw, lo);
        let (hi_v, hi_ok) = shuffle(rw, hi);
        let lo = rw.put(arith::ExtUI { input: lo_v, in_ty: rw.body[lo_v].ty.clone(), out: i64t.clone(), ..Default::default() });
        let hi = rw.put(arith::ExtUI { input: hi_v, in_ty: rw.body[hi_v].ty.clone(), out: i64t.clone(), ..Default::default() });
        let hi = rw.put(arith::ShLI { lhs: hi, rhs: c32, result: rw.body[hi].ty.clone(), ..Default::default() });
        let mut v = rw.put(arith::OrI { lhs: hi, rhs: lo, result: rw.body[hi].ty.clone(), ..Default::default() });
        if float {
            v = rw.put(arith::Bitcast { input: v, in_ty: rw.body[v].ty.clone(), out: vt, ..Default::default() });
        }
        let ok = rw.put(arith::AndI { lhs: lo_ok, rhs: hi_ok, result: rw.body[lo_ok].ty.clone(), ..Default::default() });
        rw.replace_op(op, &[v, ok]);
        true
    }
}

pub struct GpuPromoteShuffleToSwizzle;

pub struct GpuPromoteShuffleToPermlane;

fn xor64_offset(rw: &Rw<'_, '_>, op: OpId) -> Option<i64> {
    let b = &*rw.body;
    let mode = b[op].get("mode").and_then(|a| super::attrs::ShuffleMode::try_from(&a).ok())?;
    if mode != super::attrs::ShuffleMode::Xor || b.int_constant(b[op].operands()[2]) != Some(64) {
        return None;
    }
    b.int_constant(b[op].operands()[1]).map(|o| o as i64)
}

/// The shuffle `op` replaced by the op `make` gives of the value it shuffles and its type
fn promoted<'a>(rw: &mut Rw<'_, 'a>, op: OpId, make: impl FnOnce(ValueId, Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) {
    let ty = rw.body[rw.body[op].results[0]].ty.clone();
    let v = rw.body[op].operands()[0];
    rw.set_before(op);
    let r = rw.emit_box(make(v, ty));
    let r = rw.body[r].results[0];
    let valid = rw.put(arith::Constant { value: Attribute::Bool(true), result: Type::int(1), ..Default::default() });
    rw.replace_op(op, &[r, valid]);
}

#[crate::patterns]
impl GpuPromoteShuffleToSwizzle {
    #[rewrite(gpu::ShuffleOp)]
    fn promote_shuffle_to_swizzle_pattern<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: gpu::ShuffleOp<'a>) -> bool {
        let Some(offset) = xor64_offset(rw, op).filter(|o| (0..32).contains(o)) else { return false };
        promoted(rw, op, |v, ty| alloc::boxed::Box::new(amdgpu::SwizzleBitModeOp { src: v, and_mask: Attribute::i32(31), or_mask: Attribute::i32(0), xor_mask: Attribute::i32(offset), result: ty, ..Default::default() }));
        true
    }
}

#[crate::patterns]
impl GpuPromoteShuffleToPermlane {
    #[rewrite(gpu::ShuffleOp, benefit = 2)]
    fn promote_shuffle_to_permlane_pattern<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: gpu::ShuffleOp<'a>) -> bool {
        let Some(offset) = xor64_offset(rw, op).filter(|o| matches!(o, 16 | 32)) else { return false };
        promoted(rw, op, |v, ty| alloc::boxed::Box::new(amdgpu::PermlaneSwapOp { src: v, row_length: Attribute::i32(offset), result: ty, ..Default::default() }));
        true
    }
}
