use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::linalg_hand;

use mlirformat::{arith, linalg, Attribute, Dim, NamedAttr, Shaped, ShapedKind, Str, Type};

use mlirformat::interfaces::types::Ofr;
use mlirformat::linalg::{PackOp, UnPackOp};
use crate::patterns::slice::ofr_mixed;
use crate::patterns::RegionLocs;
use crate::{Body, Def, Fold, Folded, Mapping, OpId, Rewriter, ValueId};
use mlirformat::{AffineExpr, AffineMap, Const, Trait};
use mlirformat::{sparse_tensor, tensor};

struct Lg;

impl Lg {
    fn dims(t: &Type<'_>) -> Option<Vec<i64>> {
        t.dims()
    }

    fn kind(t: &Type<'_>) -> Option<ShapedKind> {
        match t {
            Type::Shaped(s) => Some(s.kind),
            _ => None,
        }
    }

    fn is_tensor(t: &Type<'_>) -> bool {
        Self::kind(t) == Some(ShapedKind::Tensor)
    }

    fn is_memref(t: &Type<'_>) -> bool {
        Self::kind(t) == Some(ShapedKind::MemRef)
    }

    fn is_scalar(t: &Type<'_>) -> bool {
        !Self::is_tensor(t) && !Self::is_memref(t)
    }

    fn static_shape(t: &Type<'_>) -> bool {
        Self::dims(t).is_some_and(|d| !d.contains(&Dim::DYNAMIC))
    }

    fn with_dims<'a>(t: &Type<'a>, dims: &[i64]) -> Type<'a> {
        let Type::Shaped(s) = t else { return t.clone() };
        let shape = dims.iter().map(|d| if *d == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(*d) }).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape), ..*s.clone() }))
    }

    fn tensor<'a>(dims: &[i64], elem: Type<'a>) -> Type<'a> {
        Self::with_dims(&Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: None, elem: elem.into(), extras: Vec::new() })), dims)
    }

    fn results_for<'a>(init: &Type<'a>) -> Vec<Type<'a>> {
        if Self::is_tensor(init) { vec![init.clone()] } else { Vec::new() }
    }

    fn int(a: Option<&Attribute<'_>>) -> Option<i64> {
        match a? {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }

    fn invert(p: &[i64]) -> Vec<i64> {
        let mut inv = vec![0; p.len()];
        for (i, x) in p.iter().enumerate() {
            inv[*x as usize] = i as i64;
        }
        inv
    }

    fn permute<T: Clone>(v: &[T], p: &[i64]) -> Vec<T> {
        p.iter().map(|i| v[*i as usize].clone()).collect()
    }

    fn is_identity(p: &[i64]) -> bool {
        p.iter().enumerate().all(|(i, x)| *x == i as i64)
    }

    fn drop_dims(perm: &[i64], drop: &[i64]) -> Vec<i64> {
        let mut res = Vec::new();
        for p in perm {
            let mut target = *p;
            let mut dropped = false;
            for d in drop {
                if d == p {
                    dropped = true;
                    break;
                }
                if d < p {
                    target -= 1;
                }
            }
            if !dropped {
                res.push(target);
            }
        }
        res
    }

    fn projected_permutation(m: &AffineMap) -> bool {
        if m.syms > 0 || m.results.len() > m.dims as usize {
            return false;
        }
        let mut seen = vec![false; m.dims as usize];
        m.results.iter().all(|e| match e {
            AffineExpr::Dim(d) if !seen[*d as usize] => {
                seen[*d as usize] = true;
                true
            }
            _ => false,
        })
    }

    fn cast_compatible(a: &Type<'_>, b: &Type<'_>) -> bool {
        if !Self::is_tensor(a) || !Self::is_tensor(b) || a.element_type() != b.element_type() {
            return false;
        }
        match (Self::dims(a), Self::dims(b)) {
            (Some(x), Some(y)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| *p == Dim::DYNAMIC || *q == Dim::DYNAMIC || p == q),
            _ => true,
        }
    }

    fn sparse(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.extras.iter().any(|e| format!("{e}").starts_with("#sparse_tensor.encoding")))
    }


}

impl<'a> Body<'a> {
    fn uses_len(&self, v: ValueId) -> usize {
        self[v].uses.len()
    }

    pub(crate) fn indexing_maps(&self, op: OpId) -> Option<Vec<AffineMap>> {
        if let Some(Attribute::Array(ms)) = self[op].get("indexing_maps") {
            return ms
                .iter()
                .map(|m| match m {
                    Attribute::Builtin { name, body, .. } if name == "affine_map" => AffineMap::parse(body),
                    _ => None,
                })
                .collect();
        }
        let inits = self.dps_inits(op)?;
        let rank = Lg::dims(&self[*self[op].operands().get(inits.start)?].ty)?.len() as u32;
        let id = AffineMap::identity(rank);
        let map = |results: Vec<AffineExpr>| AffineMap { dims: rank, syms: 0, results };
        if self[op].is::<linalg_hand::Transpose>() {
            let inv = Lg::invert(&self.dense_i64(op, "permutation"));
            return Some(vec![map(inv.iter().map(|i| AffineExpr::Dim(*i as u32)).collect()), id]);
        }
        if self[op].is::<linalg_hand::Broadcast>() {
            let drop = self.dense_i64(op, "dimensions");
            return Some(vec![map((0..rank).filter(|d| !drop.contains(&i64::from(*d))).map(AffineExpr::Dim).collect()), id]);
        }
        let dsl = self.op_dsl(op)?;
        if dsl.rank_polymorphic() {
            return Some(self[op].operands().iter().map(|v| if Lg::dims(&self[*v].ty).is_none_or(|d| d.is_empty()) { map(Vec::new()) } else { id.clone() }).collect());
        }
        dsl.indexing_maps(|a| Some(self.dense_i64(op, a)).filter(|v| !v.is_empty()))
    }

    fn static_loop_ranges(&self, op: OpId) -> Option<Vec<i64>> {
        let maps = self.indexing_maps(op)?;
        let mut flat = Vec::new();
        for (v, m) in self[op].operands().iter().zip(&maps) {
            flat.extend(m.results.iter().zip(Lg::dims(&self[*v].ty).unwrap_or_default()));
        }
        (0..maps.first()?.dims).map(|d| flat.iter().find(|(e, _)| **e == AffineExpr::Dim(d)).map(|(_, s)| *s)).collect()
    }

    fn pure_tensor(&self, op: OpId) -> bool {
        self[op].operands().iter().all(|v| !Lg::is_memref(&self[*v].ty))
    }

    pub(crate) fn pure_buffer(&self, op: OpId) -> bool {
        self[op].operands().iter().all(|v| !Lg::is_tensor(&self[*v].ty))
    }

