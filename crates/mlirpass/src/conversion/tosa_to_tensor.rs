//! `tosa-to-tensor` (upstream `TosaToTensor.cpp`): `tosa.reshape` as a collapse and an expansion,
//! `tosa.slice` as `tensor.extract_slice`, `tosa.pad` as `tensor.pad`, `tosa.concat` as inserts
//! into a `tensor.empty`
//!
//! Upstream's type converter only makes unsigned integers signless; the reshape's result takes
//! the signless type and a `builtin.unrealized_conversion_cast` gives its users the old one where
//! it changes (the materialization upstream inserts). Ops upstream made and folded at once
//! (`createOrFold`) are folded here where the fold is plain (a cast to its own type, the dim of
//! a static size, a reshape keeping its type): the conversion driver does not fold.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Dim, OpId, Shaped, ShapedKind, Signedness, Type, ValueId, SSA};
use mlirformat::{arith, builtin, tensor, tosa, Ofr};
use moremath::Executor;

use crate::dialects::Reshape;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait TosaTensorRegistry<'a>:
    mlirformat::Registry<'a> + Contains<tosa::ReshapeOp<'a>> + Contains<tosa::SliceOp<'a>> + Contains<tosa::PadOp<'a>> + Contains<tosa::ConcatOp<'a>> + Contains<tosa::ConstShapeOp<'a>> + Contains<tensor::ExpandShapeOp<'a>> + Contains<tensor::CollapseShapeOp<'a>> + Contains<tensor::PadOp<'a>> + Contains<tensor::EmptyOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::CastOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::ExtractSliceOp<'a>> + Contains<tensor::InsertSliceOp<'a>> + Contains<tensor::YieldOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::SubI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::DivSI<'a>> + Contains<builtin::UnrealizedConversionCast<'a>>
{
}

impl<'a, O> TosaTensorRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<tosa::ReshapeOp<'a>> + Contains<tosa::SliceOp<'a>> + Contains<tosa::PadOp<'a>> + Contains<tosa::ConcatOp<'a>> + Contains<tosa::ConstShapeOp<'a>> + Contains<tensor::ExpandShapeOp<'a>> + Contains<tensor::CollapseShapeOp<'a>> + Contains<tensor::PadOp<'a>> + Contains<tensor::EmptyOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::CastOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::ExtractSliceOp<'a>> + Contains<tensor::InsertSliceOp<'a>> + Contains<tensor::YieldOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::SubI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::DivSI<'a>> + Contains<builtin::UnrealizedConversionCast<'a>>
{
}

/// Upstream's type conversion: unsigned integers signless, in a tensor too
pub(super) fn signless<'a>(t: &Type<'a>) -> Type<'a> {
    let scalar = |t: &Type<'a>| match t {
        Type::Integer { signedness: Signedness::Unsigned, width } => Type::int(*width),
        t => t.clone(),
    };
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Tensor => Type::Shaped(Box::new(Shaped { elem: scalar(&s.elem).into(), ..*s.clone() })),
        t => scalar(t),
    }
}

fn with_shape<'a>(t: &Type<'a>, dims: &[i64]) -> Type<'a> {
    let Type::Shaped(s) = t else { return t.clone() };
    let shape = dims.iter().map(|d| if *d == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(*d) }).collect();
    Type::Shaped(Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: s.elem.clone(), extras: if s.shape.is_some() { s.extras.clone() } else { Vec::new() } }))
}

fn expanded_type<'a>(input: &Type<'a>, shape: &[i64]) -> Type<'a> {
    if shape.is_empty() {
        return with_shape(input, &[]);
    }
    let dims = input.dims();
    let fixed = dims.as_ref().is_some_and(|d| !d.contains(&Dim::DYNAMIC));
    let total: i64 = if fixed { dims.as_ref().map_or(1, |d| d.iter().product()) } else { -1 };
    let mut res: Vec<i64> = shape
        .iter()
        .map(|s| {
            if *s >= 0 {
                return *s;
            }
            if !fixed {
                return Dim::DYNAMIC;
            }
            let rest = -shape.iter().product::<i64>();
            if rest == 0 { 0 } else { total / rest }
        })
        .collect();
    if !fixed && !res.contains(&Dim::DYNAMIC) {
        res[0] = Dim::DYNAMIC;
    }
    with_shape(input, &res)
}

