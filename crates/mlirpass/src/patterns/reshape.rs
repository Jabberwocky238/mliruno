use mlirformat::interfaces::types::Ofr;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, Attribute, Dim, ShapedKind, Type};

use crate::{Body, Fold, Folded, MemrefLayout, OpId, Pattern, Rewriter, ValueId};
use mlirformat::Const;

impl<'a> Body<'a> {
    pub fn dense_i64(&self, op: OpId, name: &str) -> Vec<i64> {
        self[op].get(name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
    }

    pub fn ints(&self, op: OpId, name: &str) -> Vec<i64> {
        self[op].get(name).as_ref().and_then(Attribute::int_values).unwrap_or_default()
    }

    pub fn ofr_int(&self, o: Ofr) -> Option<i64> {
        match o {
            Ofr::C(c) => Some(c),
            Ofr::V(v) => self.const_index(v),
        }
    }
}

pub type Reassoc = Vec<Vec<i64>>;

#[derive(Clone, Copy)]
struct Range {
    l: i64,
    r: i64,
}

impl Range {
    fn within(self, n: i64) -> bool {
        self.l >= 0 && self.r <= n - 1
    }

    fn full(self) -> Vec<i64> {
        (self.l..=self.r).collect()
    }

    fn non_overlapping(self, o: Range) -> Vec<i64> {
        if self.r < o.l {
            let mut v = self.full();
            v.extend(o.full());
            return v;
        }
        let mut v: Vec<i64> = (self.l.min(o.l)..self.l.max(o.l)).collect();
        let (rs, re) = (self.r.min(o.r) + 1, self.r.max(o.r));
        if rs < re {
            v.extend(rs..=re);
        }
        v
    }
}

pub struct Reshape;

impl Reshape {
    pub fn attr<'a>(r: &Reassoc) -> Attribute<'a> {
        let int = |x: &i64| Attribute::Int { lit: mlirformat::Str::Owned(format!("{x}")), ty: None };
        Attribute::Array(r.iter().map(|g| Attribute::Array(g.iter().map(int).collect())).collect())
    }

    pub fn compose(producer: &Reassoc, consumer: &Reassoc) -> Option<Reassoc> {
        if producer.len() == consumer.len() {
            return None;
        }
        let (p, c) = if producer.len() < consumer.len() { (consumer, producer) } else { (producer, consumer) };
        if c.is_empty() {
            return Some(Vec::new());
        }
        if p.len() != c.iter().map(Vec::len).sum::<usize>() {
            return None;
        }
        Some(c.iter().map(|g| g.iter().flat_map(|i| p[*i as usize].iter().copied()).collect()).collect())
    }

    fn range_for_dynamic(src: &[i64], start: i64, greedy: bool) -> Option<Range> {
        let n = src.len() as i64;
        let mut it = Range { l: start, r: start };
        let mut res = None;
        while it.within(n) {
            if src[it.r as usize] == Dim::DYNAMIC {
                res = Some(it);
                break;
            }
            it.r += 1;
        }
        let mut res = res?;
        if greedy {
            res.r = n - 1;
        }
        Some(res)
    }

    fn range_for_size(src: &[i64], start: i64, target: i64, greedy: bool) -> Option<Range> {
        let n = src.len() as i64;
        let mut it = Range { l: start, r: start };
        let mut res = None;
        let mut prod: i64 = 1;
        while it.within(n) {
            let s = src[it.r as usize];
            if s == Dim::DYNAMIC {
                prod = 1;
                it = Range { l: it.r + 1, r: it.r + 1 };
                continue;
            }
            prod = prod.wrapping_mul(s);
            while prod > target && it.l != it.r {
                prod /= src[it.l as usize];
                it.l += 1;
            }
            if prod == target {
                res = Some(it);
                break;
            }
            it.r += 1;
        }
        let mut res = res?;
        if greedy {
            it.r += 1;
            while it.within(n) && src[it.r as usize] == 1 {
                res = it;
                it.r += 1;
            }
        }
        Some(res)
    }

