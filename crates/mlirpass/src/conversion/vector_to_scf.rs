//! `convert-vector-to-scf` (upstream `VectorToSCF.cpp`): `vector.transfer_read` / `transfer_write`
//! of rank above the target unrolled or lowered into `scf.for` loops over memref buffers, 1-d ones
//! of non-unit strides into loops of scalar loads and stores, `vector.print` into loops of scalar
//! prints
//!
//! Options in types, a compromise: `target-rank` (0..=8) and `lower-tensors` are what the patterns
//! read, so they are const parameters of the pattern types (`<const RANK: usize, const TENSORS:
//! bool>`), the pass picking the instance by `match`; `full-unroll`, `lower-scalable` and
//! "target rank 1" only choose which patterns run, by name (`Selection::filtered`). The other way,
//! (b): a configuration the `Pattern` trait carries (`apply` given the pass's options, or an
//! associated `Config` the `Selection` holds) -- to do in rewrite.rs once more passes have integer
//! options (jw238-3e, 2026-12-04).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, Attribute, Contains, Dim, Mapping, NamedAttr, OpId, Shaped, ShapedKind, Str, Type, ValueId, SSA};
use mlirformat::{affine, arith, memref, scf, tensor, vector, Ofr};
use moremath::Executor;

use crate::analysis::MemrefLayout;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The discardable attribute marking a transfer prepared for its loop (upstream's
/// `kPassLabel`)
const LABEL: &str = "__vector_to_scf_lowering__";

const SGT: i64 = 4;
const ULT: i64 = 6;

/// The ops the patterns look at or make
pub trait VectorScfRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::TypeCastOp<'a>> + Contains<vector::PrintOp<'a>> + Contains<vector::VectorScaleOp<'a>> + Contains<vector::FromElementsOp<'a>> + Contains<vector::CreateMaskOp<'a>> + Contains<vector::ConstantMaskOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::BitCastOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::MaskOp<'a>>
    + Contains<memref::AllocaOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::DimOp<'a>> + Contains<tensor::DimOp<'a>>
    + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtSI<'a>>
    + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> + Contains<affine::Apply<'a>>
{
}

impl<'a, O> VectorScfRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::TypeCastOp<'a>> + Contains<vector::PrintOp<'a>> + Contains<vector::VectorScaleOp<'a>> + Contains<vector::FromElementsOp<'a>> + Contains<vector::CreateMaskOp<'a>> + Contains<vector::ConstantMaskOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::BitCastOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::MaskOp<'a>>
        + Contains<memref::AllocaOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::DimOp<'a>> + Contains<tensor::DimOp<'a>>
        + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtSI<'a>>
        + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> + Contains<affine::Apply<'a>>
{
}

/// The shape and scalable dims of the vector type `t`
fn vshape(t: &Type<'_>) -> Option<(Vec<i64>, Vec<bool>)> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => {
            let dims = s.shape.as_ref()?;
            Some(dims.iter().map(|d| match d {
                Dim::Static(n) => (*n, false),
                Dim::Scalable(n) => (*n, true),
                Dim::Dynamic => (Dim::DYNAMIC, false),
            }).unzip())
        }
        _ => None,
    }
}

fn elem<'x, 'a>(t: &'x Type<'a>) -> &'x Type<'a> {
    t.element_type()
}

fn bools<'a>(v: &[bool]) -> Attribute<'a> {
    Attribute::Array(v.iter().map(|b| Attribute::Bool(*b)).collect())
}

fn has_label<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    ssa.attrs(op).iter().any(|a| a.name == LABEL)
}

/// A transfer op read apart
#[derive(Clone)]
struct Xfer<'a> {
    read: bool,
    base: ValueId,
    indices: Vec<ValueId>,
    /// The padding of a read, the value of a write
    value: ValueId,
    mask: Option<ValueId>,
    vt: Type<'a>,
    map: AffineMap,
    in_bounds: Vec<bool>,
    tensor: bool,
}

impl<'a> Xfer<'a> {
    fn of<O: VectorScfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Self> {
        let (read, base, indices, value, mask, vt, map, in_bounds) = if let Some(r) = ssa.get::<vector::TransferReadOp<'a>>(op) {
            let p = vector::TransferReadOp::parts(ssa, op);
            (true, p.base, p.indices, p.padding, p.mask.first().copied(), p.vector, r.permutation_map.clone(), r.in_bounds.clone())
        } else if let Some(w) = ssa.get::<vector::TransferWriteOp<'a>>(op) {
            let p = vector::TransferWriteOp::parts(ssa, op);
            (false, p.base, p.indices, p.value_to_store, p.mask.first().copied(), p.value_to_store_ty, w.permutation_map.clone(), w.in_bounds.clone())
        } else {
            return None;
        };
        let in_bounds = match in_bounds {
            Attribute::Array(a) => a.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
            _ => Vec::new(),
        };
        let tensor = matches!(ssa.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        Some(Self { read, base, indices, value, mask, vt, map: AffineMap::try_from(&map).ok()?, in_bounds, tensor })
    }

    fn rank(&self) -> usize {
        vshape(&self.vt).map_or(0, |s| s.0.len())
    }

    fn scalable0(&self) -> bool {
        vshape(&self.vt).is_some_and(|s| s.1.first() == Some(&true))
    }

    fn unpacked_dim(&self) -> Option<usize> {
        match self.map.results.first() {
            Some(AffineExpr::Dim(d)) => Some(*d as usize),
            _ => None,
        }
    }

    fn broadcast0(&self) -> bool {
        self.unpacked_dim().is_none()
    }

    fn in_bounds0(&self) -> bool {
        self.in_bounds.first().copied().unwrap_or(false)
    }

    fn unpacked_map(&self) -> AffineMap {
        AffineMap { results: self.map.results[1..].to_vec(), ..self.map.clone() }
    }

    fn mask_rank<O: mlircontext::Registry>(&self, ssa: &SSA<'a, O>) -> usize {
        self.mask.and_then(|m| vshape(ssa.value_type(m))).map_or(0, |s| s.0.len())
    }

    fn shaped_elem<O: mlircontext::Registry>(&self, ssa: &SSA<'a, O>) -> Type<'a> {
        elem(ssa.value_type(self.base)).clone()
    }
}

fn minor_identity(m: &AffineMap) -> bool {
    let (d, n) = (m.dims as usize, m.results.len());
    d >= n && m.results.iter().enumerate().all(|(i, r)| *r == AffineExpr::Dim((d - n + i) as u32))
}

fn minor_identity_with_broadcasting(m: &AffineMap) -> bool {
    let (d, n) = (m.dims as usize, m.results.len());
    d >= n && m.results.iter().enumerate().all(|(i, r)| matches!(r, AffineExpr::Const(0)) || *r == AffineExpr::Dim((d - n + i) as u32))
}

fn permutation_of_minor_identity(m: &AffineMap) -> Option<Vec<usize>> {
    let (d, n) = (m.dims as usize, m.results.len());
    let start = d.saturating_sub(n);
    let lead = n.saturating_sub(d);
    let mut perm = vec![0usize; n];
    let mut found = vec![false; d.max(n)];
    let mut bcast = Vec::new();
    for (i, r) in m.results.iter().enumerate() {
        match r {
            AffineExpr::Const(0) => bcast.push(i),
            AffineExpr::Dim(p) if *p as usize >= start => {
                let np = *p as usize - start + lead;
                perm[i] = np;
                found[np] = true;
            }
            _ => return None,
        }
    }
    let mut pos = 0;
    for i in bcast {
        while pos < found.len() && found[pos] {
            pos += 1;
        }
        perm[i] = pos;
        pos += 1;
    }
    Some(perm)
}

