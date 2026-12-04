//! VectorContractToAMXDotProduct.cpp: contractions of 16x16 tiles as AMX tile loads, dot products
//! and stores, packing a flat B to VNNI through a buffer

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::types::Ofr;
use mlirformat::{arith, memref, scf, vector, x86};
use mlirformat::{AffineExpr, AffineMap, Attribute, FloatKind, Type};

use super::{in_vnni_layout, indexing_maps, is_bf16, is_f32, is_signless, kind_is_add, vdims, vty, Rw};
use crate::patterns::slice::{ofr_subview_type, subview};
use crate::{Body, Mapping, MemrefReshape, OpId, ValueId};

/// populateVectorContractToAMXDotProductPatterns
pub struct VectorContractToAmxDotProduct;

/// What the rewrite of one contraction works with
struct Amx<'a> {
    ip: Type<'a>,
    op_ty: Type<'a>,
    blocking: i64,
    vnni: bool,
    /// the subviews the contraction's A and B reads read
    lhs_view: OpId,
    rhs_view: OpId,
    contract: vector::ContractionOp<'a>,
    ops: Vec<OpId>,
}

/// Where the loops a rewrite builds take their indices into the packed buffer from
#[derive(Clone, Copy)]
struct Packing {
    buffer: Option<ValueId>,
    pack: bool,
    inner_index: Option<i64>,
    ub_larger: bool,
    odd_quot: bool,
}

fn tile_ty<'a>(rows: i64, cols: i64, elem: &Type<'a>) -> Type<'a> {
    Type::Extended(alloc::boxed::Box::new(mlirformat::Extended { name: "x86.amx.tile".into(), body: Some(format!("<{rows}x{cols}x{elem}>").into()), params: Vec::new() }))
}

fn memref_ty<'a>(shape: &[i64], elem: Type<'a>) -> Type<'a> {
    Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::MemRef, shape: Some(shape.iter().map(|d| mlirformat::Dim::from(*d)).collect()), elem: elem.into(), extras: Vec::new() }))
}

fn is_float_ip(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(FloatKind::BF16 | FloatKind::F8E5M2 | FloatKind::F8E4M3FN))
}

const LO_BF16: [i64; 32] = [0, 32, 1, 33, 2, 34, 3, 35, 8, 40, 9, 41, 10, 42, 11, 43, 16, 48, 17, 49, 18, 50, 19, 51, 24, 56, 25, 57, 26, 58, 27, 59];
const HI_BF16: [i64; 32] = [4, 36, 5, 37, 6, 38, 7, 39, 12, 44, 13, 45, 14, 46, 15, 47, 20, 52, 21, 53, 22, 54, 23, 55, 28, 60, 29, 61, 30, 62, 31, 63];
const LO_8: [i64; 64] = [
    0, 32, 64, 96, 1, 33, 65, 97, 2, 34, 66, 98, 3, 35, 67, 99, 8, 40, 72, 104, 9, 41, 73, 105, 10, 42, 74, 106, 11, 43, 75, 107, 16, 48, 80, 112, 17, 49, 81, 113, 18, 50, 82, 114, 19, 51, 83, 115, 24, 56, 88, 120, 25, 57, 89, 121, 26, 58, 90, 122,
    27, 59, 91, 123,
];
const HI_8: [i64; 64] = [
    4, 36, 68, 100, 5, 37, 69, 101, 6, 38, 70, 102, 7, 39, 71, 103, 12, 44, 76, 108, 13, 45, 77, 109, 14, 46, 78, 110, 15, 47, 79, 111, 20, 52, 84, 116, 21, 53, 85, 117, 22, 54, 86, 118, 23, 55, 87, 119, 28, 60, 92, 124, 29, 61, 93, 125, 30, 62,
    94, 126, 31, 63, 95, 127,
];