    fn same_int_or_value(&self, a: Ofr, b: Ofr) -> bool {
        a == b || matches!((self.ofr_int(a), self.ofr_int(b)), (Some(x), Some(y)) if x == y)
    }

    fn same_fold_result(&self, a: ValueId, b: ValueId) -> bool {
        match (self.constant_of(a), self.constant_of(b)) {
            (Some(x), Some(y)) => x == y,
            (None, None) => a == b,
            _ => false,
        }
    }
}

struct Relayout<'a> {
    pack: bool,
    source: ValueId,
    dest: ValueId,
    padding: Option<ValueId>,
    tiles: Vec<Ofr>,
    inner: Vec<i64>,
    outer: Vec<i64>,
    attrs: Vec<NamedAttr<'a>>,
}

impl<'a> Relayout<'a> {
    /// The relayout `op` is: a `linalg.pack` or `linalg.unpack`
    fn of(b: &Body<'a>, op: OpId) -> Self {
        use crate::view_like::statics;
        let attrs = b[op].attributes().clone();
        let outer = |o: &Option<Attribute<'_>>| o.as_ref().map(statics).unwrap_or_default();
        if let Some(p) = b[op].typed::<PackOp>() {
            let tiles = ofr_mixed(&statics(&p.static_inner_tiles), &p.inner_tiles);
            return Self { pack: true, source: p.source, dest: p.dest, padding: p.padding_value.first().copied(), tiles, inner: statics(&p.inner_dims_pos), outer: outer(&p.outer_dims_perm), attrs };
        }
        let u = b[op].typed::<UnPackOp>().expect("a linalg.pack or linalg.unpack");
        let tiles = ofr_mixed(&statics(&u.static_inner_tiles), &u.inner_tiles);
        Self { pack: false, source: u.source, dest: u.dest, padding: None, tiles, inner: statics(&u.inner_dims_pos), outer: outer(&u.outer_dims_perm), attrs }
    }

    fn create(&self, rw: &mut Rewriter<'_, 'a>) -> ValueId {
        let b = &*rw.body;
        let mut st = Vec::new();
        let mut dy = Vec::new();
        for t in &self.tiles {
            match t {
                Ofr::C(c) => st.push(*c),
                Ofr::V(v) => {
                    st.push(Dim::DYNAMIC);
                    dy.push((*v).into());
                }
            }
        }
        let outer = (!self.outer.is_empty()).then(|| Attribute::dense_i64(&self.outer));
        let (src_ty, ty) = (b[self.source].ty.clone(), b[self.dest].ty.clone());
        let op = if self.pack {
            let pad: Vec<ValueId> = self.padding.into_iter().collect();
            let pad_ty = self.padding.iter().map(|v| b[*v].ty.clone()).collect();
            let mut p = linalg::PackOp { source: self.source, dest: self.dest, padding_value: pad, inner_tiles: dy, outer_dims_perm: outer, inner_dims_pos: Attribute::dense_i64(&self.inner), static_inner_tiles: Attribute::dense_i64(&st), source_ty: src_ty, padding_value_ty: pad_ty, inner_tiles_ty: Type::Index, result: vec![ty], ..Default::default() };
            p.attrs = self.attrs.clone();
            rw.emit(p)
        } else {
            let mut u = linalg::UnPackOp { source: self.source, dest: self.dest, inner_tiles: dy, outer_dims_perm: outer, inner_dims_pos: Attribute::dense_i64(&self.inner), static_inner_tiles: Attribute::dense_i64(&st), source_ty: src_ty, inner_tiles_ty: Type::Index, result: vec![ty], ..Default::default() };
            u.attrs = self.attrs.clone();
            rw.emit(u)
        };
        rw.body[op].results[0]
    }

    fn same_layout(&self, o: &Self) -> bool {
        self.inner == o.inner && (self.outer == o.outer || (Lg::is_identity(&self.outer) && Lg::is_identity(&o.outer)))
    }

    fn same_tiles(&self, b: &Body<'_>, o: &Self) -> bool {
        self.tiles.len() == o.tiles.len() && self.tiles.iter().zip(&o.tiles).all(|(x, y)| b.same_int_or_value(*x, *y))
    }

    fn requires_padding(&self, b: &Body<'_>, input: &[i64], output: &[i64]) -> bool {
        let mut tiles = output[..input.len()].to_vec();
        if !self.outer.is_empty() {
            tiles = Lg::permute(&tiles, &Lg::invert(&self.outer));
        }
        self.inner.iter().zip(&self.tiles).any(|(pos, tile)| {
            let pos = *pos as usize;
            if input[pos] == Dim::DYNAMIC {
                return false;
            }
            match b.ofr_int(*tile) {
                Some(c) => input[pos] % c != 0,
                None => tiles[pos] != Dim::DYNAMIC && input[pos] % tiles[pos] != 0,
            }
        })
    }

    fn padding_not_needed(&self, b: &Body<'_>) -> bool {
        let (Some(src), Some(dst)) = (Lg::dims(&b[self.source].ty), Lg::dims(&b[self.dest].ty)) else { return false };
        let unit_or_static = self.inner.iter().zip(&self.tiles).all(|(p, t)| src[*p as usize] != Dim::DYNAMIC || matches!(t, Ofr::C(1)));
        !self.tiles.iter().any(|t| matches!(t, Ofr::V(_))) && unit_or_static && !self.requires_padding(b, &src, &dst)
    }

    fn infer_static(&self, b: &Body<'_>) -> Option<(Vec<i64>, Vec<i64>)> {
        let (mut src, mut dst) = (Lg::dims(&b[self.source].ty)?, Lg::dims(&b[self.dest].ty)?);
        let inv = if self.outer.is_empty() { Vec::new() } else { Lg::invert(&self.outer) };
        let mut changed = false;
        for i in 0..if self.pack { src.len() } else { dst.len() } {
            if self.inner.contains(&(i as i64)) {
                continue;
            }
            let (mut sp, mut dp) = (i, i);
            if !inv.is_empty() {
                if self.pack {
                    dp = inv[sp] as usize;
                } else {
                    sp = inv[dp] as usize;
                }
            }
            if (src[sp] == Dim::DYNAMIC) == (dst[dp] == Dim::DYNAMIC) {
                continue;
            }
            let size = if src[sp] == Dim::DYNAMIC { dst[dp] } else { src[sp] };
            src[sp] = size;
            dst[dp] = size;
            changed = true;
        }
        changed.then_some((src, dst))
    }