fn inverse_permutation(m: &AffineMap) -> Option<AffineMap> {
    let mut exprs: Vec<Option<AffineExpr>> = vec![None; m.dims as usize];
    for (i, r) in m.results.iter().enumerate() {
        if let AffineExpr::Dim(d) = r
            && exprs[*d as usize].is_none()
        {
            exprs[*d as usize] = Some(AffineExpr::Dim(i as u32));
        }
    }
    let seen: Vec<AffineExpr> = exprs.into_iter().flatten().collect();
    (seen.len() == m.dims as usize).then(|| AffineMap { dims: m.results.len() as u32, syms: 0, results: seen })
}

fn split(pos: &[Ofr]) -> (Vec<i64>, Vec<ValueId>) {
    let mut st = Vec::new();
    let mut dy = Vec::new();
    for p in pos {
        match p {
            Ofr::C(c) => st.push(*c),
            Ofr::V(v) => {
                st.push(Dim::DYNAMIC);
                dy.push(*v);
            }
        }
    }
    (st, dy)
}

fn unpack_one_dim<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    let Type::Shaped(m) = t else { return None };
    let (vs, sc) = vshape(&m.elem)?;
    if sc.first() == Some(&true) {
        return None;
    }
    let mut shape = m.shape.clone()?;
    shape.push(Dim::Static(vs[0]));
    let inner = Type::vector(&vs[1..], &sc[1..], elem(&m.elem).clone());
    Some(Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(shape), elem: inner.into(), extras: Vec::new() })))
}

fn drop_dim0<'a>(t: &Type<'a>) -> Type<'a> {
    let (s, sc) = vshape(t).unwrap_or_default();
    Type::vector(s.get(1..).unwrap_or(&[]), sc.get(1..).unwrap_or(&[]), elem(t).clone())
}