fn collapsed_type<'a>(lhs: &Type<'a>, rhs: &Type<'a>) -> Type<'a> {
    let (l, r) = (lhs.dims().unwrap_or_default(), rhs.dims().unwrap_or_default());
    if l.is_empty() || r.is_empty() {
        return with_shape(lhs, &[]);
    }
    if l.contains(&Dim::DYNAMIC) || r.contains(&Dim::DYNAMIC) {
        return with_shape(lhs, &[Dim::DYNAMIC]);
    }
    let mut out = Vec::new();
    let (mut li, mut ri) = (0, 0);
    while li < l.len() && ri < r.len() {
        let (mut rs, mut ls) = (r[ri], l[li]);
        while ls != rs && li < l.len() && ri < r.len() {
            if ls < rs {
                li += 1;
                if li < l.len() {
                    ls *= l[li];
                }
            } else {
                ri += 1;
                if ri < r.len() {
                    rs *= r[ri];
                }
            }
        }
        if ls == rs {
            out.push(ls);
        }
        ri += 1;
        li += 1;
    }
    with_shape(lhs, &out)
}

fn reassociation(src: &Type<'_>, dst: &Type<'_>) -> Vec<Vec<i64>> {
    let (s, d) = (src.dims().unwrap_or_default(), dst.dims().unwrap_or_default());
    if s.is_empty() || d.is_empty() {
        return Vec::new();
    }
    if s.contains(&Dim::DYNAMIC) || d.contains(&Dim::DYNAMIC) {
        return vec![(0..s.len() as i64).collect()];
    }
    let mut map = vec![Vec::new(); d.len()];
    let (mut si, mut di) = (0, 0);
    while si < s.len() && di < d.len() {
        let ds = d[di];
        let mut ss = s[si];
        while ss < ds && si < s.len() {
            map[di].push(si as i64);
            si += 1;
            ss *= s.get(si).copied().unwrap_or(1);
        }
        if ss == ds {
            map[di].push(si as i64);
            si += 1;
            if di == d.len() - 1 || d[di + 1] != 1 {
                while si < s.len() && s[si] == 1 {
                    map[di].push(si as i64);
                    si += 1;
                }
            }
        }
        di += 1;
    }
    map
}