    fn can_fold_slice(&self, b: &Body<'_>, slice: OpId) -> bool {
        let (Some(st), Some(dest), Some(src)) = (Lg::dims(&b[b[slice].results[0]].ty), Lg::dims(&b[self.dest].ty), Lg::dims(&b[self.source].ty)) else { return false };
        if st.len() != dest.len() {
            return false;
        }
        let [o, _, t] = b.slice_lists(slice);
        if !o.iter().all(|x| b.ofr_int(*x) == Some(0)) || !t.iter().all(|x| b.ofr_int(*x) == Some(1)) {
            return false;
        }
        let mut outer = src[..dest.len()].to_vec();
        if !self.outer.is_empty() {
            outer = Lg::permute(&outer, &Lg::invert(&self.outer));
        }
        let tiled = self.inner.iter().zip(&self.tiles).all(|(pos, tile)| {
            let (p, tile) = (*pos as usize, if let Ofr::C(c) = tile { *c } else { Dim::DYNAMIC });
            st[p] != Dim::DYNAMIC && outer[p] != Dim::DYNAMIC && tile != Dim::DYNAMIC && outer[p] * tile - st[p] < tile
        });
        tiled && (0..outer.len()).filter(|p| !self.inner.contains(&(*p as i64))).all(|p| outer[p] != Dim::DYNAMIC && outer[p] == st[p])
    }
}