/// What the patterns build with, at the rewriter's insertion point
struct B<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: VectorScfRegistry<'a>> B<'_, '_, 'a, O> {
    fn ssa(&self) -> &SSA<'a, O> {
        self.rw.ssa()
    }

    fn ty(&self, v: ValueId) -> Type<'a> {
        self.ssa().value_type(v).clone()
    }

    fn cidx(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        let d = self.ssa().defining_op(v)?;
        let c = self.ssa().get::<arith::Constant<'a>>(d)?;
        i64::try_from(mlircontext::Const::try_from(&c.value).ok()?.as_int()?.signed()).ok()
    }

    /// `a + b`: a constant where both are, else `affine.apply (d0 + d1)` (upstream
    /// `makeComposedAffineApply`, without composing with the applies that make them)
    fn add_apply(&mut self, a: ValueId, b: ValueId) -> ValueId {
        if let (Some(x), Some(y)) = (self.const_index(a), self.const_index(b)) {
            return self.cidx(x + y);
        }
        let map = Attribute::from(&AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0).add(AffineExpr::Dim(1))] });
        self.rw.put(affine::Apply { map }, affine::Apply::state(affine::ApplyParts { map_operands: vec![a, b], operands_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    }

    fn label(&mut self, op: OpId) {
        self.rw.modify(op, |s| s.attrs_mut(op).push(NamedAttr { name: Str::Borrowed(LABEL), value: None }));
    }

    #[allow(clippy::too_many_arguments)]
    fn xfer_read(&mut self, vt: Type<'a>, base: ValueId, indices: &[ValueId], map: &AffineMap, padding: ValueId, mask: Option<ValueId>, in_bounds: &[bool]) -> OpId {
        let (base_ty, padding_ty) = (self.ty(base), self.ty(padding));
        let mask: Vec<ValueId> = mask.into_iter().collect();
        let mask_ty = mask.iter().map(|m| self.ty(*m)).collect();
        let parts = vector::TransferReadOpParts { base, indices: indices.to_vec(), padding, mask, base_ty, indices_ty: Type::Index, padding_ty, mask_ty, vector: vt };
        self.rw.create(vector::TransferReadOp { permutation_map: Attribute::from(map), in_bounds: bools(in_bounds) }, vector::TransferReadOp::state(parts, Vec::new(), None))
    }

    #[allow(clippy::too_many_arguments)]
    fn xfer_write(&mut self, ty: Option<Type<'a>>, value: ValueId, base: ValueId, indices: &[ValueId], map: &AffineMap, mask: Option<ValueId>, in_bounds: &[bool]) -> OpId {
        let (value_to_store_ty, base_ty) = (self.ty(value), self.ty(base));
        let mask: Vec<ValueId> = mask.into_iter().collect();
        let mask_ty = mask.iter().map(|m| self.ty(*m)).collect();
        let parts = vector::TransferWriteOpParts { value_to_store: value, base, indices: indices.to_vec(), mask, value_to_store_ty, base_ty, indices_ty: Type::Index, mask_ty, result: ty.into_iter().collect() };
        self.rw.create(vector::TransferWriteOp { permutation_map: Attribute::from(map), in_bounds: bools(in_bounds) }, vector::TransferWriteOp::state(parts, Vec::new(), None))
    }

    fn set_mask(&mut self, op: OpId, m: ValueId) {
        // the mask, the fourth group of either transfer op
        self.rw.modify(op, |s| s.set_operand_group(op, 3, &[m]));
    }

    fn mload(&mut self, buf: ValueId, indices: &[ValueId]) -> ValueId {
        let memref_ty = self.ty(buf);
        let result = elem(&memref_ty).clone();
        self.rw.put(memref::LoadOp::default(), memref::LoadOp::state(memref::LoadOpParts { memref: buf, indices: indices.to_vec(), memref_ty, indices_ty: Type::Index, result }, Vec::new(), None))
    }

    fn mstore(&mut self, v: ValueId, buf: ValueId, indices: &[ValueId]) {
        let (value_ty, memref_ty) = (self.ty(v), self.ty(buf));
        self.rw.create(memref::StoreOp::default(), memref::StoreOp::state(memref::StoreOpParts { value: v, memref: buf, indices: indices.to_vec(), value_ty, memref_ty, indices_ty: Type::Index }, Vec::new(), None));
    }

    fn broadcast(&mut self, vector: Type<'a>, v: ValueId) -> ValueId {
        let source_ty = self.ty(v);
        self.rw.put(vector::BroadcastOp::default(), vector::BroadcastOp::state(vector::BroadcastOpParts { source: v, source_ty, vector }, Vec::new(), None))
    }

    fn mixed_extract(&mut self, v: ValueId, pos: &[Ofr]) -> ValueId {
        let source_ty = self.ty(v);
        let (s, sc) = vshape(&source_ty).unwrap_or_default();
        let result = if s.len() <= pos.len() { elem(&source_ty).clone() } else { Type::vector(&s[pos.len()..], &sc[pos.len()..], elem(&source_ty).clone()) };
        let (st, dy) = split(pos);
        let parts = vector::ExtractOpParts { source: v, dynamic_position: dy, source_ty, dynamic_position_ty: Type::Index, result };
        self.rw.put(vector::ExtractOp { static_position: Attribute::dense_i64(&st) }, vector::ExtractOp::state(parts, Vec::new(), None))
    }

    fn extract_dyn(&mut self, v: ValueId, i: ValueId) -> ValueId {
        self.mixed_extract(v, &[Ofr::V(i)])
    }

    fn vextract(&mut self, v: ValueId, pos: &[i64]) -> ValueId {
        let p: Vec<Ofr> = pos.iter().map(|c| Ofr::C(*c)).collect();
        self.mixed_extract(v, &p)
    }

    fn mixed_insert(&mut self, v: ValueId, dest: ValueId, pos: &[Ofr]) -> ValueId {
        let (value_to_store_ty, result) = (self.ty(v), self.ty(dest));
        let (st, dy) = split(pos);
        let parts = vector::InsertOpParts { value_to_store: v, dest, dynamic_position: dy, value_to_store_ty, dynamic_position_ty: Type::Index, result };
        self.rw.put(vector::InsertOp { static_position: Attribute::dense_i64(&st) }, vector::InsertOp::state(parts, Vec::new(), None))
    }

    fn print(&mut self, v: Option<ValueId>, punct: &str) -> OpId {
        let source: Vec<ValueId> = v.into_iter().collect();
        let source_ty = source.iter().map(|s| self.ty(*s)).collect();
        let p = vector::PrintOp { punctuation: Some(Attribute::dialect_with("vector.punctuation", punct)), ..Default::default() };
        self.rw.create(p, vector::PrintOp::state(vector::PrintOpParts { source, source_ty }, Vec::new(), None))
    }

    fn vscale(&mut self) -> ValueId {
        self.rw.put(vector::VectorScaleOp::default(), vector::VectorScaleOp::state(vector::VectorScaleOpParts { res: Type::Index }, Vec::new(), None))
    }

    fn arith2(&mut self, k: u8, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        match k {
            b'+' => self.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            b'-' => self.rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            b'*' => self.rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            _ => self.rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
        }
    }

    fn cmpi(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let mut c = arith::CmpI::default();
        // the predicate's enum is not exported: set as the property it reads from
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        let ty = self.ty(a);
        self.rw.put(c, arith::CmpI::state(arith::CmpIParts { lhs: a, rhs: b, ty, result: Type::int(1) }, Vec::new(), None))
    }

    fn region(&mut self, anchor: OpId) -> mlircontext::RegionId {
        self.rw.modify(anchor, |s| s.create_region())
    }

    fn scf_yield(&mut self, vals: &[ValueId]) {
        let results_ty = vals.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vals.to_vec(), results_ty }, Vec::new(), None));
    }

    /// `scf.for lb to ub step step iter_args(inits)`, its body what `body` builds of the
    /// induction variable and the iteration arguments (it gives what is yielded)
    fn build_for(&mut self, anchor: OpId, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId], body: impl FnOnce(&mut Self, ValueId, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let results: Vec<Type<'a>> = inits.iter().map(|v| self.ty(*v)).collect();
        let region = self.region(anchor);
        let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: inits.to_vec(), region, lower_bound_ty: Type::Index, results: results.clone() };
        let op = self.rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
        let r = self.ssa().regions(op)[0];
        let mut args = vec![Type::Index];
        args.extend(results);
        let blk = self.rw.create_block(r, &args);
        let saved = self.rw.insertion();
        self.rw.set_end(blk);
        let a: Vec<ValueId> = self.ssa().args(blk).to_vec();
        let y = body(self, a[0], &a[1..]);
        self.scf_yield(&y);
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        op
    }

    /// `scf.if %c -> (types)`, its branches what `then` and `other` build (`other` none: no
    /// else region, no results)
    fn build_if(&mut self, anchor: OpId, c: ValueId, types: &[Type<'a>], then: impl FnOnce(&mut Self) -> Option<ValueId>, other: Option<impl FnOnce(&mut Self) -> Option<ValueId>>) -> OpId {
        let (then_region, else_region) = (self.region(anchor), self.region(anchor));
        let parts = scf::IfParts { condition: c, then_region, else_region, condition_ty: Type::int(1), results: types.to_vec() };
        let op = self.rw.create(scf::If::default(), scf::If::state(parts, Vec::new(), None));
        let rs: Vec<_> = self.ssa().regions(op).to_vec();
        let saved = self.rw.insertion();
        let tb = self.rw.create_block(rs[0], &[]);
        self.rw.set_end(tb);
        let v = then(self);
        self.scf_yield(&v.into_iter().collect::<Vec<_>>());
        if let Some(other) = other {
            let eb = self.rw.create_block(rs[1], &[]);
            self.rw.set_end(eb);
            let v = other(self);
            self.scf_yield(&v.into_iter().collect::<Vec<_>>());
        }
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        op
    }

    fn dim_of(&mut self, v: ValueId, d: usize) -> ValueId {
        let i = self.cidx(d as i64);
        let source_ty = self.ty(v);
        if matches!(&source_ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor) {
            self.rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: v, index: i, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
        } else {
            self.rw.put(memref::DimOp::default(), memref::DimOp::state(memref::DimOpParts { source: v, index: i, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
        }
    }

    fn xfer_indices(&mut self, x: &Xfer<'a>, iv: ValueId) -> Vec<ValueId> {
        let mut idx = x.indices.clone();
        if let Some(d) = x.unpacked_dim() {
            idx[d] = self.add_apply(x.indices[d], iv);
        }
        idx
    }

    /// What `inside` builds where `iv` is in bounds of the transfer's dim `dim` and its 1-d
    /// mask, else what `outside` builds (`generateInBoundsCheck`)
    fn in_bounds_check(&mut self, anchor: OpId, x: &Xfer<'a>, iv: ValueId, dim: Option<usize>, types: &[Type<'a>], inside: impl FnOnce(&mut Self) -> Option<ValueId>, outside: impl FnOnce(&mut Self) -> Option<ValueId>) -> Option<ValueId> {
        let mut cond = None;
        if let (false, Some(d)) = (x.in_bounds0(), dim) {
            let size = self.dim_of(x.base, d);
            let idx = self.add_apply(x.indices[d], iv);
            cond = Some(self.cmpi(SGT, size, idx));
        }
        if let Some(m) = x.mask.filter(|_| x.mask_rank(self.ssa()) == 1 && !x.broadcast0()) {
            let mc = self.extract_dyn(m, iv);
            cond = Some(match cond {
                Some(c) => self.arith2(b'&', c, mc),
                None => mc,
            });
        }
        let Some(c) = cond else { return inside(self) };
        let i = self.build_if(anchor, c, types, inside, Some(outside));
        self.ssa().results(i).first().copied()
    }

    /// The buffers of a prepared transfer: its vector's (and its mask's), allocated at the start
    /// of the nearest allocation scope
    fn alloc_buffers(&mut self, op: OpId, x: &Xfer<'a>) -> Option<(ValueId, Option<ValueId>)> {
        let ssa = self.ssa();
        let mut scope = ssa.parent_op(op);
        while let Some(s) = scope.filter(|s| !ssa.spec(*s).traits.set.automatic_allocation_scope) {
            scope = ssa.parent_op(s);
        }
        let block = *ssa.regions(scope?).first().and_then(|r| ssa.blocks(*r).first())?;
        let saved = self.rw.insertion();
        self.rw.set_start(block);
        let memref = |t: &Type<'a>| Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: t.clone().into(), extras: Vec::new() }));
        let alloca = |b: &mut Self, t: Type<'a>| b.rw.put(memref::AllocaOp::default(), memref::AllocaOp::state(memref::AllocaOpParts { dynamic_sizes: Vec::new(), symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: t }, Vec::new(), None));
        let data = alloca(self, memref(&x.vt));
        let mut mask = None;
        if let Some(m) = x.mask {
            let mt = self.ty(m);
            let buf = alloca(self, memref(&mt));
            self.rw.set_before(op);
            self.mstore(m, buf, &[]);
            mask = Some(self.mload(buf, &[]));
        }
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        Some((data, mask))
    }

    /// The mask of the transfer `new` made of the mask of `x` at `i` (`maybeAssignMask`)
    fn maybe_assign_mask(&mut self, x: &Xfer<'a>, new: OpId, i: i64) {
        let Some(m) = x.mask else { return };
        let mask = if x.broadcast0() {
            m
        } else if x.mask_rank(self.ssa()) > 1 {
            let saved = self.rw.insertion();
            self.rw.set_before(new);
            let e = self.vextract(m, &[i]);
            if let Some(at) = saved {
                self.rw.set_insertion(at);
            }
            e
        } else {
            return;
        };
        self.set_mask(new, mask);
    }

    /// Whether `op` is in a `vector.mask`
    fn in_mask(&self, op: OpId) -> bool {
        self.ssa().parent_op(op).is_some_and(|p| self.ssa().is::<vector::MaskOp<'a>>(p))
    }
}

/// Whether a transfer is one to prepare (`checkPrepareXferOp`)
fn check_prepare<'a, O: VectorScfRegistry<'a>, const RANK: usize, const TENSORS: bool>(ssa: &SSA<'a, O>, op: OpId, x: &Xfer<'a>) -> bool {
    !has_label(ssa, op) && x.rank() > RANK && !x.scalable0() && (!x.tensor || TENSORS) && *elem(&x.vt) == x.shaped_elem(ssa)
}

/// `TransferOpConversion`: a prepared transfer (its vector through a buffer) a loop over its
/// first dim of transfers of one rank less
fn transfer_op_conversion<'a, O: VectorScfRegistry<'a>, const RANK: usize>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    if !has_label(ssa, op) {
        return false;
    }
    let Some(x) = Xfer::of(ssa, op) else { return false };
    let (buffer, buf_indices, store) = if x.read {
        let r = ssa.result(op, 0);
        let Some(u) = ssa.uses(r).first() else { return false };
        let s = u.op;
        if !ssa.is::<memref::StoreOp<'a>>(s) {
            return false;
        }
        (ssa.operand(s, 1), ssa.operands(s)[2..].to_vec(), Some(s))
    } else {
        let Some(l) = ssa.defining_op(x.value).filter(|d| ssa.is::<memref::LoadOp<'a>>(*d)) else { return false };
        (ssa.operand(l, 0), ssa.operands(l)[1..].to_vec(), None)
    };
    let Some(casted_ty) = unpack_one_dim(ssa.value_type(buffer)) else { return false };
    let mask_buffer = x.mask.and_then(|m| ssa.defining_op(m).filter(|d| ssa.is::<memref::LoadOp<'a>>(*d))).map(|l| ssa.operand(l, 0));
    let mask_rank = x.mask_rank(ssa);
    b.rw.set_before(op);
    let cast = |b: &mut B<'_, '_, 'a, O>, m: ValueId, result: Type<'a>| {
        let memref_ty = b.ty(m);
        b.rw.put(vector::TypeCastOp::default(), vector::TypeCastOp::state(vector::TypeCastOpParts { memref: m, memref_ty, result }, Vec::new(), None))
    };
    let casted = cast(b, buffer, casted_ty.clone());
    let mut casted_mask = None;
    if let Some(mb) = mask_buffer {
        casted_mask = Some(if x.broadcast0() || mask_rank == 1 {
            mb
        } else {
            let Some(t) = unpack_one_dim(&b.ty(mb)) else { return false };
            cast(b, mb, t)
        });
    }
    let n = casted_ty.shape().and_then(|d| d.last()).map_or(0, |d| if let Dim::Static(n) = d { *n } else { 0 });
    let lb = b.cidx(0);
    let ub = b.cidx(n);
    let step = b.cidx(1);
    let inits: Vec<ValueId> = if !x.read && x.tensor { vec![x.base] } else { Vec::new() };
    let in_bounds_rest = x.in_bounds.get(1..).unwrap_or(&[]).to_vec();
    let unpacked = x.unpacked_map();
    let elem_vt = elem(&casted_ty).clone();
    let for_op = b.build_for(op, lb, ub, step, &inits, |b, iv, state| {
        let state_ty: Vec<Type<'a>> = state.iter().map(|s| b.ty(*s)).collect();
        let state = state.to_vec();
        let inside = |b: &mut B<'_, '_, 'a, O>| -> Option<ValueId> {
            let mut bi = buf_indices.clone();
            bi.push(iv);
            let xi = b.xfer_indices(&x, iv);
            let new = if x.read {
                let n = b.xfer_read(elem_vt.clone(), x.base, &xi, &unpacked, x.value, None, &in_bounds_rest);
                if vshape(&elem_vt).map_or(0, |s| s.0.len()) > RANK {
                    b.label(n);
                }
                let v = b.ssa().result(n, 0);
                b.mstore(v, casted, &bi);
                n
            } else {
                let v = b.mload(casted, &bi);
                let src = state.first().copied().unwrap_or(x.base);
                let ty = x.tensor.then(|| b.ty(x.base));
                let n = b.xfer_write(ty, v, src, &xi, &unpacked, None, &in_bounds_rest);
                if vshape(&elem_vt).map_or(0, |s| s.0.len()) > RANK {
                    b.label(n);
                }
                n
            };
            if let (Some(cm), Some(mb)) = (casted_mask, mask_buffer)
                && (x.broadcast0() || mask_rank > 1)
            {
                let saved = b.rw.insertion();
                b.rw.set_before(new);
                let ssa = b.ssa();
                let mut li: Vec<ValueId> = ssa.uses(mb).iter().find(|u| ssa.is::<memref::LoadOp<'a>>(u.op)).map(|u| ssa.operands(u.op)[1..].to_vec()).unwrap_or_default();
                if !x.broadcast0() {
                    li.push(iv);
                }
                let m = b.mload(cm, &li);
                if let Some(at) = saved {
                    b.rw.set_insertion(at);
                }
                b.set_mask(new, m);
            }
            (!state.is_empty()).then(|| b.ssa().result(new, 0))
        };
        let outside = |b: &mut B<'_, '_, 'a, O>| -> Option<ValueId> {
            if x.read {
                let mut bi = buf_indices.clone();
                bi.push(iv);
                let v = b.broadcast(elem_vt.clone(), x.value);
                b.mstore(v, casted, &bi);
                None
            } else if x.tensor {
                Some(state[0])
            } else {
                None
            }
        };
        let r = b.in_bounds_check(op, &x, iv, x.unpacked_dim(), &state_ty, inside, outside);
        if state.is_empty() { Vec::new() } else { r.into_iter().collect() }
    });
    match store {
        Some(s) => {
            b.rw.erase_op(s);
            b.rw.erase_op(op);
        }
        None if x.tensor => {
            let r = b.ssa().result(for_op, 0);
            b.rw.replace_op(op, &[r]);
        }
        None => b.rw.erase_op(op),
    }
    true
}

/// The position of an extract (`lead` its operands before the dynamic position) as constants or
/// values
fn mixed_position<'a, O: VectorScfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, lead: usize) -> Vec<Ofr> {
    let statics = ssa.get::<vector::ExtractOp<'a>>(op).map(|e| e.static_position.clone()).or_else(|| ssa.get::<vector::InsertOp<'a>>(op).map(|i| i.static_position.clone()));
    let mut dy = ssa.operands(op)[lead..].iter();
    statics.and_then(|a| a.dense_values()).unwrap_or_default().into_iter().map(|s| if s == Dim::DYNAMIC { dy.next().map_or(Ofr::C(0), |v| Ofr::V(*v)) } else { Ofr::C(s) }).collect()
}

/// `vector.print` of a vector a loop nest printing its elements (`DecomposePrintOpConversion`)
fn decompose_print<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    let Some(&src) = ssa.operands(op).first() else { return false };
    let Some((shape0, scal)) = vshape(ssa.value_type(src)) else { return false };
    if shape0.len() > 1 && scal.iter().any(|s| *s) {
        return false;
    }
    let punct = match ssa.get::<vector::PrintOp<'a>>(op).and_then(|p| p.punctuation.clone()) {
        Some(Attribute::Extended { ext, .. }) => String::from(ext.inner().unwrap_or("newline")),
        _ => String::from("newline"),
    };
    let mut vt = ssa.value_type(src).clone();
    let mut value = src;
    b.rw.set_before(op);
    let bitcast = |b: &mut B<'_, '_, 'a, O>, v: ValueId, result: Type<'a>| {
        let source_ty = b.ty(v);
        b.rw.put(vector::BitCastOp::default(), vector::BitCastOp::state(vector::BitCastOpParts { source: v, source_ty, result }, Vec::new(), None))
    };
    if let Type::Integer { signedness, width } = elem(&vt).clone() {
        let legal = (width.max(8) - 1).next_power_of_two().max(8);
        let legal = if legal == width.max(8) - 1 { legal * 2 } else { legal };
        let with = |w: u32, sg: mlircontext::Signedness| Type::vector(&shape0, &scal, Type::Integer { signedness: sg, width: w });
        let (ss, st, tt) = (with(width, mlircontext::Signedness::Signless), with(legal, mlircontext::Signedness::Signless), with(legal, signedness));
        value = bitcast(b, value, ss);
        if b.ty(value) != st {
            let in_ty = b.ty(value);
            value = if width == 1 || signedness == mlircontext::Signedness::Unsigned {
                b.rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input: value, in_ty, out: st }, Vec::new(), None))
            } else {
                b.rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: value, in_ty, out: st }, Vec::new(), None))
            };
        }
        value = bitcast(b, value, tt.clone());
        vt = tt;
    }
    let shape = if shape0.is_empty() { vec![1] } else { shape0.clone() };
    if shape0.len() != 1 {
        let flat = Type::vector(&[shape.iter().product()], &[], elem(&vt).clone());
        let source_ty = b.ty(value);
        value = b.rw.put(vector::ShapeCastOp::default(), vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: value, source_ty, result: flat }, Vec::new(), None));
    }
    let mut first_close = None;
    let mut ivs = Vec::new();
    for (d, n) in shape.iter().enumerate() {
        let lb = b.cidx(0);
        let mut ub = b.cidx(*n);
        let step = b.cidx(1);
        if scal.get(d) == Some(&true) {
            let vs = b.vscale();
            ub = b.arith2(b'*', ub, vs);
        }
        let last = b.arith2(b'-', ub, step);
        b.print(None, "open");
        let lp = b.build_for(op, lb, ub, step, &[], |_, _, _| Vec::new());
        let close = b.print(None, "close");
        let blk = b.ssa().regions(lp).first().and_then(|r| b.ssa().blocks(*r).first()).copied();
        let Some(blk) = blk else { return false };
        if first_close.is_none() {
            first_close = Some(close);
        }
        let iv = b.ssa().args(blk)[0];
        ivs.push(iv);
        b.rw.set_start(blk);
        let not_last = b.cmpi(ULT, iv, last);
        b.build_if(op, not_last, &[], |b| {
            b.print(None, "comma");
            None
        }, None::<fn(&mut B<'_, '_, 'a, O>) -> Option<ValueId>>);
        // (upstream: what comes next goes first in the loop's body, before the comma)
        b.rw.set_start(blk);
    }
    let mut flat: Option<ValueId> = None;
    let mut stride = 1i64;
    for d in (0..shape.len()).rev() {
        let s = b.cidx(stride);
        let idx = b.arith2(b'*', s, ivs[d]);
        flat = Some(match flat {
            Some(f) => b.arith2(b'+', f, idx),
            None => idx,
        });
        stride *= shape[d];
    }
    let Some(flat) = flat else { return false };
    let e = b.extract_dyn(value, flat);
    b.print(Some(e), "no_punctuation");
    if let Some(c) = first_close {
        b.rw.set_after(c);
    }
    b.print(None, &punct);
    b.rw.erase_op(op);
    true
}

/// `ScalableTransposeTransferWriteConversion`: a write of a transposed `[n]xm` vector a loop
/// over the scalable dim writing one slice of m elements each time
fn scalable_transpose_write<'a, O: VectorScfRegistry<'a>, const TENSORS: bool>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    let Some(x) = Xfer::of(ssa, op) else { return false };
    if x.tensor && !TENSORS {
        return false;
    }
    let Some((shape, sc)) = vshape(&x.vt) else { return false };
    if sc != [true, false] || !x.map.is_identity() || !x.in_bounds0() {
        return false;
    }
    let transposed = ssa.defining_op(x.value).filter(|t| ssa.get::<vector::TransposeOp<'a>>(*t).is_some_and(|t| t.permutation.dense_values().as_deref() == Some(&[1, 0][..])));
    let Some(t) = transposed else { return false };
    let src = ssa.operand(t, 0);
    let mask_dims: Option<Vec<Ofr>> = match x.mask {
        None => Some(Vec::new()),
        Some(m) => match ssa.defining_op(m) {
            Some(d) if ssa.is::<vector::CreateMaskOp<'a>>(d) => Some(ssa.operands(d).iter().map(|v| Ofr::V(*v)).collect()),
            Some(d) if ssa.is::<vector::ConstantMaskOp<'a>>(d) => {
                let dims = ssa.get::<vector::ConstantMaskOp<'a>>(d).and_then(|c| c.mask_dim_sizes.dense_values()).unwrap_or_default();
                let msc = vshape(ssa.value_type(m)).map(|s| s.1).unwrap_or_default();
                // a scalable dim's constant `n` kept as `-n - 1`: `n * vscale` once the vscale is made
                Some(dims.iter().zip(msc.iter().chain(core::iter::repeat(&false))).map(|(n, s)| if *s { Ofr::C(-*n - 1) } else { Ofr::C(*n) }).collect())
            }
            _ => None,
        },
    };
    let Some(mask_dims) = mask_dims else { return false };
    b.rw.set_before(op);
    let mut vscale: Option<ValueId> = None;
    let mut vs_mul = |b: &mut B<'_, '_, 'a, O>, n: i64| -> ValueId {
        let v = match vscale {
            Some(v) => v,
            None => {
                let v = b.vscale();
                vscale = Some(v);
                v
            }
        };
        let c = b.cidx(n);
        b.arith2(b'*', v, c)
    };
    let mask_dims: Vec<Ofr> = mask_dims.into_iter().map(|d| if let Ofr::C(c) = d && c < 0 { Ofr::V(vs_mul(b, -c - 1)) } else { d }).collect();
    let slices: Vec<ValueId> = (0..shape[1]).map(|i| b.vextract(src, &[i])).collect();
    let lb = b.cidx(0);
    let ub = match mask_dims.first() {
        None => vs_mul(b, shape[0]),
        Some(Ofr::V(v)) => *v,
        Some(Ofr::C(c)) => b.cidx(*c),
    };
    let step = b.cidx(1);
    let slice_ty = Type::vector(&shape[1..], &sc[1..], elem(&x.vt).clone());
    let mut slice_mask = None;
    if !mask_dims.is_empty() {
        let vals: Vec<ValueId> = mask_dims[1..].iter().map(|d| match d {
            Ofr::V(v) => *v,
            Ofr::C(c) => b.cidx(*c),
        }).collect();
        let result = Type::vector(&shape[1..], &sc[1..], Type::int(1));
        slice_mask = Some(b.rw.put(vector::CreateMaskOp::default(), vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: vals, mask_dim_sizes_ty: Type::Index, result }, Vec::new(), None)));
    }
    let inits: Vec<ValueId> = if x.tensor { vec![x.base] } else { Vec::new() };
    let in_bounds_rest = x.in_bounds.get(1..).unwrap_or(&[]).to_vec();
    let rank = b.ty(x.base).shape().map_or(0, <[Dim]>::len) as u32;
    let map = AffineMap { dims: rank, syms: 0, results: vec![AffineExpr::Dim(rank.saturating_sub(1))] };
    let f = b.build_for(op, lb, ub, step, &inits, |b, iv, args| {
        let xi = b.xfer_indices(&x, iv);
        let els: Vec<ValueId> = slices.iter().map(|s| b.extract_dyn(*s, iv)).collect();
        let elements_ty = els.iter().map(|v| b.ty(*v)).collect();
        let sv = b.rw.put(vector::FromElementsOp::default(), vector::FromElementsOp::state(vector::FromElementsOpParts { elements: els, elements_ty, dest: slice_ty.clone() }, Vec::new(), None));
        let dest = args.first().copied().unwrap_or(x.base);
        let ty = x.tensor.then(|| b.ty(dest));
        let w = b.xfer_write(ty, sv, dest, &xi, &map, slice_mask, &in_bounds_rest);
        if args.is_empty() { Vec::new() } else { vec![b.ssa().result(w, 0)] }
    });
    if x.tensor {
        let r = b.ssa().result(f, 0);
        b.rw.replace_op(op, &[r]);
    } else {
        b.rw.erase_op(op);
    }
    true
}