/// What the lowerings build with, at the rewriter's insertion point
pub(super) struct B<'w, 'r, 'a, O> {
    pub(super) rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: TosaTensorRegistry<'a>> B<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn cidx(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        let ssa = self.rw.ssa();
        let c = ssa.defining_op(v).and_then(|d| ssa.get::<arith::Constant<'a>>(d))?;
        i64::try_from(Const::try_from(&c.value).ok()?.as_int()?.signed()).ok()
    }

    /// The values of the `tosa.const_shape` defining `v`
    pub(super) fn const_shape(&self, v: ValueId) -> Option<Vec<i64>> {
        let ssa = self.rw.ssa();
        let c = ssa.defining_op(v).and_then(|d| ssa.get::<tosa::ConstShapeOp<'a>>(d))?;
        let c = Const::try_from(&c.values).ok()?;
        let n = c.ty.element_count()?;
        (0..n).map(|i| c.at(i).int().map(|x| x.signed() as i64)).collect()
    }

    /// The size of `v`'s dim `k` (a constant where it is static)
    fn dim(&mut self, v: ValueId, k: usize) -> ValueId {
        if let Some(d) = self.ty(v).dims().and_then(|d| d.get(k).copied()).filter(|d| *d != Dim::DYNAMIC) {
            return self.cidx(d);
        }
        let index = self.cidx(k as i64);
        let source_ty = self.ty(v);
        self.rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: v, index, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    }

    /// `v` cast to `dest` (itself where it has that type)
    fn cast(&mut self, v: ValueId, dest: Type<'a>) -> ValueId {
        let source_ty = self.ty(v);
        if source_ty == dest {
            return v;
        }
        self.rw.put(tensor::CastOp::default(), tensor::CastOp::state(tensor::CastOpParts { source: v, source_ty, dest }, Vec::new(), None))
    }

    fn mixed_sizes(&mut self, v: ValueId) -> Vec<Ofr> {
        let dims = self.ty(v).dims().unwrap_or_default();
        (0..dims.len())
            .map(|i| {
                if dims[i] != Dim::DYNAMIC {
                    return Ofr::C(dims[i]);
                }
                let r = self.dim(v, i);
                self.const_index(r).map_or(Ofr::V(r), Ofr::C)
            })
            .collect()
    }

    fn value_of(&mut self, o: Ofr) -> ValueId {
        match o {
            Ofr::V(v) => v,
            Ofr::C(c) => self.cidx(c),
        }
    }

    fn collapse(&mut self, src: ValueId, r: &[Vec<i64>], result: Type<'a>) -> ValueId {
        let src_ty = self.ty(src);
        if src_ty == result {
            return src;
        }
        self.rw.put(tensor::CollapseShapeOp { reassociation: Reshape::attr(&r.to_vec()) }, tensor::CollapseShapeOp::state(tensor::CollapseShapeOpParts { src, src_ty, result }, Vec::new(), None))
    }

    pub(super) fn expand(&mut self, ty: Type<'a>, src: ValueId, r: &[Vec<i64>]) -> ValueId {
        let src_ty = self.ty(src);
        if src_ty == ty {
            return src;
        }
        let input = self.mixed_sizes(src);
        let out = ty.dims().unwrap_or_default();
        let mut shape: Option<Vec<Ofr>> = None;
        if input.is_empty() {
            shape = Some(vec![Ofr::C(1); out.len()]);
        } else if !out.contains(&Dim::DYNAMIC) {
            shape = Some(out.iter().map(|d| Ofr::C(*d)).collect());
        } else {
            let mut s: Vec<Ofr> = out.iter().map(|d| Ofr::C(*d)).collect();
            let mut ok = true;
            for (g, group) in r.iter().enumerate() {
                let mut prod = 1i64;
                let mut dynamic = None;
                for i in group {
                    let dd = out[*i as usize];
                    if dd == Dim::DYNAMIC {
                        if dynamic.is_some() {
                            ok = false;
                        }
                        dynamic = Some(*i as usize);
                    } else {
                        prod *= dd;
                    }
                }
                let (true, Some(at)) = (ok, dynamic) else { continue };
                let size = self.value_of(input[g]);
                let p = self.cidx(prod);
                let q = self.rw.put(arith::DivSI::default(), arith::DivSI::state(arith::DivSIParts { lhs: size, rhs: p, result: Type::Index }, Vec::new(), None));
                s[at] = Ofr::V(q);
            }
            if ok {
                shape = Some(s);
            }
        }
        let shape = shape.unwrap_or_default();
        let (mut ops, mut statics) = (Vec::new(), Vec::new());
        for o in &shape {
            match o {
                Ofr::C(c) => statics.push(*c),
                Ofr::V(v) => {
                    statics.push(Dim::DYNAMIC);
                    ops.push(*v);
                }
            }
        }
        let op = tensor::ExpandShapeOp { reassociation: Reshape::attr(&r.to_vec()), static_output_shape: Attribute::dense_i64(&statics) };
        self.rw.put(op, tensor::ExpandShapeOp::state(tensor::ExpandShapeOpParts { src, output_shape: ops, src_ty, output_shape_ty: Type::Index, result: ty }, Vec::new(), None))
    }
}

/// `ReshapeConverter`
pub struct ReshapeConverter;

impl<'a, O: TosaTensorRegistry<'a>> Pattern<'a, O> for ReshapeConverter {
    const NAME: &'static str = "ReshapeConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ReshapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::ReshapeOp::parts(rw.ssa(), op);
        let rt = signless(&p.output);
        let it = p.input1_ty.clone();
        if !matches!(&it, Type::Shaped(s) if s.kind == ShapedKind::Tensor) {
            return false;
        }
        rw.set_before(op);
        let b = &mut B { rw };
        let Some(shape) = b.const_shape(p.shape) else { return false };
        let in_ty = if shape.is_empty() { with_shape(&it, &vec![1; it.dims().map_or(0, |d| d.len())]) } else { it.clone() };
        let ex = expanded_type(&in_ty, &shape);
        let co = collapsed_type(&in_ty, &ex);
        let cast = b.cast(p.input1, in_ty);
        let re = reassociation(&b.ty(cast), &co);
        let collapsed = b.collapse(cast, &re, co);
        let ex_re = reassociation(&ex, &b.ty(collapsed));
        let expanded = b.expand(ex, collapsed, &ex_re);
        let mut res = b.cast(expanded, rt.clone());
        if rt != p.output {
            let parts = builtin::UnrealizedConversionCastParts { inputs: vec![res], input_types: vec![rt], outputs: vec![p.output] };
            res = b.rw.put(builtin::UnrealizedConversionCast::default(), builtin::UnrealizedConversionCast::state(parts, Vec::new(), None));
        }
        b.rw.replace_op(op, &[res]);
        true
    }
}

