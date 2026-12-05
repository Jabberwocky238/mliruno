use alloc::vec;
use alloc::vec::Vec;
use mlirformat::tosa;

use crate::patterns;
use mlirformat::{arith, Attribute, Dim, Shaped, ShapedKind, Signedness, Type};

use mlirformat::interfaces::types::Ofr;
use crate::{ConversionRewriter, OpId, Rewriter, TypeConverter, ValueId};
use mlirformat::Const;
use mlirformat::{builtin, tensor};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct TosaToTensor;

#[patterns(converter)]
impl TosaToTensor {
    pub fn converter<'c>() -> TypeConverter<'c> {
        fn scalar<'a>(t: &Type<'a>) -> Type<'a> {
            match t {
                Type::Integer { signedness: Signedness::Unsigned, width } => Type::int(*width),
                t => t.clone(),
            }
        }
        let mut tc = TypeConverter::default();
        tc.conversion(|t| Some(Some(vec![scalar(t)])));
        tc.conversion(|t| match t {
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => Some(Some(vec![Type::Shaped(alloc::boxed::Box::new(Shaped { elem: scalar(&s.elem).into(), ..*s.clone() }))])),
            _ => None,
        });
        fn cast<'a>(rw: &mut Rewriter<'_, 'a>, ty: &Type<'a>, inputs: &[ValueId]) -> Option<ValueId> {
            let [_] = inputs else { return None };
            let c = { let o_: &[ValueId] = inputs; rw.emit(builtin::UnrealizedConversionCast { inputs: o_[0..].to_vec(), input_types: rw.body.types(&o_[0..]), outputs: (core::slice::from_ref(ty)).to_vec(), ..Default::default() }) };
            Some(rw.body[c].results[0])
        }
        tc.source(|rw, ty, inputs| cast(rw, ty, inputs));
        tc.target(|rw, tys, inputs, _| match tys {
            [ty] => cast(rw, ty, inputs).map(|v| vec![v]),
            _ => None,
        });
        tc
    }

    fn with_shape<'a>(t: &Type<'a>, dims: &[i64]) -> Type<'a> {
        let Type::Shaped(s) = t else { return t.clone() };
        let shape = dims.iter().map(|d| if *d == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(*d) }).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: s.elem.clone(), extras: if s.shape.is_some() { s.extras.clone() } else { Vec::new() } }))
    }

    pub fn const_shape(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<Vec<i64>> {
        let b = &*cr.rw.body;
        let d = b.def_of::<tosa::ConstShapeOp>(v)?;
        let c = Const::try_from(&b[d].get("values")?).ok()?;
        let n = c.ty.element_count()?;
        (0..n).map(|i| c.at(i).int().map(|x| x.signed() as i64)).collect()
    }

    fn expanded_type<'a>(input: &Type<'a>, shape: &[i64]) -> Type<'a> {
        if shape.is_empty() {
            return Self::with_shape(input, &[]);
        }
        let dims = input.dims();
        let fixed = dims.as_ref().is_some_and(|d| !d.contains(&Dim::DYNAMIC));
        let total: i64 = if fixed { dims.as_ref().expect("ranked").iter().product() } else { -1 };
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
        Self::with_shape(input, &res)
    }

    fn collapsed_type<'a>(lhs: &Type<'a>, rhs: &Type<'a>) -> Type<'a> {
        let (l, r) = (lhs.dims().unwrap_or_default(), rhs.dims().unwrap_or_default());
        if l.is_empty() || r.is_empty() {
            return Self::with_shape(lhs, &[]);
        }
        if l.contains(&Dim::DYNAMIC) || r.contains(&Dim::DYNAMIC) {
            return Self::with_shape(lhs, &[Dim::DYNAMIC]);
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
        Self::with_shape(lhs, &out)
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

    fn dim(cr: &mut Cr<'_, '_, '_>, v: ValueId, k: ValueId) -> ValueId {
        let vt = cr.ty(v);
        cr.rw.emit_or_fold(tensor::DimOp { source: v, index: k, source_ty: vt, index_ty: Type::Index, result: Type::Index, ..Default::default() })[0]
    }

    fn cast<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, ty: Type<'a>) -> ValueId {
        let vt = cr.ty(v);
        cr.rw.emit_or_fold(tensor::CastOp { source: v, source_ty: vt, dest: ty, ..Default::default() })[0]
    }

    fn cidx(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.emit(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
    }

    fn mixed_sizes(cr: &mut Cr<'_, '_, '_>, v: ValueId) -> Vec<Ofr> {
        let dims = cr.rw.body[v].ty.dims().unwrap_or_default();
        dims.iter()
            .enumerate()
            .map(|(i, d)| {
                if *d != Dim::DYNAMIC {
                    return Ofr::C(*d);
                }
                let k = Self::cidx(cr, i as i64);
                let r = Self::dim(cr, v, k);
                cr.rw.body.ofr_int(Ofr::V(r)).map_or(Ofr::V(r), Ofr::C)
            })
            .collect()
    }

    fn value_of(cr: &mut Cr<'_, '_, '_>, o: Ofr) -> ValueId {
        match o {
            Ofr::V(v) => v,
            Ofr::C(c) => Self::cidx(cr, c),
        }
    }

    pub fn expand<'a>(cr: &mut Cr<'_, 'a, '_>, ty: Type<'a>, src: ValueId, r: &[Vec<i64>], fold: bool) -> ValueId {
        let input = Self::mixed_sizes(cr, src);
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
                    let d = out[*i as usize];
                    if d == Dim::DYNAMIC {
                        if dynamic.is_some() {
                            ok = false;
                        }
                        dynamic = Some(*i as usize);
                    } else {
                        prod *= d;
                    }
                }
                let (true, Some(at)) = (ok, dynamic) else { continue };
                let size = match input[g] {
                    Ofr::V(v) => v,
                    Ofr::C(c) => Self::cidx(cr, c),
                };
                let p = Self::cidx(cr, prod);
                let q = cr.rw.emit_or_fold(arith::DivSI { lhs: size, rhs: p, result: Type::Index, ..Default::default() })[0];
                s[at] = Ofr::V(q);
            }
            if ok {
                shape = Some(s);
            }
        }
        let shape = shape.unwrap_or_default();
        let mut ops = Vec::new();
        let mut statics = Vec::new();
        for o in &shape {
            match o {
                Ofr::C(c) => statics.push(*c),
                Ofr::V(v) => {
                    statics.push(Dim::DYNAMIC);
                    ops.push(*v);
                }
            }
        }
        let st = cr.ty(src);
        let op = tensor::ExpandShapeOp { src, output_shape: ops, reassociation: crate::Reshape::attr(&r.to_vec()), static_output_shape: Attribute::dense_i64(&statics), src_ty: st, output_shape_ty: Type::Index, result: ty, ..Default::default() };
        if fold { cr.rw.emit_or_fold(op)[0] } else { cr.emit(op) }
    }

    #[convert(tosa::ReshapeOp)]
    fn reshape<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReshapeOp<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let Some(rt) = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[r].ty)) else { return false };
        let input = o[0][0];
        let it = cr.rw.body[input].ty.clone();
        if !matches!(&it, Type::Shaped(s) if s.kind == ShapedKind::Tensor) {
            return false;
        }
        let shape_v = cr.rw.body[op].operands()[1];
        let Some(shape) = Self::const_shape(cr, shape_v) else { return false };
        let in_ty = if shape.is_empty() { Self::with_shape(&it, &vec![1; it.dims().map_or(0, |d| d.len())]) } else { it.clone() };
        let ex = Self::expanded_type(&in_ty, &shape);
        let co = Self::collapsed_type(&in_ty, &ex);
        let cast = Self::cast(cr, input, in_ty.clone());
        let cr_re = Self::reassociation(&cr.rw.body[cast].ty.clone(), &co);
        let ct = cr.ty(cast);
        let collapsed = cr.rw.emit_or_fold(tensor::CollapseShapeOp { src: cast, reassociation: crate::Reshape::attr(&cr_re), src_ty: ct, result: co.clone(), ..Default::default() })[0];
        let ex_re = Self::reassociation(&ex, &cr.rw.body[collapsed].ty.clone());
        let expanded = Self::expand(cr, ex, collapsed, &ex_re, true);
        let res = Self::cast(cr, expanded, rt);
        cr.replace_values(op, &[res]);
        true
    }

    #[convert(tosa::SliceOp)]
    fn slice<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::SliceOp<'a>) -> bool {
        let input = o[0][0];
        let b = &*cr.rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        let Some(rdims) = rt.dims() else { return false };
        let (start_v, size_v) = (b[op].operands()[1], b[op].operands()[2]);
        let (Some(starts), Some(sizes0)) = (Self::const_shape(cr, start_v), Self::const_shape(cr, size_v)) else { return false };
        let strides = vec![1i64; rdims.len()];
        let mut sizes = Vec::new();
        let mut dynamic = Vec::new();
        for (i, s) in sizes0.iter().enumerate() {
            sizes.push(if *s == -1 { Dim::DYNAMIC } else { *s });
            if *s != -1 {
                continue;
            }
            let k = Self::cidx(cr, i as i64);
            let d = cr.emit(tensor::DimOp { source: input, index: k, source_ty: cr.ty(input), index_ty: Type::Index, result: Type::Index, ..Default::default() });
            let off = Self::cidx(cr, starts[i]);
            dynamic.push(cr.emit(arith::SubI { lhs: d, rhs: off, result: Type::Index, ..Default::default() }));
        }
        let it = cr.ty(input);
        let new = cr.emit(tensor::ExtractSliceOp { source: input, sizes: dynamic, static_offsets: Attribute::dense_i64(&starts), static_sizes: Attribute::dense_i64(&sizes), static_strides: Attribute::dense_i64(&strides), source_ty: it, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: rt, ..Default::default() });
        for v in [start_v, size_v] {
            if cr.rw.body[v].uses.len() == 1
                && let Some(d) = cr.rw.body.def_op(v)
            {
                cr.erase(d);
            }
        }
        cr.replace_values(op, &[new]);
        true
    }

    #[convert(tosa::PadOp)]
    fn pad<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::PadOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let (input, padding, pad_const) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let rt = b[b[op].results[0]].ty.clone();
        let Some(vals) = Self::const_shape(cr, padding) else { return false };
        let rank = cr.rw.body[input].ty.dims().map_or(0, |d| d.len());
        let zero = Self::cidx(cr, 0);
        let et = cr.rw.body[pad_const].ty.element_type().clone();
        let pt = cr.ty(pad_const);
        let pc = cr.rw.emit_or_fold(tensor::ExtractOp { tensor: pad_const, indices: vec![zero], tensor_ty: pt, indices_ty: Type::Index, result: et.clone(), ..Default::default() })[0];
        let mut low = Vec::new();
        let mut high = Vec::new();
        for i in 0..rank {
            low.push(Self::cidx(cr, vals[2 * i]));
            high.push(Self::cidx(cr, vals[2 * i + 1]));
        }
        let region = cr.rw.new_region();
        let it = cr.ty(input);
        let pad = tensor::PadOp { source: input, low, high, static_low: Attribute::dense_i64(&vec![Dim::DYNAMIC; rank]), static_high: Attribute::dense_i64(&vec![Dim::DYNAMIC; rank]), region, source_ty: it, low_ty: Type::Index, high_ty: Type::Index, result: rt, ..Default::default() };
        let new = cr.rw.emit_with(alloc::boxed::Box::new(pad), |b, p| {
            let r = b.add_region(p);
            let args: Vec<_> = (0..rank).map(|_| (Type::Index, None)).collect();
            let blk = b.add_block(r, &args);
            let y = b.emit(tensor::YieldOp { value: pc, value_ty: b[pc].ty.clone(), ..Default::default() });
            b.insert(y, blk, None);
        });
        let v = cr.rw.body[new].results[0];
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(tosa::ConcatOp)]
    fn concat<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ConcatOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        let Some(rdims) = rt.dims() else { return false };
        let axis = match b[op].get("axis") {
            Some(Attribute::Int { lit, .. }) => lit.parse::<usize>().unwrap_or(0),
            _ => 0,
        };
        let args: Vec<ValueId> = o.iter().map(|v| v[0]).collect();
        let axis_v = Self::cidx(cr, axis as i64);
        let rank = rdims.len();
        let strides = vec![Ofr::C(1); rank];
        let mut offsets = vec![Ofr::C(0); rank];
        let mut sizes = Self::mixed_sizes(cr, args[0]);
        let mut axis_offsets = vec![Ofr::C(0), sizes[axis]];
        for a in &args[1..] {
            let size = Self::dim(cr, *a, axis_v);
            let cur = *axis_offsets.last().expect("an offset");
            let cur = Self::value_of(cr, cur);
            let total = cr.rw.emit_or_fold(arith::AddI { lhs: cur, rhs: size, result: Type::Index, ..Default::default() })[0];
            axis_offsets.push(cr.rw.body.ofr_int(Ofr::V(total)).map_or(Ofr::V(total), Ofr::C));
        }
        sizes[axis] = *axis_offsets.last().expect("an offset");
        let mut dyn_dims = Vec::new();
        for (i, d) in rdims.iter().enumerate() {
            if *d == Dim::DYNAMIC {
                dyn_dims.push(Self::value_of(cr, sizes[i]));
            }
        }
        let empty_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { extras: Vec::new(), ..match &rt {
            Type::Shaped(s) => *s.clone(),
            _ => return false,
        } }));
        let mut result = { let o_: &[ValueId] = &dyn_dims; cr.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: empty_ty, ..Default::default() }) };
        for (a, off) in args.iter().zip(axis_offsets) {
            let sz = Self::mixed_sizes(cr, *a);
            offsets[axis] = off;
            let insert = crate::patterns::slice::insert_slice(cr.rw.body, *a, result, &[offsets.clone(), sz, strides.clone()]);
            result = cr.rw.emit_or_fold(insert)[0];
        }
        cr.replace_values(op, &[result]);
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/tosa/tosa_to_tensor.rs, to port onto SSA<O> ----

use crate::{TosaToTensor};
use mlirformat::Error;
use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("tosa-to-tensor", ty = TosaToTensorPass)]
pub fn tosa_to_tensor<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let tc = TosaToTensor::converter();
    let mut patterns = ConversionPatterns::default();
    let i = patterns.converter(&tc);
    TosaToTensor::populate(&mut patterns, i);
    let mut target = ConversionTarget::default();
    target.illegal_op(crate::op_key!(mlirformat::tosa::ConcatOp)).illegal_op(crate::op_key!(mlirformat::tosa::ReshapeOp)).illegal_op(crate::op_key!(mlirformat::tosa::SliceOp)).illegal_op(crate::op_key!(mlirformat::tosa::PadOp)).legal_dialect("arith").legal_dialect("tensor");
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