/// `TransferOp1dConversion`: a 1-d transfer of a memref not of unit stride (or not minor
/// identity) a loop of scalar loads or stores
fn transfer_1d<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    let Some(x) = Xfer::of(ssa, op) else { return false };
    if x.map.results.is_empty() || x.rank() != 1 {
        return false;
    }
    let Type::Shaped(mt) = ssa.value_type(x.base) else { return false };
    if mt.kind != ShapedKind::MemRef {
        return false;
    }
    let unit = mt.strides_and_offset().is_some_and(|(s, _)| s.last().is_none_or(|l| *l == 1));
    if minor_identity(&x.map) && unit {
        return false;
    }
    let Some((shape, sc)) = vshape(&x.vt) else { return false };
    b.rw.set_before(op);
    let lb = b.cidx(0);
    let mut ub = b.cidx(shape[0]);
    if sc[0] {
        let vs = b.vscale();
        ub = b.arith2(b'*', ub, vs);
    }
    let step = b.cidx(1);
    let inits: Vec<ValueId> = if x.read { vec![b.broadcast(x.vt.clone(), x.value)] } else { Vec::new() };
    let vt = x.vt.clone();
    let f = b.build_for(op, lb, ub, step, &inits, |b, iv, state| {
        let mut idx = x.indices.clone();
        if let Some(d) = x.unpacked_dim() {
            idx[d] = b.add_apply(x.indices[d], iv);
        }
        if x.read {
            let cur = state[0];
            let next = b.in_bounds_check(op, &x, iv, x.unpacked_dim(), core::slice::from_ref(&vt), |b| {
                let v = b.mload(x.base, &idx);
                Some(b.mixed_insert(v, cur, &[Ofr::V(iv)]))
            }, |_| Some(cur));
            next.into_iter().collect()
        } else {
            b.in_bounds_check(op, &x, iv, x.unpacked_dim(), &[], |b| {
                let v = b.extract_dyn(x.value, iv);
                b.mstore(v, x.base, &idx);
                None
            }, |_| None);
            Vec::new()
        }
    });
    let results: Vec<ValueId> = b.ssa().results(f).to_vec();
    b.rw.replace_op(op, &results);
    true
}