impl<'a> Rewriter<'_, 'a> {
    fn clone_linalg(&mut self, op: OpId, operands: Vec<ValueId>, types: &[Type<'a>]) -> OpId {
        let new = self.body.clone_op(op, &mut Mapping::default());
        self.body.set_operands(new, operands);
        for (r, t) in self.body[new].results.clone().into_iter().zip(types) {
            self.body[r].ty = t.clone();
        }
        self.insert(new)
    }

    /// Puts `op` (a structured op whose region is still empty, of one input and one init) at the
    /// insertion point, its body yielding the first block argument
    fn structured(&mut self, op: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>, locs: RegionLocs) -> Vec<ValueId> {
        let unknown = || Some(Str::from("unknown"));
        let yield_loc = match locs {
            RegionLocs::Operands => self.loc.clone(),
            RegionLocs::Unknown => unknown(),
        };
        let op = self.emit_with(op, |b, o| {
            b.add_region(o);
        });
        let args: Vec<(Type<'a>, Option<_>)> = self.body[op]
            .operands()
            .iter()
            .map(|v| {
                let loc = match locs {
                    RegionLocs::Operands => self.body.value_loc(*v),
                    RegionLocs::Unknown => unknown(),
                };
                (self.body[*v].ty.element_type().clone(), loc)
            })
            .collect();
        let r = self.body[op].regions()[0];
        let blk = self.body.add_block(r, &args);
        let a = self.body[blk].args[0];
        let y = self.body.emit(linalg_hand::Yield { values: alloc::vec![a], values_ty: alloc::vec![self.body[a].ty.clone()], ..Default::default() });
        self.body[y].set_loc(yield_loc);
        self.body.insert(y, blk, None);
        self.body[op].results.clone().to_vec()
    }

    fn fill(&mut self, value: ValueId, init: ValueId) -> Vec<ValueId> {
        let region = self.new_region();
        let (vt, it) = (self.body[value].ty.clone(), self.body[init].ty.clone());
        let op = linalg_hand::Fill::new(alloc::vec![value], alloc::vec![init], region, alloc::vec![vt], alloc::vec![it.clone()], Lg::results_for(&it));
        self.structured(alloc::boxed::Box::new(op), RegionLocs::Unknown)
    }

    fn copy(&mut self, input: ValueId, init: ValueId) -> Vec<ValueId> {
        let region = self.new_region();
        let (vt, it) = (self.body[input].ty.clone(), self.body[init].ty.clone());
        let op = linalg_hand::Copy::new(alloc::vec![input], alloc::vec![init], None, region, alloc::vec![vt], alloc::vec![it.clone()], Lg::results_for(&it));
        self.structured(alloc::boxed::Box::new(op), RegionLocs::Unknown)
    }

    fn transpose(&mut self, input: ValueId, init: ValueId, perm: &[i64]) -> Vec<ValueId> {
        let region = self.new_region();
        let (vt, it) = (self.body[input].ty.clone(), self.body[init].ty.clone());
        let op = linalg_hand::Transpose { input, init, permutation: Attribute::dense_i64(perm), region, input_ty: vt, init_ty: it.clone(), result: Lg::results_for(&it), ..Default::default() };
        self.structured(alloc::boxed::Box::new(op), RegionLocs::Operands)
    }

    fn broadcast(&mut self, input: ValueId, init: ValueId, dims: &[i64]) -> Vec<ValueId> {
        let region = self.new_region();
        let (vt, it) = (self.body[input].ty.clone(), self.body[init].ty.clone());
        let op = linalg_hand::Broadcast { input, init, dimensions: Attribute::dense_i64(dims), region, input_ty: vt, init_ty: it.clone(), result: Lg::results_for(&it), ..Default::default() };
        self.structured(alloc::boxed::Box::new(op), RegionLocs::Operands)
    }

    fn tensor_dim(&mut self, v: ValueId, i: usize) -> ValueId {
        let k = self.emit(arith::Constant { value: Attribute::index(i as i64), result: Type::Index, ..Default::default() });
        let k = self.body[k].results[0];
        let d = self.emit(tensor::DimOp { source: v, index: k, source_ty: self.body[v].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() });
        self.body[d].results[0]
    }

    fn empty(&mut self, sizes: &[Ofr], elem: Type<'a>) -> ValueId {
        let dims: Vec<i64> = sizes.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        let dynamic: Vec<ValueId> = sizes.iter().filter_map(|s| if let Ofr::V(v) = s { Some(*v) } else { None }).collect();
        let e = { let o_: &[ValueId] = &dynamic; self.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: Lg::tensor(&dims, elem), ..Default::default() }) };
        self.body[e].results[0]
    }

    fn erase_identity(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        let Some(maps) = b.indexing_maps(op) else { return false };
        if maps.windows(2).any(|w| w[0] != w[1]) {
            return false;
        }
        let blk = b.top_block(op);
        let [y] = b.block_ops(blk)[..] else { return false };
        if !b[y].is::<linalg_hand::Yield>() {
            return false;
        }
        let own_arg = |b: &Body<'_>, v: ValueId| match b[v].def {
            Def::Arg(k, i) if k == blk => Some(i as usize),
            _ => None,
        };
        if b.pure_buffer(op) {
            let ops = &b[op].operands();
            if ops.len() != 2 || b.dps_inits(op) != Some(1..2) || ops[0] != ops[1] || b[y].operands().first().and_then(|v| own_arg(b, *v)).is_none() {
                return false;
            }
            self.erase_op(op);
            return true;
        }
        if !b.pure_tensor(op) {
            return false;
        }
        let yielded = b[y].operands();
        self.set_before(op);
        let mut out = Vec::new();
        for (k, v) in yielded.into_iter().enumerate() {
            let b = &*self.body;
            let (Some(n), Some(r)) = (own_arg(b, v), b[op].results.get(k)) else { return false };
            let arg = b[op].operands()[n];
            let (at, rt) = (b[arg].ty.clone(), b[*r].ty.clone());
            out.push(if at == rt {
                arg
            } else if Lg::sparse(&at) || Lg::sparse(&rt) {
                let c = self.emit(sparse_tensor::ConvertOp { source: arg, source_ty: self.body[arg].ty.clone(), dest: rt, ..Default::default() });
                self.body[c].results[0]
            } else if Lg::cast_compatible(&at, &rt) {
                self.tensor_cast(arg, rt)
            } else {
                return false;
            });
        }
        if out.len() != self.body[op].results.len() {
            return false;
        }
        self.replace_op(op, &out);
        true
    }

    /// A reshape `op` of a fill as a fill of the reshape (`reshape` of a source and its type) of the fill's init
    fn fill_reshape(&mut self, op: OpId, reshape: &dyn Fn(ValueId, Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        let b = &*self.body;
        let Some(fill) = b.def_of::<linalg_hand::Fill>(b[op].operands()[0]) else { return false };
        let (value, init) = (b[fill].operands()[0], b[fill].operands()[1]);
        let it = b[init].ty.clone();
        self.set_before(op);
        let r = self.emit_box(reshape(init, it));
        let r = self.body[r].results[0];
        let f = self.fill(value, r);
        self.replace_op(op, &f);
        true
    }

    fn splat_through(&mut self, op: OpId, static_only: bool) -> bool {
        let b = &*self.body;
        let Some(&r) = b[op].results.first() else { return false };
        if !b.pure_tensor(op) {
            return false;
        }
        let Some(k) = b.constant_of(b[op].operands()[0]).and_then(|a| Const::try_from(&a).ok()).filter(|k| k.elements && k.is_splat()) else { return false };
        let ty = b[r].ty.clone();
        if static_only && !Lg::static_shape(&ty) {
            return false;
        }
        let value: Attribute<'a> = Const::splat(k.values[0], ty.clone()).into();
        self.replace_by(op, arith::Constant { value, result: ty, ..Default::default() });
        true
    }

    fn relayout_cast(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        if b[op].results.is_empty() {
            return false;
        }
        let foldable = |v: &ValueId| !matches!(b[*v].def, Def::Arg(..)) && b.foldable_cast(*v).is_some();
        if !b[op].operands().iter().any(foldable) {
            return false;
        }
        let through = |v: ValueId| b.foldable_cast(v).map_or(v, |c| b[c].operands()[0]);
        let mut r = Relayout::of(b, op);
        (r.source, r.dest) = (through(r.source), through(r.dest));
        let packed = Lg::dims(&b[if r.pack { r.dest } else { r.source }].ty).unwrap_or_default();
        let tail = &packed[packed.len() - r.tiles.len()..];
        r.tiles = tail.iter().zip(&r.tiles).map(|(s, t)| if *s == Dim::DYNAMIC || matches!(t, Ofr::C(_)) { *t } else { Ofr::C(*s) }).collect();
        if r.tiles.iter().any(|t| matches!(t, Ofr::C(0))) {
            return false;
        }
        let old = b[b[op].results[0]].ty.clone();
        self.set_before(op);
        let mut new = r.create(self);
        if self.body[new].ty != old {
            new = self.tensor_cast(new, old);
        }
        self.replace_op(op, &[new]);
        true
    }

    fn pack_canonicalize(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        let p = Relayout::of(b, op);
        let dest_ty = b[p.dest].ty.clone();
        if let Some(u) = b.def_of::<linalg::UnPackOp>(p.source) {
            let q = Relayout::of(b, u);
            if b[q.source].ty == dest_ty && p.padding.is_none() && p.same_layout(&q) && p.same_tiles(b, &q) {
                self.replace_op(op, &[q.source]);
                return true;
            }
        }
        if p.padding.is_some() && p.padding_not_needed(b) {
            return self.update::<PackOp>(op, |p| {
                p.padding_value.clear();
                p.padding_value_ty.clear();
            });
        }
        let Some((src, dst)) = p.infer_static(b) else { return false };
        let src_ty = b[p.source].ty.clone();
        self.set_before(op);
        let source = if Lg::dims(&src_ty).as_ref() != Some(&src) { self.tensor_cast(p.source, Lg::with_dims(&src_ty, &src)) } else { p.source };
        let update = Lg::dims(&dest_ty).as_ref() != Some(&dst);
        let dest = if update { self.tensor_cast(p.dest, Lg::with_dims(&dest_ty, &dst)) } else { p.dest };
        let r = self.body[op].results[0];
        let ty = self.body[dest].ty.clone();
        self.modify(op, |b| {
            b.set_operand(op, 0, source);
            b.set_operand(op, 1, dest);
            b[r].ty = ty;
        });
        if update {
            self.set_after(op);
            let c = self.tensor_cast(r, dest_ty);
            let cast = self.body.def_op(c);
            self.replace_uses_if(r, c, |_, u| Some(u.op) != cast);
        }
        true
    }

    fn unpack_canonicalize(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        let u = Relayout::of(b, op);
        if let Some(p) = b.def_of::<linalg::PackOp>(u.source) {
            let q = Relayout::of(b, p);
            if b[q.source].ty != b[u.dest].ty || q.padding.is_some() || !q.same_layout(&u) || !q.same_tiles(b, &u) {
                return false;
            }
            self.replace_op(op, &[q.source]);
            return true;
        }
        if let Some(d) = b.def_op(u.dest).filter(|d| b.has(*d, Trait::DestinationStyleOpInterface))
            && let (Def::Result(_, n), Some(inits)) = (b[u.dest].def, b.dps_inits(d))
        {
            let init = b[d].operands()[inits.start + n as usize];
            self.modify(op, |b| b.set_operand(op, 1, init));
            return true;
        }
        let Some(&r) = b[op].results.first() else { return false };
        if let Some(user) = b[r].uses.single()
            && b[user.op].is::<tensor::ExtractSliceOp>()
            && u.can_fold_slice(b, user.op)
        {
            let lists = b.slice_lists(user.op);
            let sizes: Vec<i64> = lists[1].iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
            let ty = Lg::tensor(&sizes, b[u.dest].ty.element_type().clone());
            self.set_before(op);
            let s = self.emit(crate::patterns::slice::extract_slice(&self.body, u.dest, &lists, ty.clone()));
            let s = self.body[s].results[0];
            self.modify(op, |b| {
                b.set_operand(op, 1, s);
                b[r].ty = ty;
            });
            self.replace_op(user.op, &[r]);
            return true;
        }
        let Some((src, dst)) = u.infer_static(b) else { return false };
        let (src_ty, dest_ty, old) = (b[u.source].ty.clone(), b[u.dest].ty.clone(), b[r].ty.clone());
        self.set_before(op);
        let source = if Lg::dims(&src_ty).as_ref() != Some(&src) { self.tensor_cast(u.source, Lg::with_dims(&src_ty, &src)) } else { u.source };
        let dest = if Lg::dims(&dest_ty).as_ref() != Some(&dst) { self.tensor_cast(u.dest, Lg::with_dims(&dest_ty, &dst)) } else { u.dest };
        let new = Relayout { source, dest, attrs: Vec::new(), ..u }.create(self);
        self.replace_by(op, tensor::CastOp { source: new, source_ty: self.body[new].ty.clone(), dest: old, ..Default::default() });
        true
    }
}