/// `SliceConverter`
pub struct SliceConverter;

impl<'a, O: TosaTensorRegistry<'a>> Pattern<'a, O> for SliceConverter {
    const NAME: &'static str = "SliceConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::SliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::SliceOp::parts(rw.ssa(), op);
        let Some(rdims) = p.output.dims() else { return false };
        rw.set_before(op);
        let b = &mut B { rw };
        let (Some(starts), Some(sizes0)) = (b.const_shape(p.start), b.const_shape(p.size)) else { return false };
        let strides = vec![1i64; rdims.len()];
        let mut sizes = Vec::new();
        let mut dynamic = Vec::new();
        for (i, s) in sizes0.iter().enumerate() {
            sizes.push(if *s == -1 { Dim::DYNAMIC } else { *s });
            if *s != -1 {
                continue;
            }
            let index = b.cidx(i as i64);
            let source_ty = b.ty(p.input1);
            let dd = b.rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: p.input1, index, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None));
            let off = b.cidx(starts[i]);
            dynamic.push(b.rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: dd, rhs: off, result: Type::Index }, Vec::new(), None)));
        }
        let parts = tensor::ExtractSliceOpParts { source: p.input1, offsets: Vec::new(), sizes: dynamic, strides: Vec::new(), source_ty: p.input1_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: p.output };
        let op2 = tensor::ExtractSliceOp { static_offsets: Attribute::dense_i64(&starts), static_sizes: Attribute::dense_i64(&sizes), static_strides: Attribute::dense_i64(&strides) };
        let new = b.rw.put(op2, tensor::ExtractSliceOp::state(parts, Vec::new(), None));
        b.rw.replace_op(op, &[new]);
        for v in [p.start, p.size] {
            let ssa = b.rw.ssa();
            if ssa.uses(v).is_empty()
                && let Some(dd) = ssa.defining_op(v)
            {
                b.rw.erase_op(dd);
            }
        }
        true
    }
}

/// `PadConverter`
pub struct PadConverter;

impl<'a, O: TosaTensorRegistry<'a>> Pattern<'a, O> for PadConverter {
    const NAME: &'static str = "PadConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::PadOp::parts(rw.ssa(), op);
        rw.set_before(op);
        let b = &mut B { rw };
        let Some(vals) = b.const_shape(p.padding) else { return false };
        let rank = p.input1_ty.dims().map_or(0, |d| d.len());
        if vals.len() < 2 * rank {
            return false;
        }
        let zero = b.cidx(0);
        let et = p.pad_const_ty.element_type().clone();
        let parts = tensor::ExtractOpParts { tensor: p.pad_const, indices: vec![zero], tensor_ty: p.pad_const_ty.clone(), indices_ty: Type::Index, result: et };
        let pc = b.rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(parts, Vec::new(), None));
        let (mut low, mut high) = (Vec::new(), Vec::new());
        for i in 0..rank {
            low.push(b.cidx(vals[2 * i]));
            high.push(b.cidx(vals[2 * i + 1]));
        }
        let region = b.rw.modify(op, |s| s.create_region());
        let parts = tensor::PadOpParts { source: p.input1, low, high, region, source_ty: p.input1_ty, low_ty: Type::Index, high_ty: Type::Index, result: p.output };
        let pad = tensor::PadOp { static_low: Attribute::dense_i64(&vec![Dim::DYNAMIC; rank]), static_high: Attribute::dense_i64(&vec![Dim::DYNAMIC; rank]), nofold: false };
        let new = b.rw.create(pad, tensor::PadOp::state(parts, Vec::new(), None));
        let r = b.rw.ssa().regions(new)[0];
        let blk = b.rw.create_block(r, &vec![Type::Index; rank]);
        let saved = b.rw.insertion();
        b.rw.set_end(blk);
        let value_ty = b.ty(pc);
        b.rw.create(tensor::YieldOp::default(), tensor::YieldOp::state(tensor::YieldOpParts { value: pc, value_ty }, Vec::new(), None));
        if let Some(at) = saved {
            b.rw.set_insertion(at);
        }
        let v = b.rw.ssa().result(new, 0);
        b.rw.replace_op(op, &[v]);
        true
    }
}