/// `PrepareTransferReadConversion`: a read of rank above the target through a buffer
fn prepare_read<'a, O: VectorScfRegistry<'a>, const RANK: usize, const TENSORS: bool>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if !check_prepare::<O, RANK, TENSORS>(b.ssa(), op, &x) {
        return false;
    }
    b.rw.set_before(op);
    let Some((data, mask)) = b.alloc_buffers(op, &x) else { return false };
    let mut map = Mapping::default();
    let new = b.rw.clone_op(op, &mut map);
    b.label(new);
    if let Some(m) = mask {
        b.set_mask(new, m);
    }
    let v = b.ssa().result(new, 0);
    b.mstore(v, data, &[]);
    let l = b.mload(data, &[]);
    b.rw.replace_op(op, &[l]);
    true
}

/// `PrepareTransferWriteConversion`: a write of rank above the target from a buffer
fn prepare_write<'a, O: VectorScfRegistry<'a>, const RANK: usize, const TENSORS: bool>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if !check_prepare::<O, RANK, TENSORS>(b.ssa(), op, &x) {
        return false;
    }
    b.rw.set_before(op);
    let Some((data, mask)) = b.alloc_buffers(op, &x) else { return false };
    b.mstore(x.value, data, &[]);
    let l = b.mload(data, &[]);
    b.rw.set_operand(op, 0, l);
    b.label(op);
    if let Some(m) = mask {
        b.set_mask(op, m);
    }
    true
}