impl<'a> Rw<'_, 'a> {
    fn x86_bin(&mut self, kind: u8, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.body[lhs].ty.clone();
        match kind {
            b'+' => self.put(arith::AddI { lhs, rhs, result, ..Default::default() }),
            b'-' => self.put(arith::SubI { lhs, rhs, result, ..Default::default() }),
            b'*' => self.put(arith::MulI { lhs, rhs, result, ..Default::default() }),
            b'/' => self.put(arith::DivUI { lhs, rhs, result, ..Default::default() }),
            _ => self.put(arith::RemUI { lhs, rhs, result, ..Default::default() }),
        }
    }

    fn x86_read(&mut self, ty: Type<'a>, base: ValueId, indices: &[ValueId], elem: &Type<'a>) -> ValueId {
        let padding = self.put(mlirformat::ub::PoisonOp { result: elem.clone(), ..Default::default() });
        let base_ty = self.body[base].ty.clone();
        let src_rank = base_ty.dims().map_or(0, |d| d.len()) as u32;
        let rank = vdims(&ty).map_or(0, |d| d.len()) as u32;
        let map = AffineMap { dims: src_rank, syms: 0, results: (src_rank - rank..src_rank).map(AffineExpr::Dim).collect() };
        self.put(vector::TransferReadOp {
            base,
            indices: indices.to_vec(),
            padding,
            permutation_map: Attribute::from(&map),
            in_bounds: Attribute::Array(vec![Attribute::Bool(true); rank as usize]),
            base_ty,
            indices_ty: Type::Index,
            padding_ty: elem.clone(),
            vector: ty,
            ..Default::default()
        })
    }

    fn x86_vload(&mut self, ty: Type<'a>, base: ValueId, indices: &[ValueId]) -> ValueId {
        let base_ty = self.body[base].ty.clone();
        self.put(vector::LoadOp { base, indices: indices.to_vec(), base_ty, indices_ty: Type::Index, result: ty, ..Default::default() })
    }

    fn x86_vstore(&mut self, value: ValueId, base: ValueId, indices: &[ValueId]) {
        let (value_to_store_ty, base_ty) = (self.body[value].ty.clone(), self.body[base].ty.clone());
        self.emit(vector::StoreOp { value_to_store: value, base, indices: indices.to_vec(), value_to_store_ty, base_ty, indices_ty: Type::Index, ..Default::default() });
    }

    fn tile_load(&mut self, ty: Type<'a>, base: ValueId, indices: &[ValueId]) -> ValueId {
        let base_ty = self.body[base].ty.clone();
        self.put(x86::TileLoadOp { base, indices: indices.to_vec(), base_ty, indices_ty: Type::Index, stride_ty: Type::Index, res: ty, ..Default::default() })
    }

    fn alloca(&mut self, ty: Type<'a>) -> ValueId {
        self.put(memref::AllocaOp { dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: ty, ..Default::default() })
    }

    /// collapseInnerDims: the two innermost dims of the memref `v` as one
    fn collapse_inner(&mut self, v: ValueId) -> ValueId {
        let ty = self.body[v].ty.clone();
        let Type::Shaped(s) = &ty else { return v };
        let rank = s.dims().map_or(0, |d| d.len()) as i64;
        if rank == 1 {
            return v;
        }
        let mut groups: Vec<Vec<i64>> = (0..rank - 2).map(|i| vec![i]).collect();
        groups.push((rank - 2..rank).collect());
        let result = s.collapsed(&groups).expect("collapsible inner dims");
        self.put(memref::CollapseShapeOp { src: v, reassociation: crate::Reshape::attr(&groups), src_ty: ty, result, ..Default::default() })
    }
}

impl VectorContractToAmxDotProduct {
    /// contractionUsersAfterYield: the value the one use of `v` takes it to through `scf.yield`s
    fn after_yield(b: &Body<'_>, v: ValueId) -> Option<ValueId> {
        let u = b[v].uses.single()?;
        if !b[u.op].is::<scf::YieldOp>() {
            return Some(v);
        }
        let parent = b.parent_op(u.op)?;
        Self::after_yield(b, *b[parent].results.get(u.index as usize)?)
    }

    fn read_of(b: &Body<'_>, v: ValueId) -> Option<(OpId, ValueId, Vec<ValueId>)> {
        let d = b.def_op(v)?;
        if let Some(r) = b[d].typed::<vector::TransferReadOp>() {
            return Some((d, r.base, r.indices.clone()));
        }
        b[d].typed::<vector::LoadOp>().map(|l| (d, l.base, l.indices.clone()))
    }

    fn is_memref(b: &Body<'_>, v: ValueId) -> bool {
        matches!(&b[v].ty, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::MemRef)
    }

    /// isReadSrcMemref
    fn reads_memref(b: &Body<'_>, v: ValueId) -> bool {
        Self::read_of(b, v).is_some_and(|(_, src, _)| Self::is_memref(b, src))
    }