    fn ranges(src: &[i64], tgt: &[i64]) -> Option<Vec<Range>> {
        let n = src.len() as i64;
        let mut out: Vec<Range> = Vec::new();
        let mut prev: Option<i64> = None;
        let mut s = 0i64;
        for (t, ts) in tgt.iter().enumerate() {
            let greedy = t == tgt.len() - 1;
            let r = if *ts == Dim::DYNAMIC { Self::range_for_dynamic(src, s, greedy) } else { Self::range_for_size(src, s, *ts, greedy) };
            let r = r.filter(|r| r.l >= 0 && r.l <= r.r && r.within(n))?;
            if r.l > s {
                if prev != Some(Dim::DYNAMIC) {
                    return None;
                }
                out.last_mut()?.r = r.l - 1;
            }
            prev = Some(*ts);
            s = r.r + 1;
            out.push(r);
        }
        if out.last()?.r < n - 1 {
            return None;
        }
        Some(out)
    }

    fn ranges_reversed(src: &[i64], tgt: &[i64]) -> Option<Vec<Range>> {
        let rs: Vec<i64> = src.iter().rev().copied().collect();
        let rt: Vec<i64> = tgt.iter().rev().copied().collect();
        let n = src.len() as i64;
        let mut out: Vec<Range> = Self::ranges(&rs, &rt)?.into_iter().map(|r| Range { l: n - 1 - r.r, r: n - 1 - r.l }).collect();
        out.reverse();
        Some(out)
    }

    pub fn for_collapse(src: &[i64], tgt: &[i64]) -> Option<Reassoc> {
        if src.len() <= tgt.len() {
            return None;
        }
        if tgt.is_empty() {
            return src.iter().all(|s| *s == 1 || *s == Dim::DYNAMIC).then(Vec::new);
        }
        let fwd = Self::ranges(src, tgt)?;
        let rev = Self::ranges_reversed(src, tgt)?;
        if fwd.len() != tgt.len() || rev.len() != tgt.len() {
            return None;
        }
        let mut out = Vec::new();
        for (f, r) in fwd.iter().zip(&rev) {
            if f.non_overlapping(*r).iter().any(|i| src[*i as usize] != 1) {
                return None;
            }
            out.push(f.full());
        }
        Some(out)
    }

    fn non_identity(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.kind == ShapedKind::MemRef && !s.identity_layout())
    }

    fn rank(t: &Type<'_>) -> usize {
        t.shape().map_or(0, <[Dim]>::len)
    }
}

impl<'a> Body<'a> {
    pub fn reassociation(&self, op: OpId) -> Reassoc {
        self[op].get("reassociation").as_ref().map(reassoc_of).unwrap_or_default()
    }

    pub fn mixed_output_shape(&self, op: OpId) -> Vec<Ofr> {
        let dynamic_operands = self[op].operands();
        let mut dynamic = dynamic_operands[1..].iter();
        self.dense_i64(op, "static_output_shape").into_iter().map(|s| if s == Dim::DYNAMIC { Ofr::V(*dynamic.next().expect("dynamic")) } else { Ofr::C(s) }).collect()
    }

    /// Folds the `dialect` reshape `op` (an expand, `expand`, or a collapse) of a constant or of its inverse
    pub fn fold_reshape(&mut self, op: OpId, dialect: Shapes, expand: bool, src_const: Option<&Attribute<'a>>) -> Fold<'a> {
        let (src, res) = (self[op].operands()[0], self[op].results[0]);
        if self[src].ty == self[res].ty {
            return Folded::Value(src).into();
        }
        let static_res = self[res].ty.dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC));
        if let Some(c) = src_const.and_then(|a| Const::try_from(a).ok()).filter(|c| c.elements && static_res) {
            return Folded::Attr(Const { ty: self[res].ty.clone(), ..c }.into()).into();
        }
        let inverse = if expand { dialect.collapse_of(self, src) } else { dialect.expand_of(self, src) };
        let Some(p) = inverse else { return Fold::Failed };
        let psrc = self[p].operands()[0];
        if self[psrc].ty != self[res].ty {
            return Fold::Failed;
        }
        let shape = self[psrc].ty.dims().unwrap_or_default();
        let dynamic = |s: &[i64]| s.iter().filter(|x| **x == Dim::DYNAMIC).count();
        if dynamic(&shape) < 2 {
            return Folded::Value(psrc).into();
        }
        let r = self.reassociation(op);
        if r != self.reassociation(p) {
            return Fold::Failed;
        }
        if Reshape::rank(&self[psrc].ty) < Reshape::rank(&self[self[p].results[0]].ty) {
            return Folded::Value(psrc).into();
        }
        if r.iter().all(|g| g.first().is_none_or(|f| dynamic(&shape[*f as usize..*f as usize + g.len()]) < 2)) {
            return Folded::Value(psrc).into();
        }
        Fold::Failed
    }
}