/// `UnrollTransferReadConversion`: a read of rank above the target one read per element of its
/// first dim, inserted
fn unroll_read<'a, O: VectorScfRegistry<'a>, const RANK: usize, const TENSORS: bool>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    let Some(x) = Xfer::of(ssa, op) else { return false };
    if x.rank() <= RANK || (x.tensor && !TENSORS) || *elem(&x.vt) != x.shaped_elem(ssa) || x.scalable0() {
        return false;
    }
    let r = ssa.result(op, 0);
    let insert = match ssa.uses(r) {
        [u] if ssa.is::<vector::InsertOp<'a>>(u.op) => Some(u.op),
        _ => None,
    };
    let prefix = insert.map(|i| mixed_position(ssa, i, 2)).unwrap_or_default();
    b.rw.set_before(op);
    let mut vec = match insert {
        Some(i) => b.ssa().operand(i, 1),
        None => b.broadcast(x.vt.clone(), x.value),
    };
    let vec_ty = b.ty(vec);
    let new_vt = drop_dim0(&x.vt);
    let dim = vshape(&x.vt).map_or(0, |s| s.0[0]);
    let in_bounds_rest = x.in_bounds.get(1..).unwrap_or(&[]).to_vec();
    let map = x.unpacked_map();
    for i in 0..dim {
        let iv = b.cidx(i);
        let cur = vec;
        let next = b.in_bounds_check(op, &x, iv, x.unpacked_dim(), core::slice::from_ref(&vec_ty), |b| {
            let xi = b.xfer_indices(&x, iv);
            let mut pos = prefix.clone();
            pos.push(Ofr::C(i));
            let n = b.xfer_read(new_vt.clone(), x.base, &xi, &map, x.value, None, &in_bounds_rest);
            b.maybe_assign_mask(&x, n, i);
            let mut v = b.ssa().result(n, 0);
            if vshape(&new_vt).is_some_and(|s| s.0.is_empty()) {
                v = b.vextract(v, &[]);
            }
            Some(b.mixed_insert(v, cur, &pos))
        }, |_| Some(cur));
        let Some(next) = next else { return false };
        vec = next;
    }
    match insert {
        Some(ins) => {
            b.rw.replace_op(ins, &[vec]);
            b.rw.erase_op(op);
        }
        None => b.rw.replace_op(op, &[vec]),
    }
    true
}

/// `UnrollTransferWriteConversion`: a write of rank above the target one write per element of
/// its first dim
fn unroll_write<'a, O: VectorScfRegistry<'a>, const RANK: usize, const TENSORS: bool>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    let Some(x) = Xfer::of(ssa, op) else { return false };
    if x.rank() <= RANK || (x.tensor && !TENSORS) || *elem(&x.vt) != x.shaped_elem(ssa) {
        return false;
    }
    let extract = ssa.defining_op(x.value).filter(|d| ssa.is::<vector::ExtractOp<'a>>(*d));
    let vec = extract.map_or(x.value, |e| ssa.operand(e, 0));
    if x.scalable0() {
        return false;
    }
    let prefix = extract.map(|e| mixed_position(ssa, e, 1)).unwrap_or_default();
    let dim = vshape(&x.vt).map_or(0, |s| s.0[0]);
    let mut source = x.base;
    let source_ty = x.tensor.then(|| ssa.value_type(x.base).clone());
    let types: Vec<Type<'a>> = source_ty.iter().cloned().collect();
    let rank1 = x.rank() == 1;
    let in_bounds_rest = x.in_bounds.get(1..).unwrap_or(&[]).to_vec();
    let map = x.unpacked_map();
    b.rw.set_before(op);
    for i in 0..dim {
        let iv = b.cidx(i);
        let src = source;
        let updated = b.in_bounds_check(op, &x, iv, x.unpacked_dim(), &types, |b| {
            let xi = b.xfer_indices(&x, iv);
            let mut pos = prefix.clone();
            pos.push(Ofr::C(i));
            let e = b.mixed_extract(vec, &pos);
            let xv = if rank1 {
                let t = b.ty(e);
                b.broadcast(Type::vector(&[], &[], t), e)
            } else {
                e
            };
            let n = b.xfer_write(source_ty.clone(), xv, src, &xi, &map, None, &in_bounds_rest);
            b.maybe_assign_mask(&x, n, i);
            x.tensor.then(|| b.ssa().result(n, 0))
        }, |_| x.tensor.then_some(src));
        if x.tensor {
            let Some(u) = updated else { return false };
            source = u;
        }
    }
    if x.tensor {
        b.rw.replace_op(op, &[source]);
    } else {
        b.rw.erase_op(op);
    }
    true
}