/// The linalg ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum LinalgFold {
    Transpose,
    Index,
    Pack,
    Unpack,
    Softmax,
    /// A structured op (but a transpose, broadcast, map or reduce): its memref casts folded
    Structured,
}

crate::patterns::canonicalize::op_folds!(implement_folds, LinalgCanon::fold;
    linalg_hand::Transpose => LinalgFold::Transpose,
    linalg::IndexOp => LinalgFold::Index,
    linalg::PackOp => LinalgFold::Pack,
    linalg::UnPackOp => LinalgFold::Unpack,
    linalg::SoftmaxOp => LinalgFold::Softmax,
    linalg_hand::Abs => LinalgFold::Structured,
    linalg_hand::Add => LinalgFold::Structured,
    linalg_hand::BatchMatmul => LinalgFold::Structured,
    linalg_hand::BatchMatvec => LinalgFold::Structured,
    linalg_hand::BatchMmt4d => LinalgFold::Structured,
    linalg_hand::BatchReduceMatmul => LinalgFold::Structured,
    linalg_hand::BatchVecmat => LinalgFold::Structured,
    linalg_hand::Ceil => LinalgFold::Structured,
    linalg_hand::Contract => LinalgFold::Structured,
    linalg_hand::Conv1dNcwFcw => LinalgFold::Structured,
    linalg_hand::Conv1dNwcWcf => LinalgFold::Structured,
    linalg_hand::Conv1d => LinalgFold::Structured,
    linalg_hand::Conv2dNchwFchw => LinalgFold::Structured,
    linalg_hand::Conv2dNchwFchwQ => LinalgFold::Structured,
    linalg_hand::Conv2dNgchwFgchw => LinalgFold::Structured,
    linalg_hand::Conv2dNgchwGfchw => LinalgFold::Structured,
    linalg_hand::Conv2dNgchwGfchwQ => LinalgFold::Structured,
    linalg_hand::Conv2dNhwcFhwc => LinalgFold::Structured,
    linalg_hand::Conv2dNhwcFhwcQ => LinalgFold::Structured,
    linalg_hand::Conv2dNhwcHwcf => LinalgFold::Structured,
    linalg_hand::Conv2dNhwcHwcfQ => LinalgFold::Structured,
    linalg_hand::Conv2dNhwgcGfhwc => LinalgFold::Structured,
    linalg_hand::Conv2dNhwgcGfhwcQ => LinalgFold::Structured,
    linalg_hand::Conv2d => LinalgFold::Structured,
    linalg_hand::Conv3dNcdhwFcdhw => LinalgFold::Structured,
    linalg_hand::Conv3dNdhwcDhwcf => LinalgFold::Structured,
    linalg_hand::Conv3dNdhwcDhwcfQ => LinalgFold::Structured,
    linalg_hand::Conv3d => LinalgFold::Structured,
    linalg_hand::Copy => LinalgFold::Structured,
    linalg_hand::DepthwiseConv1dNcwCw => LinalgFold::Structured,
    linalg_hand::DepthwiseConv1dNwcWc => LinalgFold::Structured,
    linalg_hand::DepthwiseConv1dNwcWcm => LinalgFold::Structured,
    linalg_hand::DepthwiseConv2dNchwChw => LinalgFold::Structured,
    linalg_hand::DepthwiseConv2dNhwcHwc => LinalgFold::Structured,
    linalg_hand::DepthwiseConv2dNhwcHwcQ => LinalgFold::Structured,
    linalg_hand::DepthwiseConv2dNhwcHwcm => LinalgFold::Structured,
    linalg_hand::DepthwiseConv2dNhwcHwcmQ => LinalgFold::Structured,
    linalg_hand::DepthwiseConv3dNcdhwCdhw => LinalgFold::Structured,
    linalg_hand::DepthwiseConv3dNdhwcDhwc => LinalgFold::Structured,
    linalg_hand::DepthwiseConv3dNdhwcDhwcm => LinalgFold::Structured,
    linalg_hand::Div => LinalgFold::Structured,
    linalg_hand::DivUnsigned => LinalgFold::Structured,
    linalg_hand::Dot => LinalgFold::Structured,
    linalg_hand::Elementwise => LinalgFold::Structured,
    linalg_hand::Erf => LinalgFold::Structured,
    linalg_hand::Exp => LinalgFold::Structured,
    linalg_hand::Fill => LinalgFold::Structured,
    linalg_hand::FillRng2d => LinalgFold::Structured,
    linalg_hand::Floor => LinalgFold::Structured,
    linalg_hand::Generic => LinalgFold::Structured,
    linalg_hand::Log => LinalgFold::Structured,
    linalg_hand::Matmul => LinalgFold::Structured,
    linalg_hand::Matvec => LinalgFold::Structured,
    linalg_hand::Max => LinalgFold::Structured,
    linalg_hand::Min => LinalgFold::Structured,
    linalg_hand::Mmt4d => LinalgFold::Structured,
    linalg_hand::Mul => LinalgFold::Structured,
    linalg_hand::Negf => LinalgFold::Structured,
    linalg_hand::PoolingNchwMax => LinalgFold::Structured,
    linalg_hand::PoolingNchwSum => LinalgFold::Structured,
    linalg_hand::PoolingNcwMax => LinalgFold::Structured,
    linalg_hand::PoolingNcwSum => LinalgFold::Structured,
    linalg_hand::PoolingNdhwcMax => LinalgFold::Structured,
    linalg_hand::PoolingNdhwcMin => LinalgFold::Structured,
    linalg_hand::PoolingNdhwcSum => LinalgFold::Structured,
    linalg_hand::PoolingNhwcMax => LinalgFold::Structured,
    linalg_hand::PoolingNhwcMaxUnsigned => LinalgFold::Structured,
    linalg_hand::PoolingNhwcMin => LinalgFold::Structured,
    linalg_hand::PoolingNhwcMinUnsigned => LinalgFold::Structured,
    linalg_hand::PoolingNhwcSum => LinalgFold::Structured,
    linalg_hand::PoolingNwcMax => LinalgFold::Structured,
    linalg_hand::PoolingNwcMaxUnsigned => LinalgFold::Structured,
    linalg_hand::PoolingNwcMin => LinalgFold::Structured,
    linalg_hand::PoolingNwcMinUnsigned => LinalgFold::Structured,
    linalg_hand::PoolingNwcSum => LinalgFold::Structured,
    linalg_hand::Powf => LinalgFold::Structured,
    linalg_hand::QuantizedBatchMatmul => LinalgFold::Structured,
    linalg_hand::QuantizedMatmul => LinalgFold::Structured,
    linalg_hand::Reciprocal => LinalgFold::Structured,
    linalg_hand::Round => LinalgFold::Structured,
    linalg_hand::Rsqrt => LinalgFold::Structured,
    linalg_hand::Select => LinalgFold::Structured,
    linalg_hand::Sqrt => LinalgFold::Structured,
    linalg_hand::Square => LinalgFold::Structured,
    linalg_hand::Sub => LinalgFold::Structured,
    linalg_hand::Tanh => LinalgFold::Structured,
    linalg_hand::Vecmat => LinalgFold::Structured,
);