impl<'a> Rewriter<'_, 'a> {
    fn index_mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.put(arith::MulI { lhs: a, rhs: b, overflow_flags: Some(Attribute::dialect("arith.overflow", "<nsw>")), result: Type::Index, ..Default::default() })
    }
}

/// Whose reshape ops a reshape pattern works on
#[derive(Clone, Copy)]
pub enum Shapes {
    Tensor,
    Memref,
}

type BoxedOp<'a> = alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;

impl Shapes {
    /// The key of the dialect's collapse_shape struct
    fn collapse_key(self) -> core::any::TypeId {
        match self {
            Shapes::Tensor => crate::op_key!(mlirformat::tensor::CollapseShapeOp),
            Shapes::Memref => crate::op_key!(mlirformat::memref::CollapseShapeOp),
        }
    }

    /// The key of the dialect's expand_shape struct
    fn expand_key(self) -> core::any::TypeId {
        match self {
            Shapes::Tensor => crate::op_key!(mlirformat::tensor::ExpandShapeOp),
            Shapes::Memref => crate::op_key!(mlirformat::memref::ExpandShapeOp),
        }
    }

    /// The collapse that defines `v`
    fn collapse_of(self, b: &Body<'_>, v: ValueId) -> Option<OpId> {
        use mlirformat::{memref, tensor};
        match self {
            Shapes::Tensor => b.def_of::<tensor::CollapseShapeOp>(v),
            Shapes::Memref => b.def_of::<memref::CollapseShapeOp>(v),
        }
    }

    /// The expand that defines `v`
    fn expand_of(self, b: &Body<'_>, v: ValueId) -> Option<OpId> {
        use mlirformat::{memref, tensor};
        match self {
            Shapes::Tensor => b.def_of::<tensor::ExpandShapeOp>(v),
            Shapes::Memref => b.def_of::<memref::ExpandShapeOp>(v),
        }
    }

    fn collapse<'a>(self, b: &Body<'a>, src: ValueId, r: &Reassoc, ty: Type<'a>) -> BoxedOp<'a> {
        use alloc::boxed::Box;
        use mlirformat::{memref, tensor};
        let st = b[src].ty.clone();
        match self {
            Shapes::Tensor => Box::new(tensor::CollapseShapeOp { src, reassociation: Reshape::attr(r), src_ty: st, result: ty, ..Default::default() }),
            Shapes::Memref => Box::new(memref::CollapseShapeOp { src, reassociation: Reshape::attr(r), src_ty: st, result: ty, ..Default::default() }),
        }
    }

    /// The expand of `src` by `r` to the `shape` of a `ty`
    pub fn expand<'a>(self, b: &Body<'a>, src: ValueId, r: &Reassoc, shape: &[Ofr], ty: Type<'a>) -> BoxedOp<'a> {
        use alloc::boxed::Box;
        use mlirformat::{memref, tensor};
        let mut dynamic = Vec::new();
        let mut statics = Vec::new();
        for s in shape {
            match s {
                Ofr::C(c) => statics.push(*c),
                Ofr::V(v) => {
                    dynamic.push(*v);
                    statics.push(Dim::DYNAMIC);
                }
            }
        }
        let st = b[src].ty.clone();
        let (r, statics) = (Reshape::attr(r), Attribute::dense_i64(&statics));
        match self {
            Shapes::Tensor => Box::new(tensor::ExpandShapeOp { src, output_shape: dynamic, reassociation: r, static_output_shape: statics, src_ty: st, output_shape_ty: Type::Index, result: ty, ..Default::default() }),
            Shapes::Memref => Box::new(memref::ExpandShapeOp { src, output_shape: dynamic, reassociation: r, static_output_shape: statics, src_ty: st, output_shape_ty: Type::Index, result: ty, ..Default::default() }),
        }
    }