fn transpose<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, v: ValueId, perm: &[i64], result: Type<'a>) -> ValueId {
    let vector_ty = b.ty(v);
    b.rw.put(vector::TransposeOp { permutation: Attribute::dense_i64(perm) }, vector::TransposeOp::state(vector::TransposeOpParts { vector: v, vector_ty, result }, Vec::new(), None))
}

/// The write `op` replaced by `w` (its result where on a tensor)
fn replace_write<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId, x: &Xfer<'a>, w: OpId) {
    if x.tensor {
        let r = b.ssa().result(w, 0);
        b.rw.replace_op(op, &[r]);
    } else {
        b.rw.erase_op(op);
    }
}

/// `TransferReadPermutationLowering`: a read of a permuted minor identity map a read of the minor
/// identity, transposed
fn read_permutation<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if x.map.results.is_empty() || b.in_mask(op) {
        return false;
    }
    let Some(perm) = permutation_of_minor_identity(&x.map) else { return false };
    let pm = AffineMap { dims: perm.iter().max().map_or(0, |m| *m as u32 + 1), syms: 0, results: perm.iter().map(|p| AffineExpr::Dim(*p as u32)).collect() };
    if pm.is_identity() {
        return false;
    }
    let Some(inv) = inverse_permutation(&pm) else { return false };
    let new_map = inv.compose(&x.map);
    let Some((shape, sc)) = vshape(&x.vt) else { return false };
    let (mut ns, mut nsc, mut nib) = (vec![0; shape.len()], vec![false; shape.len()], vec![false; perm.len()]);
    for (i, p) in perm.iter().enumerate() {
        ns[*p] = shape[i];
        nsc[*p] = sc[i];
        nib[*p] = x.in_bounds.get(i).copied().unwrap_or(false);
    }
    let nt = Type::vector(&ns, &nsc, elem(&x.vt).clone());
    b.rw.set_before(op);
    let n = b.xfer_read(nt, x.base, &x.indices, &new_map, x.value, x.mask, &nib);
    let v = b.ssa().result(n, 0);
    let perm64: Vec<i64> = perm.iter().map(|p| *p as i64).collect();
    let t = transpose(b, v, &perm64, x.vt.clone());
    b.rw.replace_op(op, &[t]);
    true
}

/// `TransferWritePermutationLowering`: a write of a permuted minor identity map a transpose and
/// a write of the minor identity
fn write_permutation<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if x.map.results.is_empty() || b.in_mask(op) || minor_identity(&x.map) {
        return false;
    }
    let Some(perm) = permutation_of_minor_identity(&x.map) else { return false };
    let used: Vec<u32> = (0..x.map.dims).filter(|d| x.map.uses_dim(*d)).collect();
    let mut comp_results = Vec::new();
    for r in &x.map.results {
        comp_results.push(match r {
            AffineExpr::Dim(d) => match used.iter().position(|u| u == d) {
                Some(k) => AffineExpr::Dim(k as u32),
                None => return false,
            },
            r => r.clone(),
        });
    }
    let comp = AffineMap { dims: used.len() as u32, syms: 0, results: comp_results };
    let Some(inv) = inverse_permutation(&comp) else { return false };
    let indices: Vec<i64> = inv.results.iter().map(|r| if let AffineExpr::Dim(d) = r { i64::from(*d) } else { 0 }).collect();
    let mut nib = vec![false; perm.len()];
    for (i, p) in perm.iter().enumerate() {
        nib[*p] = x.in_bounds.get(i).copied().unwrap_or(false);
    }
    let Some((shape, sc)) = vshape(&x.vt) else { return false };
    let tshape: Vec<i64> = indices.iter().map(|i| shape[*i as usize]).collect();
    let tsc: Vec<bool> = indices.iter().map(|i| sc[*i as usize]).collect();
    let tt = Type::vector(&tshape, &tsc, elem(&x.vt).clone());
    let n = x.map.results.len() as u32;
    let new_map = AffineMap { dims: x.map.dims, syms: 0, results: (x.map.dims - n..x.map.dims).map(AffineExpr::Dim).collect() };
    b.rw.set_before(op);
    let t = transpose(b, x.value, &indices, tt);
    let ty = x.tensor.then(|| b.ty(x.base));
    let w = b.xfer_write(ty, t, x.base, &x.indices, &new_map, x.mask, &nib);
    replace_write(b, op, &x, w);
    true
}

/// `TransferOpReduceRank`: a read whose map broadcasts its leading dims a read of the rest,
/// broadcast
fn reduce_rank<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if x.map.results.is_empty() || b.in_mask(op) {
        return false;
    }
    let lead = x.map.results.iter().take_while(|r| matches!(r, AffineExpr::Const(0))).count();
    if lead == 0 {
        return false;
    }
    let keep = x.rank() - lead;
    let new_map = AffineMap { results: x.map.results[x.map.results.len() - keep..].to_vec(), ..x.map.clone() };
    if !minor_identity_with_broadcasting(&new_map) {
        return false;
    }
    let Some((shape, sc)) = vshape(&x.vt) else { return false };
    let nt = Type::vector(&shape[shape.len() - keep..], &sc[sc.len() - keep..], elem(&x.vt).clone());
    let nib = x.in_bounds[x.in_bounds.len().saturating_sub(keep)..].to_vec();
    b.rw.set_before(op);
    let n = b.xfer_read(nt, x.base, &x.indices, &new_map, x.value, x.mask, &nib);
    let v = b.ssa().result(n, 0);
    let r = b.broadcast(x.vt.clone(), v);
    b.rw.replace_op(op, &[r]);
    true
}

/// `TransferWriteNonPermutationLowering`: a write whose map skips dims a write of a vector
/// broadcast to unit dims in their places
fn write_non_permutation<'a, O: VectorScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if x.map.results.is_empty() || b.in_mask(op) || permutation_of_minor_identity(&x.map).is_some() {
        return false;
    }
    let mut found = vec![false; x.map.dims as usize];
    for r in &x.map.results {
        let AffineExpr::Dim(d) = r else { return false };
        found[*d as usize] = true;
    }
    let mut exprs = Vec::new();
    let mut first = false;
    for (i, f) in found.iter().enumerate() {
        if *f {
            first = true;
            continue;
        }
        if first {
            exprs.push(AffineExpr::Dim(i as u32));
        }
    }
    let k = exprs.len();
    let Some((shape, sc)) = vshape(&x.vt) else { return false };
    let mut ns = vec![1i64; k];
    ns.extend(&shape);
    let mut nsc = vec![false; k];
    nsc.extend(&sc);
    b.rw.set_before(op);
    let nv = b.broadcast(Type::vector(&ns, &nsc, elem(&x.vt).clone()), x.value);
    let mut nm = None;
    if let Some(m) = x.mask {
        let mt = b.ty(m);
        let Some((ms, msc)) = vshape(&mt) else { return false };
        let mut s2 = vec![1i64; k];
        s2.extend(&ms);
        let mut c2 = vec![false; k];
        c2.extend(&msc);
        let bm = b.broadcast(Type::vector(&s2, &c2, elem(&mt).clone()), m);
        let r = s2.len();
        let perm: Vec<i64> = (k..r).chain(0..k).map(|i| i as i64).collect();
        let ts: Vec<i64> = perm.iter().map(|p| s2[*p as usize]).collect();
        let tc: Vec<bool> = perm.iter().map(|p| c2[*p as usize]).collect();
        nm = Some(transpose(b, bm, &perm, Type::vector(&ts, &tc, elem(&mt).clone())));
    }
    exprs.extend(x.map.results.iter().cloned());
    let new_map = AffineMap { dims: x.map.dims, syms: 0, results: exprs };
    let mut nib = vec![true; k];
    nib.extend((0..x.rank()).map(|i| x.in_bounds.get(i).copied().unwrap_or(false)));
    let ty = x.tensor.then(|| b.ty(x.base));
    let w = b.xfer_write(ty, nv, x.base, &x.indices, &new_map, nm, &nib);
    replace_write(b, op, &x, w);
    true
}