pub struct LinalgCanon;

#[crate::patterns]
impl LinalgCanon {
    #[rewrite(_)]
    fn erase_dead_linalg_op(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId) -> bool {
        let b = &*rw.body;
        if !b.has(op, Trait::LinalgOp) || !b[op].operands().iter().any(|v| Lg::is_memref(&b[*v].ty) && Lg::dims(&b[*v].ty).is_some_and(|d| d.contains(&0))) {
            return false;
        }
        rw.erase_op(op);
        true
    }

    #[rewrite(tensor::CastOp)]
    fn fold_tensor_cast_consumer_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CastOp<'a>) -> bool {
        let b = &*rw.body;
        if !b.cast_into_producer(op) {
            return false;
        }
        let src = b[op].operands()[0];
        let Some(l) = b.def_op(src).filter(|l| b.has(*l, Trait::LinalgOp)) else { return false };
        let (Some(inits), Def::Result(_, n)) = (b.dps_inits(l), b[src].def) else { return false };
        if b[op].parent != b[l].parent {
            return false;
        }
        let n = n as usize;
        let (rt, old) = (b[b[op].results[0]].ty.clone(), b[src].ty.clone());
        let mut operands = b[l].operands();
        let mut types = b.types(&b[l].results);
        types[n] = rt.clone();
        rw.set_before(l);
        operands[inits.start + n] = rw.tensor_cast(operands[inits.start + n], rt);
        let new = rw.clone_linalg(l, operands.to_vec(), &types);
        let mut results = rw.body[new].results.clone();
        let result = results[n];
        results[n] = rw.tensor_cast(result, old);
        rw.replace_op(l, &results);
        rw.replace_op(op, &[result]);
        true
    }

    #[rewrite(linalg::PackOp)]
    fn fold_tensor_cast_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::PackOp<'a>) -> bool {
        rw.relayout_cast(op)
    }

    #[rewrite(linalg::UnPackOp)]
    fn fold_tensor_cast_un_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::UnPackOp<'a>) -> bool {
        rw.relayout_cast(op)
    }

    #[rewrite(_)]
    fn infer_static_shape_of_operands(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId) -> bool {
        let b = &*rw.body;
        if !b.has(op, Trait::LinalgOp) || !b.pure_tensor(op) {
            return false;
        }
        let (Some(maps), Some(inits)) = (b.indexing_maps(op), b.dps_inits(op)) else { return false };
        if !maps.iter().all(Lg::projected_permutation) {
            return false;
        }
        let operands = b[op].operands();
        let mut known: Vec<(u32, i64)> = Vec::new();
        for (v, m) in operands.iter().zip(&maps) {
            if Lg::is_scalar(&b[*v].ty) {
                continue;
            }
            for (s, e) in Lg::dims(&b[*v].ty).unwrap_or_default().into_iter().zip(&m.results) {
                if let AffineExpr::Dim(d) = e
                    && s != Dim::DYNAMIC
                    && !known.iter().any(|k| k.0 == *d)
                {
                    known.push((*d, s));
                }
            }
        }
        let mut casts: Vec<Option<Type<'_>>> = Vec::new();
        let mut types = Vec::new();
        for (k, (v, m)) in operands.iter().zip(&maps).enumerate() {
            let t = b[*v].ty.clone();
            if Lg::is_scalar(&t) {
                casts.push(None);
                continue;
            }
            let dims = Lg::dims(&t).unwrap_or_default();
            let init = inits.contains(&k);
            if init && !dims.contains(&Dim::DYNAMIC) {
                types.push(t);
                casts.push(None);
                continue;
            }
            let mut need = false;
            let shape: Vec<i64> = dims
                .iter()
                .zip(&m.results)
                .map(|(s, e)| match (s, e) {
                    (&Dim::DYNAMIC, AffineExpr::Dim(d)) => known.iter().find(|k| k.0 == *d).map_or(Dim::DYNAMIC, |k| {
                        need = true;
                        k.1
                    }),
                    _ => *s,
                })
                .collect();
            let nt = Lg::with_dims(&t, &shape);
            casts.push(need.then(|| nt.clone()));
            if init {
                types.push(nt);
            }
        }
        if casts.iter().all(Option::is_none) {
            return false;
        }
        rw.set_before(op);
        let mut new_ops = Vec::new();
        for (v, c) in operands.into_iter().zip(casts) {
            new_ops.push(match c {
                Some(t) => rw.tensor_cast(v, t),
                None => v,
            });
        }
        let new = rw.clone_linalg(op, new_ops, &types);
        let mut repl = Vec::new();
        for (o, n) in rw.body[op].results.clone().into_iter().zip(rw.body[new].results.clone()) {
            let ot = rw.body[o].ty.clone();
            repl.push(if rw.body[n].ty != ot { rw.tensor_cast(n, ot) } else { n });
        }
        rw.replace_op(op, &repl);
        true
    }

    #[rewrite(linalg_hand::Broadcast)]
    fn erase_identity_broadcast_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Broadcast<'a>) -> bool {
        rw.erase_identity(op)
    }

    #[rewrite(linalg_hand::Broadcast)]
    fn fold_broadcasts<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Broadcast<'a>) -> bool {
        let b = &*rw.body;
        let (input, init) = (b[op].operands()[0], b[op].operands()[1]);
        let Some(d) = b.def_of::<linalg_hand::Broadcast>(input) else { return false };
        let dims = b.dense_i64(op, "dimensions");
        let rank = Lg::dims(&b[init].ty).map_or(0, |d| d.len()) as i64;
        let map: Vec<i64> = (0..rank).filter(|x| !dims.contains(x)).collect();
        let mut folded = dims.clone();
        folded.extend(b.dense_i64(d, "dimensions").into_iter().map(|x| map[x as usize]));
        folded.sort_unstable();
        let src = b[d].operands()[0];
        rw.set_before(op);
        let r = rw.broadcast(src, init, &folded);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg_hand::Broadcast)]
    fn fold_broadcast_splat_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Broadcast<'a>) -> bool {
        rw.splat_through(op, true)
    }

    #[rewrite(linalg_hand::Transpose)]
    fn fold_transpose_splat_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        rw.splat_through(op, false)
    }

    #[rewrite(linalg_hand::Copy)]
    fn erase_self_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: linalg_hand::Copy<'a>) -> bool {
        let b = &*rw.body;
        if c.inputs != c.outputs {
            return false;
        }
        if b.pure_buffer(op) {
            rw.erase_op(op);
        } else {
            rw.replace_op(op, &c.inputs);
        }
        true
    }

    #[rewrite(tensor::ConcatOp)]
    fn fold_concats_of_fill<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ConcatOp<'a>) -> bool {
        let b = &*rw.body;
        let ins = &b[op].operands();
        let Some(first) = ins.first().and_then(|v| b.def_of::<linalg_hand::Fill>(*v)) else { return false };
        let value = b[first].operands()[0];
        let mut outs = vec![b[first].operands()[1]];
        for v in &ins[1..] {
            let Some(f) = b.def_of::<linalg_hand::Fill>(*v).filter(|f| b.same_fold_result(b[*f].operands()[0], value)) else { return false };
            outs.push(b[f].operands()[1]);
        }
        let Some(dim) = b[op].get("dim") else { return false };
        let Some(ty) = Lg::int(Some(&dim)).and_then(|d| b.concat_type(&outs, d as usize)) else { return false };
        rw.set_before(op);
        let c = { let o_: &[ValueId] = &outs; rw.emit(tensor::ConcatOp { inputs: o_[0..].to_vec(), dim, inputs_ty: rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
        let c = rw.body[c].results[0];
        let f = rw.fill(value, c);
        rw.replace_op(op, &f);
        true
    }

    #[rewrite(linalg_hand::Copy)]
    fn fold_fill_with_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Copy<'a>) -> bool {
        let b = &*rw.body;
        let (input, output) = (b[op].operands()[0], b[op].operands()[1]);
        let (from, into) = (b.def_of::<linalg_hand::Fill>(input).map(|f| b[f].operands()[0]), b.def_of::<linalg_hand::Fill>(output).map(|f| b[f].operands()[1]));
        rw.set_before(op);
        let r = match (from, into) {
            (Some(value), _) => rw.fill(value, output),
            (None, Some(init)) => rw.copy(input, init),
            _ => return false,
        };
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(tensor::ExtractOp)]
    fn fold_fill_with_tensor_extract<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(f) = b.def_of::<linalg_hand::Fill>(b[op].operands()[0]) else { return false };
        let v = b[f].operands()[0];
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(linalg::PackOp)]
    fn fold_fill_with_pack<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::PackOp<'a>) -> bool {
        let b = &*rw.body;
        let p = Relayout::of(b, op);
        let Some(f) = b.def_of::<linalg_hand::Fill>(p.source) else { return false };
        let value = b[f].operands()[0];
        if p.padding.is_some_and(|pad| !b.same_int_or_value(Ofr::V(pad), Ofr::V(value))) || b.uses_len(p.dest) != 1 {
            return false;
        }
        rw.set_before(op);
        let r = rw.fill(value, p.dest);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(tensor::PadOp)]
    fn fold_fill_with_pad<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let Some(f) = b.def_of::<linalg_hand::Fill>(src) else { return false };
        let Some(value) = b.constant_padding(op).filter(|v| *v == b[f].operands()[0]) else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        let Some(dims) = Lg::dims(&rt) else { return false };
        let [low, high] = b.pad_lists(op);
        rw.set_before(op);
        let sum = AffineMap { dims: 3, syms: 0, results: vec![AffineExpr::Dim(0).add(AffineExpr::Dim(1)).add(AffineExpr::Dim(2))] };
        let mut sizes = Vec::new();
        for (i, d) in dims.iter().enumerate() {
            if *d != Dim::DYNAMIC {
                sizes.push(Ofr::C(*d));
                continue;
            }
            let k = rw.emit(arith::Constant { value: Attribute::index(i as i64), result: Type::Index, ..Default::default() });
            let k = rw.body[k].results[0];
            let dim = rw.emit_or_fold(tensor::DimOp { source: src, index: k, source_ty: rw.body[src].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() })[0];
            sizes.push(rw.composed_folded_apply(sum.clone(), &[Ofr::V(dim), low[i], high[i]]));
        }
        let empty = rw.empty(&sizes, rt.element_type().clone());
        let mut r = rw.fill(value, empty)[0];
        if rw.body[r].ty != rt {
            r = rw.tensor_cast(r, rt);
        }
        rw.replace_op(op, &[r]);
        true
    }

    #[rewrite(tensor::CollapseShapeOp)]
    fn fold_fill_with_collapse<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: tensor::CollapseShapeOp<'a>) -> bool {
        rw.fill_reshape(op, &|src, src_ty| alloc::boxed::Box::new(tensor::CollapseShapeOp { src, src_ty, ..c.clone() }))
    }

    #[rewrite(tensor::ExpandShapeOp)]
    fn fold_fill_with_expand<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, e: tensor::ExpandShapeOp<'a>) -> bool {
        rw.fill_reshape(op, &|src, src_ty| alloc::boxed::Box::new(tensor::ExpandShapeOp { src, src_ty, ..e.clone() }))
    }

    #[rewrite(tensor::InsertSliceOp)]
    fn fold_insert_pad_into_fill<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::InsertSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(pad) = b.def_of::<tensor::PadOp>(b[op].operands()[0]) else { return false };
        let rank = |v: ValueId| Lg::dims(&b[v].ty).map_or(0, |d| d.len());
        let flat = |o: OpId| ["static_offsets", "static_sizes", "static_strides"].map(|n| b.dense_i64(o, n));
        if rank(b[op].results[0]) != rank(b[op].operands()[0]) {
            return false;
        }
        let [io, is, it] = flat(op);
        let mut first = b[op].operands()[1];
        while let Some(prev) = b.def_of::<tensor::InsertSliceOp>(first) {
            if rank(b[prev].results[0]) != rank(b[prev].operands()[0]) {
                return false;
            }
            let [po, ps, pt] = flat(prev);
            let disjoint = (0..rank(b[prev].results[0])).any(|i| {
                if [io[i], is[i], it[i], po[i], ps[i], pt[i]].contains(&Dim::DYNAMIC) {
                    return false;
                }
                let (pe, ne) = (po[i] + (ps[i] - 1) * pt[i], io[i] + (is[i] - 1) * it[i]);
                pe < io[i] || ne < po[i]
            });
            if !disjoint {
                break;
            }
            first = b[prev].operands()[1];
        }
        let Some(fill) = b.def_of::<linalg_hand::Fill>(first) else { return false };
        if b.constant_padding(pad) != Some(b[fill].operands()[0]) {
            return false;
        }
        let [low, _] = b.pad_lists(pad);
        let [offsets, _, strides] = b.slice_lists(op);
        let (psrc, dst, _rt) = (b[pad].operands()[0], b[op].operands()[1], b[b[op].results[0]].ty.clone());
        let pdims = Lg::dims(&b[psrc].ty).unwrap_or_default();
        rw.set_before(op);
        let add = AffineMap { dims: 0, syms: 2, results: vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1))] };
        let mut new_offsets = Vec::new();
        for (l, o) in low.iter().zip(&offsets) {
            new_offsets.push(rw.composed_folded_apply(add.clone(), &[*l, *o]));
        }
        let mut sizes = Vec::new();
        for (i, d) in pdims.iter().enumerate() {
            sizes.push(if *d == Dim::DYNAMIC { Ofr::V(rw.tensor_dim(psrc, i)) } else { Ofr::C(*d) });
        }
        rw.replace_by(op, crate::patterns::slice::insert_slice(&rw.body, psrc, dst, &[new_offsets, sizes, strides]));
        true
    }

    #[rewrite(linalg_hand::Transpose)]
    fn fold_fill_with_transpose<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        let b = &*rw.body;
        let Some(f) = b.def_of::<linalg_hand::Fill>(b[op].operands()[0]) else { return false };
        let (value, init) = (b[f].operands()[0], b[op].operands()[1]);
        rw.set_before(op);
        let r = rw.fill(value, init);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg_hand::Generic)]
    fn erase_identity_generic_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Generic<'a>) -> bool {
        rw.erase_identity(op)
    }

    #[rewrite(linalg::PackOp)]
    fn canonicalize_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::PackOp<'a>) -> bool {
        rw.pack_canonicalize(op)
    }

    #[rewrite(linalg_hand::Transpose)]
    fn fold_transpose_with_transpose<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        let b = &*rw.body;
        let Some(d) = b.def_of::<linalg_hand::Transpose>(b[op].operands()[0]) else { return false };
        let folded = Lg::permute(&b.dense_i64(d, "permutation"), &b.dense_i64(op, "permutation"));
        let (input, init) = (b[d].operands()[0], b[op].operands()[1]);
        rw.set_before(op);
        let r = rw.transpose(input, init, &folded);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg_hand::Transpose)]
    fn swap_transpose_with_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        let b = &*rw.body;
        let input = b[op].operands()[0];
        let Some(bc) = b.def_of::<linalg_hand::Broadcast>(input).filter(|_| b.uses_len(input) == 1) else { return false };
        let (dims, perm) = (b.dense_i64(bc, "dimensions"), b.dense_i64(op, "permutation"));
        let result_perm = Lg::drop_dims(&perm, &dims);
        let inv = Lg::invert(&perm);
        let result_dims: Vec<i64> = dims.iter().map(|d| inv[*d as usize]).collect();
        let (src, init) = (b[bc].operands()[0], b[op].operands()[1]);
        let (shape, elem) = (Lg::dims(&b[src].ty).unwrap_or_default(), b[src].ty.element_type().clone());
        rw.set_before(op);
        let mut sizes = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            sizes.push(if *d == Dim::DYNAMIC { Ofr::V(rw.tensor_dim(src, i)) } else { Ofr::C(*d) });
        }
        let empty = rw.empty(&Lg::permute(&sizes, &result_perm), elem);
        let t = rw.transpose(src, empty, &result_perm)[0];
        let r = rw.broadcast(t, init, &result_dims);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg::UnPackOp)]
    fn canonicalize_un_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::UnPackOp<'a>) -> bool {
        rw.unpack_canonicalize(op)
    }
}