/// `ConcatConverter`
pub struct ConcatConverter;

impl<'a, O: TosaTensorRegistry<'a>> Pattern<'a, O> for ConcatConverter {
    const NAME: &'static str = "ConcatConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::ConcatOp::parts(rw.ssa(), op);
        let Some(rdims) = p.output.dims() else { return false };
        let axis = match rw.ssa().get::<tosa::ConcatOp<'a>>(op).map(|c| &c.axis) {
            Some(Attribute::Int { lit, .. }) => lit.parse::<usize>().unwrap_or(0),
            _ => 0,
        };
        let args = p.input1.clone();
        let Some(&first) = args.first() else { return false };
        rw.set_before(op);
        let b = &mut B { rw };
        let rank = rdims.len();
        let mut sizes = b.mixed_sizes(first);
        if axis >= sizes.len() {
            return false;
        }
        let mut axis_offsets = vec![Ofr::C(0), sizes[axis]];
        for a in &args[1..] {
            let size = b.dim(*a, axis);
            let cur = *axis_offsets.last().unwrap_or(&Ofr::C(0));
            let total = match (cur, b.const_index(size)) {
                (Ofr::C(x), Some(y)) => Ofr::C(x + y),
                _ => {
                    let cur = b.value_of(cur);
                    Ofr::V(b.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: cur, rhs: size, result: Type::Index }, Vec::new(), None)))
                }
            };
            axis_offsets.push(total);
        }
        sizes[axis] = *axis_offsets.last().unwrap_or(&Ofr::C(0));
        let mut dyn_dims = Vec::new();
        for (i, dd) in rdims.iter().enumerate() {
            if *dd == Dim::DYNAMIC {
                dyn_dims.push(b.value_of(sizes[i]));
            }
        }
        let Type::Shaped(s) = &p.output else { return false };
        let empty_ty = Type::Shaped(Box::new(Shaped { extras: Vec::new(), ..*s.clone() }));
        let mut result = b.rw.put(tensor::EmptyOp::default(), tensor::EmptyOp::state(tensor::EmptyOpParts { dynamic_sizes: dyn_dims, dynamic_sizes_ty: Type::Index, result: empty_ty }, Vec::new(), None));
        for (a, off) in args.iter().zip(axis_offsets) {
            let sz = b.mixed_sizes(*a);
            let mut offsets = vec![Ofr::C(0); rank];
            offsets[axis] = off;
            let strides = vec![Ofr::C(1); rank];
            let (ov, os) = crate::dialects::ofr_parts(&offsets);
            let (sv, ss) = crate::dialects::ofr_parts(&sz);
            let (tv, ts) = crate::dialects::ofr_parts(&strides);
            let (source_ty, dest_ty) = (b.ty(*a), b.ty(result));
            let parts = tensor::InsertSliceOpParts { source: *a, dest: result, offsets: ov, sizes: sv, strides: tv, source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: dest_ty };
            result = b.rw.put(tensor::InsertSliceOp { static_offsets: os, static_sizes: ss, static_strides: ts }, tensor::InsertSliceOp::state(parts, Vec::new(), None));
        }
        b.rw.replace_op(op, &[result]);
        true
    }
}

/// `tosa-to-tensor`: reshape, slice, pad and concat illegal
pub struct TosaToTensor;

impl<'a, O: TosaTensorRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToTensor {
    const NAME: &'static str = "tosa-to-tensor";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (ReshapeConverter, (SliceConverter, (PadConverter, (ConcatConverter, ()))))> = Selection::all();
        apply_partial_conversion::<O, _, (), (IsOp<tosa::ConcatOp<'a>>, (IsOp<tosa::ReshapeOp<'a>>, (IsOp<tosa::SliceOp<'a>>, (IsOp<tosa::PadOp<'a>>, ()))))>(ssa, op, &patterns)
    }
}