    fn cast<'a>(self, b: &Body<'a>, src: ValueId, ty: Type<'a>) -> BoxedOp<'a> {
        use alloc::boxed::Box;
        use mlirformat::{memref, tensor};
        let st = b[src].ty.clone();
        match self {
            Shapes::Tensor => Box::new(tensor::CastOp { source: src, source_ty: st, dest: ty, ..Default::default() }),
            Shapes::Memref => Box::new(memref::CastOp { source: src, source_ty: st, dest: ty, ..Default::default() }),
        }
    }
}

pub struct ComposeReassociative {
    pub name: &'static str,
    pub dialect: Shapes,
    pub expand: bool,
}

impl Pattern for ComposeReassociative {
    fn name(&self) -> &str {
        self.name
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(if self.expand { self.dialect.expand_key() } else { self.dialect.collapse_key() })
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let v = b[op].operands()[0];
        let Some(s) = (if self.expand { self.dialect.expand_of(b, v) } else { self.dialect.collapse_of(b, v) }) else { return false };
        let res = b[op].results[0];
        if Reshape::non_identity(&b[b[s].operands()[0]].ty) || Reshape::non_identity(&b[b[op].operands()[0]].ty) || Reshape::non_identity(&b[res].ty) {
            return false;
        }
        let Some(r) = Reshape::compose(&b.reassociation(s), &b.reassociation(op)) else { return false };
        let ty = b[res].ty.clone();
        let src = b[s].operands()[0];
        let new = if self.expand { self.dialect.expand(b, src, &r, &b.mixed_output_shape(op), ty) } else { self.dialect.collapse(b, src, &r, ty) };
        rw.replace_box(op, new);
        true
    }
}

pub struct ComposeCollapseOfExpand {
    pub name: &'static str,
    pub dialect: Shapes,
}

impl Pattern for ComposeCollapseOfExpand {
    fn name(&self) -> &str {
        self.name
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(self.dialect.collapse_key())
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let Some(e) = self.dialect.expand_of(b, b[op].operands()[0]) else { return false };
        let src = b[e].operands()[0];
        let (st, rt) = (b[src].ty.clone(), b[b[op].results[0]].ty.clone());
        if Reshape::non_identity(&b[b[op].operands()[0]].ty) || Reshape::non_identity(&st) || Reshape::non_identity(&b[b[e].results[0]].ty) {
            return false;
        }
        let (sr, rr) = (Reshape::rank(&st), Reshape::rank(&rt));
        if st == rt {
            return false;
        }
        let (higher, lower) = if sr > rr { (b.reassociation(e), b.reassociation(op)) } else { (b.reassociation(op), b.reassociation(e)) };
        let mut at = 0;
        let mut composed: Reassoc = Vec::new();
        for low in &lower {
            let Some(&last) = low.last() else { return false };
            let mut group = Vec::new();
            while at < higher.len() {
                let right = *higher[at].last().expect("non-empty");
                if right > last {
                    return false;
                }
                group.push(at as i64);
                at += 1;
                if right == last {
                    break;
                }
            }
            composed.push(group);
        }
        if sr > rr {
            let new = self.dialect.collapse(rw.body, src, &composed, rt);
            rw.replace_box(op, new);
        } else if sr < rr {
            let orig = b.mixed_output_shape(e);
            let groups = b.reassociation(op);
            rw.set_before(op);
            let mut shape = Vec::new();
            for g in groups {
                let mut statics = 1i64;
                let mut dynamic = Vec::new();
                for i in g {
                    match rw.body.ofr_int(orig[i as usize]) {
                        Some(c) => statics = statics.wrapping_mul(c),
                        None => dynamic.push(orig[i as usize]),
                    }
                }
                if dynamic.is_empty() {
                    shape.push(Ofr::C(statics));
                    continue;
                }
                let val = |o: &Ofr| if let Ofr::V(v) = o { *v } else { unreachable!() };
                let mut acc = val(&dynamic[0]);
                for v in &dynamic[1..] {
                    acc = rw.index_mul(acc, val(v));
                }
                if statics != 1 {
                    let k = rw.emit(arith::Constant { value: Attribute::index(statics), result: Type::Index, ..Default::default() });
                    let k = rw.body[k].results[0];
                    acc = rw.index_mul(acc, k);
                }
                shape.push(Ofr::V(acc));
            }
            let new = self.dialect.expand(rw.body, src, &composed, &shape, rt);
            rw.replace_box(op, new);
        } else {
            let new = self.dialect.cast(rw.body, src, rt);
                rw.replace_box(op, new);
        }
        true
    }
}