impl LinalgCanon {
    fn fold<'a>(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: LinalgFold) -> Fold<'a> {
        match kind {
            LinalgFold::Transpose => {
                let input = b[op].operands()[0];
                let p = b.dense_i64(op, "permutation");
                if Lg::is_tensor(&b[input].ty) && Lg::is_identity(&p) { Folded::Value(input).into() } else { Fold::Failed }
            }
            LinalgFold::Index => {
                let ranges = b.parent_op(op).filter(|p| b.has(*p, Trait::LinalgOp)).and_then(|p| b.static_loop_ranges(p));
                match (ranges, Lg::int(b[op].get("dim").as_ref())) {
                    (Some(r), Some(d)) if r.get(d as usize) == Some(&1) => Folded::Attr(Attribute::index(0)).into(),
                    _ => Fold::Failed,
                }
            }
            LinalgFold::Pack | LinalgFold::Unpack if !b[op].results.is_empty() => {
                let rt = b[b[op].results[0]].ty.clone();
                let Some(k) = c[0].as_ref().and_then(|a| Const::try_from(a).ok()).filter(|k| k.elements && k.is_splat()) else { return Fold::Failed };
                let pad = Relayout::of(b, op).padding.and_then(|_| c[2].as_ref());
                if !Lg::static_shape(&rt) || pad.is_some_and(|p| Const::try_from(p).ok().is_none_or(|p| p.values != k.values || &p.ty != k.ty.element_type())) {
                    return Fold::Failed;
                }
                Folded::Attr(Const { ty: rt, ..k }.into()).into()
            }
            LinalgFold::Structured | LinalgFold::Softmax => {
                if b.fold_memref_cast(op, None) { Fold::InPlace } else { Fold::Failed }
            }
            _ => Fold::Failed,
        }
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(EraseDeadLinalgOp).add(FoldTensorCastConsumerOp).add(FoldTensorCastPackOp).add(FoldTensorCastUnPackOp).add(InferStaticShapeOfOperands);
        set.add(EraseIdentityBroadcastOp).add(FoldBroadcasts).add(FoldBroadcastSplatConstant);
        set.add(EraseSelfCopy);
        set.add(FoldConcatsOfFill).add(FoldFillWithCopy).add(FoldFillWithTensorExtract).add(FoldFillWithPack).add(FoldFillWithPad);
        set.add(FoldFillWithCollapse).add(FoldFillWithExpand).add(FoldInsertPadIntoFill).add(FoldFillWithTranspose);
        set.add(EraseIdentityGenericOp);
        set.add(CanonicalizePackOp);
        set.add(FoldTransposeWithTranspose).add(FoldTransposeSplatConstant).add(SwapTransposeWithBroadcast);
        set.add(CanonicalizeUnPackOp);
    }
}