    /// getSrcIndxValue: the memref and indices of the read of `v`, without the last index and its
    /// two inner dims collapsed for an A or B
    fn src_index<'a>(rw: &mut Rw<'_, 'a>, v: ValueId, not_acc: bool) -> Option<(ValueId, Vec<ValueId>)> {
        let (_, mut src, mut indices) = Self::read_of(rw.body, v)?;
        if !Self::is_memref(rw.body, src) {
            return None;
        }
        if not_acc {
            indices.pop();
            src = rw.collapse_inner(src);
        }
        Some((src, indices))
    }

    /// validateLoopStep
    fn valid_step(b: &Body<'_>, step: ValueId, value: i64) -> bool {
        b.def_op(step).filter(|d| b[*d].is::<arith::Constant>()).and_then(|_| b.const_index(step)).is_some_and(|c| c == value || c == 1)
    }

    /// validateContractOps
    fn valid_contract(b: &Body<'_>, op: OpId, blocking: i64, buffers: Option<(ValueId, ValueId)>) -> bool {
        let Some(c) = b[op].typed::<vector::ContractionOp>() else { return false };
        if let Some((lb, rb)) = buffers {
            let (Some((_, l, _)), Some((_, r, _))) = (Self::read_of(b, c.lhs), Self::read_of(b, c.rhs)) else { return false };
            if !Self::is_memref(b, l) || !Self::is_memref(b, r) || l != lb || r != rb {
                return false;
            }
        }
        if Self::after_yield(b, b[op].results[0]).is_none() {
            return false;
        }
        let odd = |v: ValueId| vdims(&b[v].ty).map(|d| d.into_iter().filter(|d| *d != 16 && *d != 1).collect::<Vec<_>>());
        let (Some(acc), Some(l), Some(r)) = (odd(c.acc), odd(c.lhs), odd(c.rhs)) else { return false };
        acc.is_empty() && l == [blocking] && r == [blocking]
    }

    /// getIndexPosition: where the induction variable of `loop` is an offset of the subview the read
    /// of `v` reads
    fn index_position(b: &Body<'_>, v: ValueId, loop_: OpId) -> usize {
        let iv = b[b[b[loop_].regions()[0]].blocks[0]].args[0];
        let Some((_, src, _)) = Self::read_of(b, v) else { return 0 };
        let Some(sv) = b.def_op(src).and_then(|d| b[d].typed::<memref::SubViewOp>()) else { return 0 };
        sv.offsets.iter().position(|o| *o == iv).unwrap_or(0)
    }

    /// createTileLoads
    fn tile_loads<'a>(rw: &mut Rw<'_, 'a>, x: &Amx<'a>, operand: ValueId, mat: ValueId, rhs: bool) -> ValueId {
        let (_, _, mut indices) = Self::read_of(rw.body, operand).expect("a read");
        if x.vnni {
            indices.pop();
        }
        if rhs && x.vnni {
            let c = rw.x86_index(x.blocking);
            let last = indices.len() - 1;
            indices[last] = rw.x86_bin(b'*', indices[last], c);
        }
        rw.tile_load(tile_ty(16, 16 * x.blocking, &x.ip), mat, &indices)
    }

    /// performShuffle: B's rows, read two at a time, interleaved into the packed buffer
    fn shuffle_into<'a>(rw: &mut Rw<'_, 'a>, mat_b: ValueId, ip: &Type<'a>, offset: i64, packed: ValueId, store_at: ValueId) {
        let c0 = rw.x86_index(0);
        let c16 = rw.x86_index(16);
        let rank = rw.body[mat_b].ty.dims().map_or(0, |d| d.len());
        let mut offsets = vec![c0; rank];
        let step = rw.x86_index(offset);
        let bound = rw.x86_index(16 * offset);
        let half = rw.x86_index(offset / 2);
        let bf16 = is_bf16(ip);
        let ip = ip.clone();
        rw.build_for(c0, bound, step, &[], &mut |rw, iv, _| {
            offsets[rank - 2] = iv;
            let vt = if bf16 { vty(&[16 * offset], ip.clone()) } else { vty(&[2, 16 * (offset / 2)], ip.clone()) };
            let flat = vty(&[16 * offset], ip.clone());
            let mut v1 = rw.x86_read(vt.clone(), mat_b, &offsets, &ip);
            if !bf16 {
                v1 = rw.x86_cast(flat.clone(), v1);
            }
            let inc = rw.x86_bin(b'+', half, iv);
            offsets[rank - 2] = inc;
            let mut v2 = rw.x86_read(vt, mat_b, &offsets, &ip);
            if !bf16 {
                v2 = rw.x86_cast(flat.clone(), v2);
            }
            let (lo, hi): (&[i64], &[i64]) = if bf16 { (&LO_BF16, &HI_BF16) } else { (&LO_8, &HI_8) };
            let s1 = rw.x86_shuffle(flat.clone(), v1, v2, lo);
            let s2 = rw.x86_shuffle(flat.clone(), v1, v2, hi);
            let i1 = rw.x86_bin(b'/', iv, step);
            let i2 = rw.x86_bin(b'+', i1, c16);
            rw.x86_vstore(s1, packed, &[store_at, i1, c0]);
            rw.x86_vstore(s2, packed, &[store_at, i2, c0]);
            Vec::new()
        });
    }

    /// packInputs: the tile loads of the packed buffer for each pair of contractions' B reads
    fn pack_inputs<'a>(rw: &mut Rw<'_, 'a>, x: &Amx<'a>, mat_b: Option<ValueId>, p: Packing, store_at: ValueId, load_at: ValueId) -> BTreeMap<OpId, ValueId> {
        let mut loads = BTreeMap::new();
        let c0 = rw.x86_index(0);
        let c16 = rw.x86_index(16);
        let packed = p.buffer.expect("a packed buffer");
        for j in 0..x.ops.len() {
            for i in 0..x.ops.len() {
                if i == j || !rw.body.valid_contract_pair(x.ops[j], x.ops[i], true, 16) {
                    continue;
                }
                let rhs_j = rw.body[x.ops[j]].typed::<vector::ContractionOp>().expect("a contraction").rhs;
                let rhs_i = rw.body[x.ops[i]].typed::<vector::ContractionOp>().expect("a contraction").rhs;
                let read_j = rw.body.def_op(rhs_j).expect("a read");
                if loads.contains_key(&read_j) {
                    continue;
                }
                if p.pack {
                    Self::shuffle_into(rw, mat_b.expect("a B to pack"), &x.ip, x.blocking, packed, store_at);
                }
                let t = tile_ty(16, 16 * x.blocking, &x.ip);
                let row1 = rw.tile_load(t.clone(), packed, &[load_at, c0, c0]);
                let row2 = rw.tile_load(t, packed, &[load_at, c16, c0]);
                loads.insert(read_j, row1);
                loads.entry(rw.body.def_op(rhs_i).expect("a read")).or_insert(row2);
            }
        }
        loads
    }

    /// createTiledDp: a tile dot product of each contraction, on the accumulators `accs`
    fn tiled_dp<'a>(rw: &mut Rw<'_, 'a>, x: &Amx<'a>, mut mat_a: ValueId, mut mat_b: Option<ValueId>, accs: &[ValueId], p: Packing, store_at: ValueId, load_at: ValueId) -> Vec<ValueId> {
        if x.vnni {
            mat_a = rw.collapse_inner(mat_a);
            mat_b = mat_b.map(|b| rw.collapse_inner(b));
        }
        let mut loads = if x.vnni { BTreeMap::new() } else { Self::pack_inputs(rw, x, mat_b, p, store_at, load_at) };
        let mut out = Vec::new();
        for (i, op) in x.ops.iter().enumerate() {
            let c = rw.body[*op].typed::<vector::ContractionOp>().expect("a contraction").clone();
            let rl = rw.body.def_op(c.lhs).expect("a read");
            let tl = match loads.get(&rl) {
                Some(t) => *t,
                None => {
                    let t = Self::tile_loads(rw, x, c.lhs, mat_a, false);
                    loads.insert(rl, t);
                    t
                }
            };
            let rr = rw.body.def_op(c.rhs).expect("a read");
            let tr = match loads.get(&rr) {
                Some(t) => *t,
                None => {
                    let t = Self::tile_loads(rw, x, c.rhs, mat_b.expect("a B"), true);
                    loads.insert(rr, t);
                    t
                }
            };
            out.push(Self::tile_mul(rw, x, tl, tr, accs[i]));
        }
        out
    }

    fn tile_mul<'a>(rw: &mut Rw<'_, 'a>, x: &Amx<'a>, lhs: ValueId, rhs: ValueId, acc: ValueId) -> ValueId {
        let res = tile_ty(16, 16, &x.op_ty);
        let (lhs_ty, rhs_ty) = (rw.body[lhs].ty.clone(), rw.body[rhs].ty.clone());
        if is_float_ip(&x.ip) {
            rw.put(x86::TileMulFOp { lhs, rhs, acc, lhs_ty, rhs_ty, res, ..Default::default() })
        } else {
            rw.put(x86::TileMulIOp { lhs, rhs, acc, lhs_ty, rhs_ty, res, ..Default::default() })
        }
    }

    /// createTileZeros: a zero tile of each contraction, before `loop_`
    fn tile_zeros<'a>(rw: &mut Rw<'_, 'a>, x: &Amx<'a>, loop_: OpId) -> Vec<ValueId> {
        rw.set_before(loop_);
        rw.loc = rw.body[loop_].loc();
        (0..x.ops.len()).map(|_| rw.put(x86::TileZeroOp { res: tile_ty(16, 16, &x.op_ty), ..Default::default() })).collect()
    }

    /// getIndxToLoadStoreFromPckBuffer
    fn buffer_index(rw: &mut Rw<'_, '_>, iv_inner: ValueId, iv_outer: ValueId, p: Packing, blocking: i64) -> ValueId {
        let c2 = rw.x86_index(2);
        let off = rw.x86_index(16 * blocking);
        let q = rw.x86_bin(b'/', iv_inner, off);
        let mut rem = rw.x86_bin(b'%', q, c2);
        if !p.ub_larger && !p.pack {
            rem = rw.x86_bin(b'%', iv_outer, c2);
        }
        if p.odd_quot {
            let ro = rw.x86_bin(b'%', iv_outer, c2);
            let sum = rw.x86_bin(b'+', rem, ro);
            rem = rw.x86_bin(b'%', sum, c2);
        }
        rem
    }

    /// createLoops: a loop over the reduction, its body the tile dot products
    #[allow(clippy::too_many_arguments)]
    fn loops<'a>(rw: &mut Rw<'_, 'a>, x: &Amx<'a>, bounds: (ValueId, ValueId, ValueId), iter: &[ValueId], outer: Option<(OpId, ValueId)>, inner: OpId, p: Packing) -> OpId {
        let (lb, ub, step) = bounds;
        let c0 = rw.x86_index(0);
        let c1 = rw.x86_index(1);
        let c2 = rw.x86_index(2);
        let offset = rw.body.def_op(step).filter(|d| rw.body[*d].is::<arith::Constant>()).and_then(|_| rw.body.const_index(step)).unwrap_or(16 * x.blocking);
        rw.build_for(lb, ub, step, iter, &mut |rw, iv_new, args| {
            let mut iv_new = iv_new;
            let mut iv_outer = outer.map(|o| o.1);
            let lhs_op = x.lhs_view;
            let mut map = Mapping::default();
            if let Some((ol, ov)) = outer {
                let k = Self::index_position(rw.body, x.contract.lhs, ol) + 1;
                map.map(rw.body[lhs_op].operands()[k], ov);
            }
            let k = Self::index_position(rw.body, x.contract.lhs, inner) + 1;
            map.map(rw.body[lhs_op].operands()[k], iv_new);
            let lhs_clone = rw.clone(lhs_op, &mut map);
            let (mut store_at, mut load_at) = (c0, c0);
            if !x.vnni {
                if outer.is_some() {
                    if p.inner_index == Some(0) {
                        if p.pack {
                            iv_new = c0;
                            let io = rw.x86_bin(b'+', c1, iv_outer.expect("an outer loop"));
                            iv_outer = Some(io);
                            if !p.ub_larger || p.odd_quot {
                                store_at = rw.x86_bin(b'%', io, c2);
                            }
                            let lm = rw.x86_bin(b'+', store_at, c1);
                            load_at = rw.x86_bin(b'%', lm, c2);
                        }
                    } else {
                        let n = rw.x86_index(offset);
                        iv_new = rw.x86_bin(b'+', n, iv_new);
                        store_at = Self::buffer_index(rw, iv_new, iv_outer.expect("an outer loop"), p, x.blocking);
                        let lm = rw.x86_bin(b'+', store_at, c1);
                        load_at = rw.x86_bin(b'%', lm, c2);
                    }
                } else if p.pack {
                    let n = rw.x86_index(offset);
                    iv_new = rw.x86_bin(b'+', n, iv_new);
                    let q = rw.x86_bin(b'/', iv_new, n);
                    store_at = rw.x86_bin(b'%', q, c2);
                    let lm = rw.x86_bin(b'+', store_at, c1);
                    load_at = rw.x86_bin(b'%', lm, c2);
                }
            }
            let rhs_op = x.rhs_view;
            let n_operands = rw.body[rhs_op].operands().len();
            let mut mat_b = if n_operands > 0 {
                let mut map = Mapping::default();
                if let Some((ol, _)) = outer {
                    let k = Self::index_position(rw.body, x.contract.rhs, ol) + 1;
                    if k < n_operands {
                        map.map(rw.body[rhs_op].operands()[k], iv_outer.expect("an outer loop"));
                    }
                }
                let k = Self::index_position(rw.body, x.contract.rhs, inner) + 1;
                if k < n_operands {
                    map.map(rw.body[rhs_op].operands()[k], iv_new);
                }
                let c = rw.clone(rhs_op, &mut map);
                Some(rw.body[c].results[0])
            } else {
                Some(rw.body[rhs_op].results[0])
            };
            if !x.vnni && !p.pack {
                let n = rw.x86_index(offset);
                mat_b = None;
                load_at = if outer.is_some() {
                    Self::buffer_index(rw, n, iv_outer.expect("an outer loop"), p, x.blocking)
                } else {
                    let q = rw.x86_bin(b'/', iv_new, n);
                    rw.x86_bin(b'%', q, c2)
                };
            }
            let a = rw.body[lhs_clone].results[0];
            Self::tiled_dp(rw, x, a, mat_b, args, p, store_at, load_at)
        })
    }

    fn for_parts(b: &Body<'_>, f: OpId) -> (ValueId, ValueId, ValueId) {
        let l = b[f].typed::<scf::For>().expect("an scf.for");
        (l.lower_bound, l.upper_bound, l.step)
    }

    /// The constant upper bound of `f`, or `default`
    fn const_ub(b: &Body<'_>, f: OpId, default: i64) -> i64 {
        let ub = Self::for_parts(b, f).1;
        b.def_op(ub).filter(|d| b[*d].is::<arith::Constant>()).and_then(|_| b.const_index(ub)).unwrap_or(default)
    }

    /// A contraction whose accumulator is read and written in its block: tile loads, a dot product
    /// and a store through a buffer
    fn in_block<'a>(rw: &mut Rw<'_, 'a>, op: OpId, c: &vector::ContractionOp<'a>, ip: Type<'a>, op_ty: Type<'a>, blocking: i64, vnni: bool, dim: i64) -> bool {
        if !Self::reads_memref(rw.body, c.acc) || !Self::valid_contract(rw.body, op, dim, None) {
            return false;
        }
        rw.set_before(op);
        let Some((buf_l, idx_l)) = Self::src_index(rw, c.lhs, vnni) else { return false };
        let Some((buf_r, idx_r)) = Self::src_index(rw, c.rhs, vnni) else { return false };
        let Some((buf_a, idx_a)) = Self::src_index(rw, c.acc, false) else { return false };
        let c0 = rw.x86_index(0);
        let t = tile_ty(16, 16 * blocking, &ip);
        let load_l = rw.tile_load(t.clone(), buf_l, &idx_l);
        let load_r = if !vnni {
            let (read, _, indices) = Self::read_of(rw.body, c.rhs).expect("a read");
            let vt = rw.body[rw.body[read].results[0]].ty.clone();
            let offsets: Vec<Ofr> = indices.iter().map(|i| Ofr::V(*i)).collect();
            let sizes: Vec<Ofr> = vdims(&vt).unwrap_or_default().into_iter().map(Ofr::C).collect();
            let strides = vec![Ofr::C(1); offsets.len()];
            let Type::Shaped(src) = rw.body[buf_r].ty.clone() else { return false };
            let Some(svt) = ofr_subview_type(&src, &offsets, &sizes, &strides, &vec![false; offsets.len()]) else { return false };
            let sv = subview(rw.body, buf_r, &[offsets, sizes, strides], svt);
            let sv = rw.put(sv);
            let packed = rw.alloca(memref_ty(&[16, 16 * blocking], ip.clone()));
            let step = rw.x86_index(blocking);
            let bound = rw.x86_index(blocking * 16);
            let next_load = rw.x86_index(blocking / 2);
            let next_store = rw.x86_index(16 * (blocking / 2));
            let mut idx = idx_r.clone();
            let ipc = ip.clone();
            rw.build_for(c0, bound, step, &[], &mut |rw, iv, _| {
                let i1 = rw.x86_bin(b'+', next_load, iv);
                let n = idx.len();
                idx[n - 2] = iv;
                idx[n - 1] = c0;
                let half = vty(&[16 * (blocking / 2)], ipc.clone());
                let v1 = rw.x86_vload(half.clone(), sv, &idx);
                idx[n - 2] = i1;
                let v2 = rw.x86_vload(half, sv, &idx);
                let (s1, s2) = if blocking == 2 {
                    let t = vty(&[16], ipc.clone());
                    (rw.x86_shuffle(t.clone(), v1, v2, &[0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23]), rw.x86_shuffle(t, v1, v2, &[8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31]))
                } else {
                    let t = vty(&[32], ipc.clone());
                    (
                        rw.x86_shuffle(t.clone(), v1, v2, &[0, 16, 32, 48, 1, 17, 33, 49, 2, 18, 34, 50, 3, 19, 35, 51, 4, 20, 36, 52, 5, 21, 37, 53, 6, 22, 38, 54, 7, 23, 39, 55]),
                        rw.x86_shuffle(t, v1, v2, &[8, 24, 40, 56, 9, 25, 41, 57, 10, 26, 42, 58, 11, 27, 43, 59, 12, 28, 44, 60, 13, 29, 45, 61, 14, 30, 46, 62, 15, 31, 47, 63]),
                    )
                };
                let rem = rw.x86_bin(b'/', iv, step);
                rw.x86_vstore(s1, packed, &[rem, c0]);
                rw.x86_vstore(s2, packed, &[rem, next_store]);
                Vec::new()
            });
            rw.tile_load(t, packed, &[c0, c0])
        } else {
            rw.tile_load(t, buf_r, &idx_r)
        };
        let ta = tile_ty(16, 16, &op_ty);
        let load_a = rw.tile_load(ta.clone(), buf_a, &idx_a);
        let (lhs_ty, rhs_ty) = (rw.body[load_l].ty.clone(), rw.body[load_r].ty.clone());
        let dp = if is_float_ip(&ip) {
            rw.put(x86::TileMulFOp { lhs: load_l, rhs: load_r, acc: load_a, lhs_ty, rhs_ty, res: ta, ..Default::default() })
        } else {
            rw.put(x86::TileMulIOp { lhs: load_l, rhs: load_r, acc: load_a, lhs_ty, rhs_ty, res: ta, ..Default::default() })
        };
        let result = rw.alloca(memref_ty(&[16, 16], op_ty.clone()));
        let (base_ty, val_ty) = (rw.body[result].ty.clone(), rw.body[dp].ty.clone());
        rw.emit(x86::TileStoreOp { base: result, indices: vec![c0, c0], val: dp, base_ty, indices_ty: Type::Index, val_ty, stride_ty: Type::Index, ..Default::default() });
        let mut row = rw.x86_read(vty(&[16, 16], op_ty.clone()), result, &[c0, c0], &op_ty);
        let Some(target) = Self::after_yield(rw.body, rw.body[op].results[0]) else { return false };
        let tt = rw.body[target].ty.clone();
        if vdims(&tt).is_some() {
            row = rw.x86_cast(tt, row);
        }
        rw.replace_all_uses(target, row);
        true
    }
}