/// Which of the conversions a pattern is
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    ReadPermutation,
    WritePermutation,
    ReduceRank,
    WriteNonPermutation,
    PrepareRead,
    PrepareWrite,
    Read,
    Write,
    UnrollRead,
    UnrollWrite,
    ScalableTransposeWrite,
    Read1d,
    Write1d,
    DecomposePrint,
}

/// A conversion, as a type
pub trait Conversion {
    const KIND: Kind;
    const NAME: &'static str;
    /// Read (`vector.transfer_read`), write (`vector.transfer_write`) or `vector.print`
    const ROOT: u8;
}

macro_rules! conversion {
    ($($t:ident, $k:ident, $root:literal;)*) => {$(
        #[doc = concat!("`", stringify!($t), "`")]
        pub struct $t;

        impl Conversion for $t {
            const KIND: Kind = Kind::$k;
            const NAME: &'static str = stringify!($t);
            const ROOT: u8 = $root;
        }
    )*};
}

conversion! {
    TransferReadPermutationLowering, ReadPermutation, b'r';
    TransferWritePermutationLowering, WritePermutation, b'w';
    TransferOpReduceRank, ReduceRank, b'r';
    TransferWriteNonPermutationLowering, WriteNonPermutation, b'w';
    PrepareTransferReadConversion, PrepareRead, b'r';
    PrepareTransferWriteConversion, PrepareWrite, b'w';
    TransferReadConversion, Read, b'r';
    TransferWriteConversion, Write, b'w';
    UnrollTransferReadConversion, UnrollRead, b'r';
    UnrollTransferWriteConversion, UnrollWrite, b'w';
    ScalableTransposeTransferWriteConversion, ScalableTransposeWrite, b'w';
    TransferRead1dConversion, Read1d, b'r';
    TransferWrite1dConversion, Write1d, b'w';
    DecomposePrintOpConversion, DecomposePrint, b'p';
}

/// The pattern of conversion `C` for target rank `RANK`, tensors lowered where `TENSORS`
pub struct ToScf<C, const RANK: usize, const TENSORS: bool>(core::marker::PhantomData<C>);

impl<'a, O: VectorScfRegistry<'a>, C: Conversion, const RANK: usize, const TENSORS: bool> Pattern<'a, O> for ToScf<C, RANK, TENSORS> {
    const NAME: &'static str = C::NAME;

    fn matches(op: &O) -> bool {
        match C::ROOT {
            b'r' => Contains::<vector::TransferReadOp<'a>>::as_op(op).is_some(),
            b'w' => Contains::<vector::TransferWriteOp<'a>>::as_op(op).is_some(),
            _ => Contains::<vector::PrintOp<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = &mut B { rw };
        match C::KIND {
            Kind::ReadPermutation => read_permutation(b, op),
            Kind::WritePermutation => write_permutation(b, op),
            Kind::ReduceRank => reduce_rank(b, op),
            Kind::WriteNonPermutation => write_non_permutation(b, op),
            Kind::PrepareRead => prepare_read::<O, RANK, TENSORS>(b, op),
            Kind::PrepareWrite => prepare_write::<O, RANK, TENSORS>(b, op),
            Kind::Read | Kind::Write => transfer_op_conversion::<O, RANK>(b, op),
            Kind::UnrollRead => unroll_read::<O, RANK, TENSORS>(b, op),
            Kind::UnrollWrite => unroll_write::<O, RANK, TENSORS>(b, op),
            Kind::ScalableTransposeWrite => scalable_transpose_write::<O, TENSORS>(b, op),
            Kind::Read1d | Kind::Write1d => transfer_1d(b, op),
            Kind::DecomposePrint => decompose_print(b, op),
        }
    }
}

type P<C, const R: usize, const T: bool> = ToScf<C, R, T>;

/// Every pattern of the pass, for target rank `R`, tensors lowered where `T`
pub type VectorToScfPatterns<const R: usize, const T: bool> = (P<TransferReadPermutationLowering, R, T>, (P<TransferWritePermutationLowering, R, T>, (P<TransferOpReduceRank, R, T>, (P<TransferWriteNonPermutationLowering, R, T>, (P<PrepareTransferReadConversion, R, T>, (P<PrepareTransferWriteConversion, R, T>, (P<TransferReadConversion, R, T>, (P<TransferWriteConversion, R, T>, (P<UnrollTransferReadConversion, R, T>, (P<UnrollTransferWriteConversion, R, T>, (P<ScalableTransposeTransferWriteConversion, R, T>, (P<TransferRead1dConversion, R, T>, (P<TransferWrite1dConversion, R, T>, (P<DecomposePrintOpConversion, R, T>, ()))))))))))))));

/// The pass's two greedy runs: the transfers prepared (permutations, rank), then lowered
fn run_with<'a, O: Rewrites<'a> + VectorScfRegistry<'a>, const R: usize, const T: bool>(ssa: &mut SSA<'a, O>, op: OpId, unroll: bool, scalable: bool) {
    const PREPARE: [&str; 4] = ["TransferReadPermutationLowering", "TransferWritePermutationLowering", "TransferOpReduceRank", "TransferWriteNonPermutationLowering"];
    let first: Selection<'a, O, VectorToScfPatterns<R, T>> = Selection::filtered(|n| PREPARE.contains(&n));
    let _ = apply_greedily::<O, _, Folding>(ssa, op, &first, &GreedyConfig::default());
    let keep = |n: &str| match n {
        "UnrollTransferReadConversion" | "UnrollTransferWriteConversion" => unroll,
        "PrepareTransferReadConversion" | "PrepareTransferWriteConversion" | "TransferReadConversion" | "TransferWriteConversion" => !unroll,
        "ScalableTransposeTransferWriteConversion" => scalable,
        "TransferRead1dConversion" | "TransferWrite1dConversion" => R == 1,
        "DecomposePrintOpConversion" => true,
        _ => false,
    };
    let second: Selection<'a, O, VectorToScfPatterns<R, T>> = Selection::filtered(keep);
    let _ = apply_greedily::<O, _, Folding>(ssa, op, &second, &GreedyConfig::default());
}

/// `convert-vector-to-scf`: options `full-unroll`, `target-rank` (1; 0..=8 here), `lower-tensors`,
/// `lower-scalable`
pub struct ConvertVectorToScf;

impl<'a, O: Rewrites<'a> + VectorScfRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertVectorToScf {
    const NAME: &'static str = "convert-vector-to-scf";
    const OPTIONS: &'static [&'static str] = &["full-unroll", "target-rank", "lower-tensors", "lower-scalable"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let flag = |k: &str| matches!(options.get(k), Some("" | "true" | "1"));
        let (unroll, tensors, scalable) = (flag("full-unroll"), flag("lower-tensors"), flag("lower-scalable"));
        let rank: usize = match options.get("target-rank") {
            None => 1,
            Some(s) => s.parse().map_err(|_| mlircontext::Error(alloc::format!("convert-vector-to-scf: invalid target-rank `{s}`")))?,
        };
        macro_rules! by_rank {
            ($($r:literal)*) => {
                match (rank, tensors) {
                    $(($r, true) => run_with::<O, $r, true>(ssa, op, unroll, scalable),
                    ($r, false) => run_with::<O, $r, false>(ssa, op, unroll, scalable),)*
                    _ => return Err(mlircontext::Error(alloc::format!("convert-vector-to-scf: target-rank {rank} is out of the range 0..=8 this port supports"))),
                }
            };
        }
        by_rank!(0 1 2 3 4 5 6 7 8);
        Ok(())
    }
}