pub struct ComposeExpandOfCollapse {
    pub name: &'static str,
    pub dialect: Shapes,
}

impl ComposeExpandOfCollapse {
    fn find(src_r: &Reassoc, res_r: &Reassoc, src: &[i64], res: &[i64]) -> Option<Reassoc> {
        if src_r.is_empty() {
            return Reshape::for_collapse(src, res);
        }
        let dynamic = |s: &[i64]| s.iter().filter(|x| **x == Dim::DYNAMIC).count();
        let mut out = Vec::new();
        for (si, ri) in src_r.iter().zip(res_r) {
            let (sf, rf) = (si[0] as usize, ri[0] as usize);
            let (ss, rs) = (&src[sf..sf + si.len()], &res[rf..rf + ri.len()]);
            if dynamic(ss) >= 2 && dynamic(rs) >= 2 {
                return None;
            }
            if ss.len() == rs.len() {
                if ss != rs {
                    return None;
                }
                out.extend((0..ss.len()).map(|k| vec![(sf + k) as i64]));
                continue;
            }
            for g in Reshape::for_collapse(ss, rs)? {
                out.push(g.iter().map(|i| i + sf as i64).collect());
            }
        }
        Some(out)
    }
}

impl Pattern for ComposeExpandOfCollapse {
    fn name(&self) -> &str {
        self.name
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(self.dialect.expand_key())
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let Some(c) = self.dialect.collapse_of(b, b[op].operands()[0]) else { return false };
        let src = b[c].operands()[0];
        let (st, rt) = (b[src].ty.clone(), b[b[op].results[0]].ty.clone());
        if Reshape::non_identity(&b[b[op].operands()[0]].ty) || Reshape::non_identity(&st) || Reshape::non_identity(&b[b[c].results[0]].ty) {
            let fixed = st.dims().is_some_and(|d| d.iter().all(|x| *x != Dim::DYNAMIC));
            if fixed && crate::memref_cast_compatible(&st, &rt) {
                let new = self.dialect.cast(rw.body, src, rt);
                rw.replace_box(op, new);
                return true;
            }
            return false;
        }
        let (sr, rr) = (Reshape::rank(&st), Reshape::rank(&rt));
        if sr == rr {
            return false;
        }
        let (src_r, res_r) = (b.reassociation(c), b.reassociation(op));
        let (ss, rs) = (st.dims().unwrap_or_default(), rt.dims().unwrap_or_default());
        if sr > rr {
            let Some(composed) = Self::find(&src_r, &res_r, &ss, &rs) else { return false };
            let new = self.dialect.collapse(rw.body, src, &composed, rt);
            rw.replace_box(op, new);
            return true;
        }
        let Some(composed) = Self::find(&res_r, &src_r, &rs, &ss) else { return false };
        let shape = b.mixed_output_shape(op);
        let new = self.dialect.expand(rw.body, src, &composed, &shape, rt);
            rw.replace_box(op, new);
        true
    }
}

/// The groups of a reshape's `reassociation` attribute
pub fn reassoc_of(a: &Attribute<'_>) -> Reassoc {
    let int = |a: &Attribute<'_>| if let Attribute::Int { lit, .. } = a { lit.parse().ok() } else { None };
    match a {
        Attribute::Array(gs) => gs.iter().map(|g| if let Attribute::Array(xs) = g { xs.iter().filter_map(int).collect() } else { Vec::new() }).collect(),
        _ => Vec::new(),
    }
}