#[crate::patterns]
impl VectorContractToAmxDotProduct {
    /// The contractions of a reduction loop (nest) as AMX tile dot products on zero tiles, added to
    /// the accumulator after the loops
    #[rewrite(vector::ContractionOp)]
    fn contract_to_amx_tiles<'a>(rw: &mut Rw<'_, 'a>, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        if !kind_is_add(&c) {
            return false;
        }
        let le = rw.body[c.lhs].ty.element_type().clone();
        let blocking: i64 = if is_bf16(&le) { 2 } else { 4 };
        let Some(maps) = indexing_maps(&c) else { return false };
        let vnni = in_vnni_layout(rw.body, op, &maps, Some(blocking));
        if !is_bf16(&le) && !is_signless(&le, 8) && !matches!(le, Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2)) {
            return false;
        }
        if le != *rw.body[c.rhs].ty.element_type() {
            return false;
        }
        let acc_ty = rw.body[c.acc].ty.clone();
        if vdims(&acc_ty).is_none() {
            return false;
        }
        let ae = acc_ty.element_type().clone();
        if (is_float_ip(&le) && !is_f32(&ae)) || (is_signless(&le, 8) && !is_signless(&ae, 32)) {
            return false;
        }
        let acc_read = rw.body.trace_to_read(c.acc);
        let result_write = rw.body.trace_to_write(rw.body[op].results[0]);
        let (Some(acc_read), Some(result_write)) = (acc_read, result_write) else { return false };
        let (ip, op_ty) = if is_signless(&le, 8) { (Type::int(8), Type::int(32)) } else { (le.clone(), Type::Float(FloatKind::F32)) };
        let same = |b: &Body<'_>, x: OpId| b[x].parent == b[op].parent;
        let (read_here, write_here) = (same(rw.body, acc_read), same(rw.body, result_write));
        if read_here != write_here {
            return false;
        }
        if !Self::reads_memref(rw.body, c.lhs) || !Self::reads_memref(rw.body, c.rhs) {
            return false;
        }
        let dim = if vnni { blocking } else { 16 * blocking };
        if read_here {
            return Self::in_block(rw, op, &c, ip, op_ty, blocking, vnni, dim);
        }
        let mut loops = Vec::new();
        let mut current = op;
        loop {
            let mut up = rw.body.parent_op(current);
            while let Some(p) = up.filter(|p| !rw.body[*p].is::<scf::For>()) {
                up = rw.body.parent_op(p);
            }
            let Some(parent) = up else { return false };
            loops.push(parent);
            if rw.body[acc_read].parent == rw.body[parent].parent {
                break;
            }
            current = parent;
        }
        if loops.is_empty() || loops.len() > 2 {
            return false;
        }
        let (Some((_, buf_l, _)), Some((_, buf_r, _))) = (Self::read_of(rw.body, c.lhs), Self::read_of(rw.body, c.rhs)) else { return false };
        if !Self::is_memref(rw.body, buf_l) || !Self::is_memref(rw.body, buf_r) {
            return false;
        }
        let (Some(lhs_view), Some(rhs_view)) = (rw.body.def_op(buf_l), rw.body.def_op(buf_r)) else { return false };
        let body_block = rw.body[rw.body[loops[0]].regions()[0]].blocks[0];
        let mut ops = Vec::new();
        for o in rw.body.block_ops(body_block) {
            if rw.body[o].is::<vector::ContractionOp>() {
                if !Self::valid_contract(rw.body, o, dim, Some((buf_l, buf_r))) {
                    return false;
                }
                ops.push(o);
            }
        }
        if !vnni {
            let mut pairs = 0;
            for j in 0..ops.len() {
                for i in j..ops.len() {
                    if i != j && rw.body.valid_contract_pair(ops[j], ops[i], true, 16) {
                        pairs += 2;
                    }
                }
            }
            if pairs != ops.len() {
                return false;
            }
        }
        let x = Amx { ip: ip.clone(), op_ty: op_ty.clone(), blocking, vnni, lhs_view, rhs_view, contract: c.clone(), ops: ops.clone() };
        let step_value = if vnni { 16 } else { 16 * blocking };
        let ub_default = 16 * blocking;
        let new_loop;
        let outer_loop;
        if loops.len() == 2 {
            let (outer, inner) = (loops[1], loops[0]);
            let (olb, oub, ostep) = Self::for_parts(rw.body, outer);
            let (ilb, iub, istep) = Self::for_parts(rw.body, inner);
            if !Self::valid_step(rw.body, ostep, 1) || !Self::valid_step(rw.body, istep, step_value) {
                return false;
            }
            let zeros = Self::tile_zeros(rw, &x, outer);
            let oloc = rw.body[outer].loc();
            let iloc = rw.body[inner].loc();
            if vnni {
                rw.loc = oloc.clone();
                let p = Packing { buffer: None, pack: true, inner_index: None, ub_larger: false, odd_quot: false };
                new_loop = rw.build_for(olb, oub, ostep, &zeros, &mut |rw, iv_outer, args| {
                    rw.loc = iloc.clone();
                    let l = Self::loops(rw, &x, (ilb, iub, istep), args, Some((outer, iv_outer)), inner, p);
                    rw.loc = oloc.clone();
                    rw.body[l].results.to_vec()
                });
            } else {
                let ub_val = Self::const_ub(rw.body, inner, ub_default);
                let ub_larger = ub_val > 16 * blocking;
                let odd_quot = (ub_val / (16 * blocking)) % 2 == 1 && ub_larger;
                rw.set_before(outer);
                rw.loc = oloc.clone();
                let c0 = rw.x86_index(0);
                let c1 = rw.x86_index(1);
                let spill_bound = rw.x86_index(16 * blocking);
                let spill_outer = rw.x86_bin(b'-', oub, c1);
                rw.loc = iloc.clone();
                let spill_inner = rw.x86_bin(b'-', iub, spill_bound);
                rw.loc = oloc.clone();
                let packed = rw.alloca(memref_ty(&[2, 32, blocking * 16], ip.clone()));
                let mut map = Mapping::default();
                let k = Self::index_position(rw.body, c.rhs, outer) + 1;
                map.map(rw.body[rhs_view].operands()[k], olb);
                let k = Self::index_position(rw.body, c.rhs, inner) + 1;
                map.map(rw.body[rhs_view].operands()[k], ilb);
                let rhs_clone = rw.clone(rhs_view, &mut map);
                let qb = rw.x86_bin(b'/', olb, ostep);
                let qk = rw.x86_bin(b'/', ilb, istep);
                let qa = rw.x86_bin(b'+', qb, qk);
                let c2 = rw.x86_index(2);
                let rem = rw.x86_bin(b'%', qa, c2);
                let rb = rw.body[rhs_clone].results[0];
                Self::shuffle_into(rw, rb, &ip, blocking, packed, rem);
                let spill_index = rw.body.const_index(spill_bound);
                let p1 = Packing { buffer: Some(packed), pack: true, inner_index: spill_index, ub_larger, odd_quot };
                let p2 = Packing { inner_index: Some(0), ..p1 };
                let _ = c0;
                let non_spill = rw.build_for(olb, spill_outer, ostep, &zeros, &mut |rw, iv_outer, args| {
                    rw.loc = iloc.clone();
                    let l1 = Self::loops(rw, &x, (ilb, spill_inner, istep), args, Some((outer, iv_outer)), inner, p1);
                    let r1 = rw.body[l1].results.to_vec();
                    let l = Self::loops(rw, &x, (spill_inner, iub, istep), &r1, Some((outer, iv_outer)), inner, p2);
                    rw.loc = oloc.clone();
                    rw.body[l].results.to_vec()
                });
                let carried = rw.body[non_spill].results.to_vec();
                let p3 = Packing { pack: false, ..p2 };
                new_loop = rw.build_for(spill_outer, oub, ostep, &carried, &mut |rw, iv_outer, args| {
                    rw.loc = iloc.clone();
                    let l1 = Self::loops(rw, &x, (ilb, spill_inner, istep), args, Some((outer, iv_outer)), inner, p1);
                    let r1 = rw.body[l1].results.to_vec();
                    let l = Self::loops(rw, &x, (spill_inner, iub, istep), &r1, Some((outer, iv_outer)), inner, p3);
                    rw.loc = oloc.clone();
                    rw.body[l].results.to_vec()
                });
            }
            outer_loop = outer;
        } else {
            let inner = loops[0];
            let (ilb, iub, istep) = Self::for_parts(rw.body, inner);
            if !Self::valid_step(rw.body, istep, step_value) {
                return false;
            }
            let zeros = Self::tile_zeros(rw, &x, inner);
            let iloc = rw.body[inner].loc();
            rw.loc = iloc.clone();
            if vnni {
                let p = Packing { buffer: None, pack: true, inner_index: None, ub_larger: false, odd_quot: false };
                new_loop = Self::loops(rw, &x, (ilb, iub, istep), &zeros, None, inner, p);
            } else {
                let ub_val = Self::const_ub(rw.body, inner, ub_default);
                let ub_larger = ub_val > 16 * blocking;
                let odd_quot = (ub_val / (16 * blocking)) % 2 == 1 && ub_larger;
                rw.set_before(inner);
                let c0 = rw.x86_index(0);
                let offset = rw.body.def_op(istep).filter(|d| rw.body[*d].is::<arith::Constant>()).and_then(|_| rw.body.const_index(istep)).unwrap_or(16 * blocking);
                let spill_bound = rw.x86_index(offset);
                let spill_inner = rw.x86_bin(b'-', iub, spill_bound);
                let packed = rw.alloca(memref_ty(&[2, 32, blocking * 16], ip.clone()));
                let mut map = Mapping::default();
                let k = Self::index_position(rw.body, c.rhs, inner) + 1;
                map.map(rw.body[rhs_view].operands()[k], ilb);
                let rhs_clone = rw.clone(rhs_view, &mut map);
                let qk = rw.x86_bin(b'/', ilb, istep);
                let c2 = rw.x86_index(2);
                let rem = rw.x86_bin(b'%', qk, c2);
                let rb = rw.body[rhs_clone].results[0];
                Self::shuffle_into(rw, rb, &ip, blocking, packed, rem);
                let p1 = Packing { buffer: Some(packed), pack: true, inner_index: Some(offset), ub_larger, odd_quot };
                let non_spill = Self::loops(rw, &x, (ilb, spill_inner, istep), &zeros, None, inner, p1);
                let carried = rw.body[non_spill].results.to_vec();
                let _ = c0;
                let p2 = Packing { pack: false, inner_index: Some(0), ..p1 };
                new_loop = Self::loops(rw, &x, (spill_inner, iub, istep), &carried, None, inner, p2);
            }
            outer_loop = inner;
        }
        rw.loc = rw.body[outer_loop].loc();
        let (_, src_acc, mut idx_acc) = Self::read_of(rw.body, rw.body[acc_read].results[0]).expect("a read");
        let shape = rw.body[src_acc].ty.dims().unwrap_or_default();
        let (m, n) = (shape[shape.len() - 2], shape[shape.len() - 1]);
        let dps = rw.body[new_loop].results.to_vec();
        let result = rw.alloca(memref_ty(&[m, n], op_ty.clone()));
        let mut k = 0;
        for i in (0..m).step_by(16) {
            for j in (0..n).step_by(16) {
                let ii = rw.x86_index(i);
                let jj = rw.x86_index(j);
                let (base_ty, val_ty) = (rw.body[result].ty.clone(), rw.body[dps[k]].ty.clone());
                rw.emit(x86::TileStoreOp { base: result, indices: vec![ii, jj], val: dps[k], base_ty, indices_ty: Type::Index, val_ty, stride_ty: Type::Index, ..Default::default() });
                k += 1;
            }
        }
        let c0 = rw.x86_index(0);
        let c16 = rw.x86_index(16);
        let one = rw.x86_index(1);
        let nb = rw.x86_index(n);
        let row_ty = vty(&[16], op_ty.clone());
        let float = is_float_ip(&ip);
        rw.build_for(c0, nb, one, &[], &mut |rw, iv, _| {
            let row = rw.x86_vload(row_ty.clone(), result, &[iv, c0]);
            let row2 = rw.x86_vload(row_ty.clone(), result, &[iv, c16]);
            let (s1, s2) = if vnni {
                (row, row2)
            } else {
                (
                    rw.x86_shuffle(row_ty.clone(), row, row2, &[0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23]),
                    rw.x86_shuffle(row_ty.clone(), row, row2, &[8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31]),
                )
            };
            let len = idx_acc.len();
            idx_acc[len - 2] = iv;
            idx_acc[len - 1] = c0;
            let c1 = rw.x86_vload(row_ty.clone(), src_acc, &idx_acc);
            idx_acc[len - 1] = c16;
            let c2 = rw.x86_vload(row_ty.clone(), src_acc, &idx_acc);
            let (a1, a2) = if float {
                (rw.put(arith::AddF { lhs: s1, rhs: c1, result: row_ty.clone(), ..Default::default() }), rw.put(arith::AddF { lhs: s2, rhs: c2, result: row_ty.clone(), ..Default::default() }))
            } else {
                (rw.x86_bin(b'+', s1, c1), rw.x86_bin(b'+', s2, c2))
            };
            rw.x86_vstore(a1, result, &[iv, c0]);
            rw.x86_vstore(a2, result, &[iv, c16]);
            Vec::new()
        });
        let mut reads = Vec::new();
        for i in (0..m).step_by(16) {
            for j in (0..n).step_by(16) {
                let ii = rw.x86_index(i);
                let jj = rw.x86_index(j);
                reads.push(rw.x86_read(vty(&[16, 16], op_ty.clone()), result, &[ii, jj], &op_ty));
            }
        }
        for (i, o) in ops.iter().enumerate() {
            let Some(target) = Self::after_yield(rw.body, rw.body[*o].results[0]) else { continue };
            let mut v = reads[i];
            let tt = rw.body[target].ty.clone();
            if vdims(&tt).is_some() {
                v = rw.x86_cast(tt, reads[i]);
            }
            rw.replace_all_uses(target, v);
        }
        true
    }
}
