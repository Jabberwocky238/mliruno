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
    rw.put(arith::Constant::new(Attribute::i32(v), Type::int(32)))
}

fn cmp<'a>(rw: &mut Rw<'_, 'a>, pred: i64, a: ValueId, b: ValueId) -> ValueId {
    rw.put(arith::CmpI::new(arith::CmpIPredicate::try_from((pred) as i64).expect("case"), a, b, rw.body[a].ty.clone(), Type::int(1)))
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
    rw.emit(cf::Br::new(dest, args.to_vec(), t));
}

impl<'k> AllReduce<'k> {
    /// The `d` component of the thread id (`thread`) or block size, as an i32
    fn dim<'a>(rw: &mut Rw<'_, 'a>, thread: bool, d: &str) -> ValueId {
        let dimension = Attribute::dialect_with("gpu", format_args!("dim {d}"));
        let v = if thread { rw.put(gpu::ThreadIdOp::new(dimension, None, Type::Index)) } else { rw.put(gpu::BlockDimOp::new(dimension, None, Type::Index)) };
        rw.put(arith::IndexCast::new(v, rw.body[v].ty.clone(), Type::int(32)))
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
        rw.emit(cf::CondBr::new(cond, None, then_b, Vec::new(), else_b, Vec::new(), ct, Vec::new(), Vec::new()));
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
        rw.emit(gpu::BarrierOp::new(Vec::new(), spaces, Some(Attribute::dialect("gpu.barrier_scope", "<workgroup>")), Vec::new()));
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
                    rw.replace_by(term, cf::Br::new(split, alloc::vec![v], alloc::vec![vt]));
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
            ("add", false) => alloc::boxed::Box::new(arith::AddI::new(a, b, None, ty)),
            ("add", true) => alloc::boxed::Box::new(arith::AddF::new(a, b, None, None, ty)),
            ("mul", false) => alloc::boxed::Box::new(arith::MulI::new(a, b, None, ty)),
            ("mul", true) => alloc::boxed::Box::new(arith::MulF::new(a, b, None, None, ty)),
            ("and", _) => alloc::boxed::Box::new(arith::AndI::new(a, b, ty)),
            ("or", _) => alloc::boxed::Box::new(arith::OrI::new(a, b, ty)),
            ("xor", _) => alloc::boxed::Box::new(arith::XOrI::new(a, b, ty)),
            ("maxnumf", _) => alloc::boxed::Box::new(arith::MaxNumF::new(a, b, None, ty)),
            ("maximumf", _) => alloc::boxed::Box::new(arith::MaximumF::new(a, b, None, ty)),
            ("minnumf", _) => alloc::boxed::Box::new(arith::MinNumF::new(a, b, None, ty)),
            ("minimumf", _) => alloc::boxed::Box::new(arith::MinimumF::new(a, b, None, ty)),
            ("maxsi", _) => alloc::boxed::Box::new(arith::MaxSI::new(a, b, ty)),
            ("minsi", _) => alloc::boxed::Box::new(arith::MinSI::new(a, b, ty)),
            ("maxui", _) => alloc::boxed::Box::new(arith::MaxUI::new(a, b, ty)),
            _ => alloc::boxed::Box::new(arith::MinUI::new(a, b, ty)),
        };
        rw.emit_boxed_or_fold(op)[0]
    }

    fn shuffle<'a>(&self, rw: &mut Rw<'_, 'a>, value: ValueId, offset: ValueId, width: ValueId) -> (ValueId, ValueId) {
        let o = rw.emit(gpu::ShuffleOp::new(value, offset, width, Attribute::dialect("gpu", "<shuffle_mode xor>"), Type::int(32), Type::int(32), self.value_ty.clone(), Type::int(1)));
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
        rw.put(arith::DivSI::new(v, s, false, rw.body[v].ty.clone()))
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
        let t1 = rw.put(arith::MulI::new(tid_z, dim_y, None, rw.body[tid_z].ty.clone()));
        let t2 = rw.put(arith::AddI::new(t1, tid_y, None, rw.body[t1].ty.clone()));
        let t3 = rw.put(arith::MulI::new(t2, dim_x, None, rw.body[t2].ty.clone()));
        let t4 = rw.put(arith::MulI::new(dim_x, dim_y, None, rw.body[dim_x].ty.clone()));
        let invocation = rw.put(arith::AddI::new(t3, tid_x, None, rw.body[t3].ty.clone()));
        let wg_size = rw.put(arith::MulI::new(t4, dim_z, None, rw.body[t4].ty.clone()));
        let mask = int(rw, SUBGROUP - 1);
        let lane = rw.put(arith::AndI::new(invocation, mask, rw.body[invocation].ty.clone()));
        let zero32 = int(rw, 0);
        let first = cmp(rw, 0, lane, zero32);
        let smaller = rw.put(arith::SubI::new(invocation, lane, None, rw.body[invocation].ty.clone()));
        let active = rw.put(arith::SubI::new(wg_size, smaller, None, rw.body[wg_size].ty.clone()));
        let reduced = self.subgroup_reduce(rw, active, value);
        let buffer = self.workgroup_buffer(rw);
        let vt = self.value_ty.clone();
        Self::predicated(rw, first, &mut |rw| {
            let sid = Self::div_subgroup(rw, invocation);
            let idx = rw.put(arith::IndexCast::new(sid, rw.body[sid].ty.clone(), Type::Index));
            rw.emit(memref::StoreOp::new(reduced, buffer, alloc::vec![idx], None, None, rw.body[reduced].ty.clone(), rw.body[buffer].ty.clone(), Type::Index));
        });
        Self::barrier(rw, buffer);
        let biased = rw.put(arith::AddI::new(wg_size, mask, None, rw.body[wg_size].ty.clone()));
        let n_sub = Self::div_subgroup(rw, biased);
        let valid = cmp(rw, 2, invocation, n_sub);
        let zero = rw.put(arith::Constant::new(Attribute::index(0), Type::Index));
        Self::predicated(rw, valid, &mut |rw| {
            let idx = rw.put(arith::IndexCast::new(invocation, rw.body[invocation].ty.clone(), Type::Index));
            let v = rw.put(memref::LoadOp::new(buffer, alloc::vec![idx], None, None, None, rw.body[buffer].ty.clone(), Type::Index, vt.clone()));
            let r = self.subgroup_reduce(rw, n_sub, v);
            rw.emit(memref::StoreOp::new(r, buffer, alloc::vec![zero], None, None, rw.body[r].ty.clone(), rw.body[buffer].ty.clone(), Type::Index));
        });
        Self::barrier(rw, buffer);
        let r = rw.put(memref::LoadOp::new(buffer, alloc::vec![zero], None, None, None, rw.body[buffer].ty.clone(), Type::Index, self.value_ty.clone()));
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
        let id = rw.put(gpu::BlockIdOp::new(d.clone(), None, Type::Index));
        let dim = rw.put(gpu::BlockDimOp::new(d.clone(), None, Type::Index));
        let tmp = rw.put(arith::MulI::new(id, dim, None, rw.body[id].ty.clone()));
        let tid = rw.put(gpu::ThreadIdOp::new(d, None, Type::Index));
        rw.replace_by(op, arith::AddI::new(tid, tmp, None, Type::Index));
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
            value = rw.put(arith::Bitcast::new(value, rw.body[value].ty.clone(), i64t.clone()));
        }
        let lo = rw.put(arith::TruncI::new(value, None, rw.body[value].ty.clone(), i32t.clone()));
        let c32 = rw.put(arith::Constant::new(Attribute::of_int(32, i64t.clone()), i64t.clone()));
        let hi = rw.put(arith::ShRUI::new(value, c32, false, rw.body[value].ty.clone()));
        let hi = rw.put(arith::TruncI::new(hi, None, rw.body[hi].ty.clone(), i32t.clone()));
        let shuffle = |rw: &mut Rw<'_, 'a>, v: ValueId| {
            let (ot, wt) = (rw.body[ops[1]].ty.clone(), rw.body[ops[2]].ty.clone());
            let o = rw.emit(gpu::ShuffleOp::new(v, ops[1], ops[2], mode.clone().unwrap_or(Attribute::Unit), ot, wt, Type::int(32), Type::int(1)));
            (rw.body[o].results[0], rw.body[o].results[1])
        };
        let (lo_v, lo_ok) = shuffle(rw, lo);
        let (hi_v, hi_ok) = shuffle(rw, hi);
        let lo = rw.put(arith::ExtUI::new(lo_v, false, rw.body[lo_v].ty.clone(), i64t.clone()));
        let hi = rw.put(arith::ExtUI::new(hi_v, false, rw.body[hi_v].ty.clone(), i64t.clone()));
        let hi = rw.put(arith::ShLI::new(hi, c32, None, rw.body[hi].ty.clone()));
        let mut v = rw.put(arith::OrI::new(hi, lo, rw.body[hi].ty.clone()));
        if float {
            v = rw.put(arith::Bitcast::new(v, rw.body[v].ty.clone(), vt));
        }
        let ok = rw.put(arith::AndI::new(lo_ok, hi_ok, rw.body[lo_ok].ty.clone()));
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
    let valid = rw.put(arith::Constant::new(Attribute::Bool(true), Type::int(1)));
    rw.replace_op(op, &[r, valid]);
}

#[crate::patterns]
impl GpuPromoteShuffleToSwizzle {
    #[rewrite(gpu::ShuffleOp)]
    fn promote_shuffle_to_swizzle_pattern<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: gpu::ShuffleOp<'a>) -> bool {
        let Some(offset) = xor64_offset(rw, op).filter(|o| (0..32).contains(o)) else { return false };
        promoted(rw, op, |v, ty| alloc::boxed::Box::new(amdgpu::SwizzleBitModeOp::new(v, Attribute::i32(31), Attribute::i32(0), Attribute::i32(offset), ty)));
        true
    }
}

#[crate::patterns]
impl GpuPromoteShuffleToPermlane {
    #[rewrite(gpu::ShuffleOp, benefit = 2)]
    fn promote_shuffle_to_permlane_pattern<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: gpu::ShuffleOp<'a>) -> bool {
        let Some(offset) = xor64_offset(rw, op).filter(|o| matches!(o, 16 | 32)) else { return false };
        promoted(rw, op, |v, ty| alloc::boxed::Box::new(amdgpu::PermlaneSwapOp::new(v, Attribute::i32(offset), None, None, ty)));
        true
    }
}
