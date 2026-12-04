use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, Attribute, Dim, Op, Type};

use mlirformat::interfaces::types::Ofr;
use crate::{ConversionRewriter, OpId, ValueId};
use mlirformat::AffineMap;
use mlirformat::{linalg_hand, tensor};
use mlirformat::linalg;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegionLocs {
    Operands,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Named {
    Fill,
    Copy,
    MulAdd,
    MulAddZp,
    MaxS,
    MaxU,
    Sum,
}

#[derive(Clone, Copy)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    MaxS,
    MaxU,
}

pub fn iterators<'a>(kinds: &[bool]) -> Attribute<'a> {
    Attribute::Array(kinds.iter().map(|par| Attribute::dialect("linalg.iterator_type", if *par { "<parallel>" } else { "<reduction>" })).collect())
}

#[cfg(feature = "dialect.tosa")]
pub fn i64_elements<'a>(v: &[i64], vector: bool) -> Attribute<'a> {
    use mlirformat::{Shaped, ShapedKind};
    let kind = if vector { ShapedKind::Vector } else { ShapedKind::Tensor };
    let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind, shape: Some(vec![Dim::Static(v.len() as i64)]), elem: Type::int(64).into(), extras: Vec::new() }));
    let values = v.iter().map(|x| mlirformat::Scalar::Int(mlirformat::ApInt::new(64, i128::from(*x)))).collect();
    mlirformat::Const { ty, values, elements: true }.into()
}

impl<'a> Cr<'_, 'a, '_> {
    pub fn cidx(&mut self, v: i64) -> ValueId {
        self.emit(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
    }

    pub fn constant(&mut self, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
        self.emit(arith::Constant { value, result: ty, ..Default::default() })
    }

    pub fn tdim(&mut self, v: ValueId, i: i64) -> ValueId {
        let k = self.cidx(i);
        let vt = self.ty(v);
        self.emit(tensor::DimOp { source: v, index: k, source_ty: vt, index_ty: Type::Index, result: Type::Index, ..Default::default() })
    }

    pub fn empty(&mut self, dims: &[i64], elem: Type<'a>, dynamic: &[ValueId]) -> ValueId {
        self.emit(tensor::EmptyOp { dynamic_sizes: dynamic.to_vec(), dynamic_sizes_ty: Type::Index, result: Type::tensor(dims, elem), ..Default::default() })
    }

    pub fn empty_mixed(&mut self, sizes: &[Ofr], elem: Type<'a>) -> ValueId {
        let dims: Vec<i64> = sizes.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        let dynamic: Vec<ValueId> = sizes.iter().filter_map(|s| if let Ofr::V(v) = s { Some(*v) } else { None }).collect();
        self.empty(&dims, elem, &dynamic)
    }

    pub fn mixed_sizes(&mut self, v: ValueId) -> Vec<Ofr> {
        (0..self.rw.body[v].ty.dims().unwrap_or_default().len()).map(|i| self.mixed_size(v, i)).collect()
    }

    pub fn mixed_size(&mut self, v: ValueId, i: usize) -> Ofr {
        let d = self.rw.body[v].ty.dims().unwrap_or_default()[i];
        if d != Dim::DYNAMIC {
            return Ofr::C(d);
        }
        let k = self.cidx(i as i64);
        let r = self.rw.emit_or_fold(tensor::DimOp { source: v, index: k, source_ty: self.rw.body[v].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() })[0];
        self.rw.body.ofr_int(Ofr::V(r)).map_or(Ofr::V(r), Ofr::C)
    }

    /// Puts the structured op `op` (whose region is still empty) at the insertion point, filling its
    /// body with a block of one element argument per operand and what `body` yields
    pub fn structured(&mut self, op: alloc::boxed::Box<dyn Op<'a> + 'a>, locs: RegionLocs, body: &mut dyn FnMut(&mut Self, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let op = self.rw.emit_with(op, |b, o| {
            b.add_region(o);
        });
        let args: Vec<(Type<'a>, Option<_>)> = self.rw.body[op]
            .operands()
            .iter()
            .map(|v| {
                let loc = match locs {
                    RegionLocs::Operands => self.rw.body.value_loc(*v),
                    RegionLocs::Unknown => Some("unknown".into()),
                };
                (self.rw.body[*v].ty.element_type().clone(), loc)
            })
            .collect();
        let region = self.rw.body[op].regions()[0];
        let block = self.rw.body.add_block(region, &args);
        let saved = self.rw.ip;
        let saved_loc = match locs {
            RegionLocs::Operands => self.rw.loc.clone(),
            RegionLocs::Unknown => core::mem::replace(&mut self.rw.loc, Some("unknown".into())),
        };
        self.rw.set_end(block);
        let a = self.rw.body[block].args.clone();
        let y = body(self, &a);
        let yt = self.rw.body.types(&y);
        self.rw.emit(linalg_hand::Yield { values: y, values_ty: yt, ..Default::default() });
        self.rw.ip = saved;
        self.rw.loc = saved_loc;
        op
    }

    pub fn generic(&mut self, results: &[Type<'a>], inputs: &[ValueId], outputs: &[ValueId], maps: &[AffineMap], iters: &[bool], body: &mut dyn FnMut(&mut Self, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let region = self.rw.new_region();
        let (it, ot) = (self.rw.body.types(inputs), self.rw.body.types(outputs));
        let maps = Attribute::Array(maps.iter().map(Attribute::from).collect());
        let op = linalg_hand::Generic { inputs: inputs.to_vec(), outputs: outputs.to_vec(), indexing_maps: maps, iterator_types: iterators(iters), region, inputs_ty: it, outputs_ty: ot, result_tensors: results.to_vec(), ..Default::default() };
        self.structured(alloc::boxed::Box::new(op), RegionLocs::Operands, body)
    }

    /// Puts the named structured op `op` at the insertion point, its body that of `kind`
    pub fn named(&mut self, op: alloc::boxed::Box<dyn Op<'a> + 'a>, kind: Named, locs: RegionLocs) -> OpId {
        self.structured(op, locs, &mut |cr, a| cr.named_body(kind, a))
    }

    /// A `linalg.fill` of `outputs` with `value`
    pub fn fill(&mut self, value: ValueId, output: ValueId, ty: Type<'a>) -> OpId {
        let region = self.rw.new_region();
        let (vt, ot) = (self.ty(value), self.ty(output));
        let op = linalg_hand::Fill::new(vec![value], vec![output], region, vec![vt], vec![ot], vec![ty]);
        self.named(alloc::boxed::Box::new(op), Named::Fill, RegionLocs::Unknown)
    }

    fn named_body(&mut self, kind: Named, a: &[ValueId]) -> Vec<ValueId> {
        let out = *a.last().expect("an output");
        let ot = self.rw.body[out].ty.clone();
        match kind {
            Named::Fill => vec![self.cast_scalar(a[0], &ot, false)],
            Named::Copy => vec![a[0]],
            Named::MulAdd => {
                let v1 = self.cast_scalar(a[0], &ot, false);
                let v2 = self.cast_scalar(a[1], &ot, false);
                let v3 = self.binary(Bin::Mul, v1, v2);
                vec![self.binary(Bin::Add, out, v3)]
            }
            Named::MulAddZp => {
                let v1 = self.cast_scalar(a[0], &ot, false);
                let v2 = self.cast_scalar(a[2], &ot, false);
                let v3 = self.binary(Bin::Sub, v1, v2);
                let v4 = self.cast_scalar(a[1], &ot, false);
                let v5 = self.cast_scalar(a[3], &ot, false);
                let v6 = self.binary(Bin::Sub, v4, v5);
                let v7 = self.binary(Bin::Mul, v3, v6);
                vec![self.binary(Bin::Add, out, v7)]
            }
            Named::MaxS => {
                let v1 = self.cast_scalar(a[0], &ot, false);
                vec![self.binary(Bin::MaxS, out, v1)]
            }
            Named::MaxU => {
                let v1 = self.cast_scalar(a[0], &ot, true);
                vec![self.binary(Bin::MaxU, out, v1)]
            }
            Named::Sum => {
                let v1 = self.cast_scalar(a[0], &ot, false);
                vec![self.binary(Bin::Add, out, v1)]
            }
        }
    }

    pub fn binary(&mut self, f: Bin, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.rw.body[a].ty.clone();
        let float = matches!(ty, Type::Float(_));
        let boolean = matches!(ty, Type::Integer { width: 1, .. });
        match (f, float, boolean) {
            (Bin::Add, true, _) => self.emit(arith::AddF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Add, _, true) => self.emit(arith::OrI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Add, ..) => self.emit(arith::AddI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Sub, true, _) => self.emit(arith::SubF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Sub, ..) => self.emit(arith::SubI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Mul, true, _) => self.emit(arith::MulF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Mul, _, true) => self.emit(arith::AndI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::Mul, ..) => self.emit(arith::MulI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::MaxS, true, _) => self.emit(arith::MaximumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::MaxS, ..) => self.emit(arith::MaxSI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Bin::MaxU, ..) => self.emit(arith::MaxUI { lhs: a, rhs: b, result: ty, ..Default::default() }),
        }
    }

    pub fn cast_scalar(&mut self, v: ValueId, to: &Type<'a>, unsigned: bool) -> ValueId {
        let from = self.rw.body[v].ty.clone();
        if &from == to {
            return v;
        }
        let width = |t: &Type<'_>| t.bit_width().unwrap_or(0);
        let to = to.clone();
        match (&from, &to) {
            (Type::Float(_), Type::Integer { .. }) if unsigned => self.emit(arith::FPToUI { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Float(_), Type::Integer { .. }) => self.emit(arith::FPToSI { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Index, Type::Integer { .. }) | (Type::Integer { .. }, Type::Index) => self.emit(arith::IndexCast { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Integer { .. }, Type::Integer { .. }) if width(&to) > width(&from) && unsigned => self.emit(arith::ExtUI { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Integer { .. }, Type::Integer { .. }) if width(&to) > width(&from) => self.emit(arith::ExtSI { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Integer { .. }, Type::Integer { .. }) if width(&to) < width(&from) => self.emit(arith::TruncI { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Integer { .. }, Type::Float(_)) if unsigned => self.emit(arith::UIToFP { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Integer { .. }, Type::Float(_)) => self.emit(arith::SIToFP { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Float(_), Type::Float(_)) if width(&to) > width(&from) => self.emit(arith::ExtF { input: v, in_ty: from, out: to, ..Default::default() }),
            (Type::Float(_), Type::Float(_)) if width(&to) < width(&from) => self.emit(arith::TruncF { input: v, in_ty: from, out: to, ..Default::default() }),
            _ => v,
        }
    }

    pub fn pad_static(&mut self, input: ValueId, low: &[i64], high: &[i64], value: ValueId, ty: Type<'a>) -> ValueId {
        let rank = low.len();
        let region = self.rw.new_region();
        let it = self.ty(input);
        let pad = tensor::PadOp { source: input, static_low: Attribute::dense_i64(low), static_high: Attribute::dense_i64(high), region, source_ty: it, low_ty: Type::Index, high_ty: Type::Index, result: ty, ..Default::default() };
        let op = self.rw.emit_with(alloc::boxed::Box::new(pad), |b, p| {
            let r = b.add_region(p);
            let args: Vec<_> = (0..rank).map(|_| (Type::Index, None)).collect();
            let blk = b.add_block(r, &args);
            let y = b.emit(tensor::YieldOp { value, value_ty: b[value].ty.clone(), ..Default::default() });
            b.insert(y, blk, None);
        });
        self.rw.body[op].results[0]
    }

    pub fn collapse(&mut self, v: ValueId, r: &[Vec<i64>], ty: Type<'a>) -> ValueId {
        let vt = self.ty(v);
        self.emit(tensor::CollapseShapeOp { src: v, reassociation: crate::Reshape::attr(&r.to_vec()), src_ty: vt, result: ty, ..Default::default() })
    }

    pub fn index(&mut self, d: i64) -> ValueId {
        self.emit(linalg::IndexOp { dim: Attribute::i64(d), result: Type::Index, ..Default::default() })
    }
}
