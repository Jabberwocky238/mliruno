//! What the conversions to linalg share (upstream `TosaToLinalg*.cpp`'s helpers, the OpDSL bodies
//! of linalg's named ops): structured ops made and their bodies filled, scalar casts and binary
//! arithmetic of the bodies, empty / padded / collapsed tensors
//!
//! A structured op is made by its caller through its own `Parts` (a concrete struct, no generic
//! constructor) with a fresh region; [`L::structured`] then fills that region's block.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineMap, ApInt, Attribute, Const, Contains, Dim, OpId, RegionId, Scalar, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, linalg, tensor, Ofr};

use crate::dialects::Reshape;
use crate::rewrite::Rewriter;

/// The ops the builder makes
pub(crate) trait LinalgBuildRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<linalg::Generic<'a>> + Contains<linalg::Fill<'a>> + Contains<linalg::Yield<'a>> + Contains<linalg::IndexOp<'a>>
    + Contains<tensor::EmptyOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::PadOp<'a>> + Contains<tensor::YieldOp<'a>> + Contains<tensor::CollapseShapeOp<'a>>
    + Contains<arith::Constant<'a>> + Contains<arith::AddF<'a>> + Contains<arith::AddI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::SubF<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MaxSI<'a>> + Contains<arith::MaxUI<'a>>
    + Contains<arith::FPToUI<'a>> + Contains<arith::FPToSI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::UIToFP<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>>
{
}

impl<'a, O> LinalgBuildRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<linalg::Generic<'a>> + Contains<linalg::Fill<'a>> + Contains<linalg::Yield<'a>> + Contains<linalg::IndexOp<'a>>
        + Contains<tensor::EmptyOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::PadOp<'a>> + Contains<tensor::YieldOp<'a>> + Contains<tensor::CollapseShapeOp<'a>>
        + Contains<arith::Constant<'a>> + Contains<arith::AddF<'a>> + Contains<arith::AddI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::SubF<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MaxSI<'a>> + Contains<arith::MaxUI<'a>>
        + Contains<arith::FPToUI<'a>> + Contains<arith::FPToSI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::UIToFP<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>>
{
}

/// The locations of a body's block arguments: its op's operands', or unknown (the op made with
/// an unknown location too)
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegionLocs {
    Operands,
    Unknown,
}

/// The OpDSL body of a named op
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Named {
    Fill,
    Copy,
    MulAdd,
    MulAddZp,
    MaxS,
    MaxU,
    Sum,
}

#[derive(Clone, Copy)]
pub(crate) enum Bin {
    Add,
    Sub,
    Mul,
    MaxS,
    MaxU,
}

pub(crate) fn iterators<'a>(kinds: &[bool]) -> Attribute<'a> {
    Attribute::Array(kinds.iter().map(|par| Attribute::dialect("linalg.iterator_type", if *par { "<parallel>" } else { "<reduction>" })).collect())
}

/// A dense `i64` tensor (or `vector`) of `v`
pub(crate) fn i64_elements<'a>(v: &[i64], vector: bool) -> Attribute<'a> {
    let kind = if vector { ShapedKind::Vector } else { ShapedKind::Tensor };
    let ty = Type::Shaped(Box::new(Shaped { kind, shape: Some(vec![Dim::Static(v.len() as i64)]), elem: Type::int(64).into(), extras: Vec::new() }));
    let values = v.iter().map(|x| Scalar::Int(ApInt::new(64, i128::from(*x)))).collect();
    Const { ty, values, elements: true }.into()
}

/// The builder, at the rewriter's insertion point
pub(crate) struct L<'w, 'r, 'a, O> {
    pub(crate) rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: LinalgBuildRegistry<'a>> L<'_, '_, 'a, O> {
    pub(crate) fn ssa(&self) -> &SSA<'a, O> {
        self.rw.ssa()
    }

    pub(crate) fn ty(&self, v: ValueId) -> Type<'a> {
        self.ssa().value_type(v).clone()
    }

    /// A region for an op about to be made
    pub(crate) fn region(&mut self, anchor: OpId) -> RegionId {
        self.rw.modify(anchor, |s| s.create_region())
    }

    pub(crate) fn cidx(&mut self, v: i64) -> ValueId {
        self.constant(Attribute::index(v), Type::Index)
    }

    pub(crate) fn constant(&mut self, value: Attribute<'a>, result: Type<'a>) -> ValueId {
        self.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None))
    }

    pub(crate) fn tdim(&mut self, v: ValueId, i: i64) -> ValueId {
        let index = self.cidx(i);
        let source_ty = self.ty(v);
        self.rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: v, index, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    }

    pub(crate) fn empty(&mut self, dims: &[i64], elem: Type<'a>, dynamic: &[ValueId]) -> ValueId {
        let parts = tensor::EmptyOpParts { dynamic_sizes: dynamic.to_vec(), dynamic_sizes_ty: Type::Index, result: Type::tensor(dims, elem) };
        self.rw.put(tensor::EmptyOp::default(), tensor::EmptyOp::state(parts, Vec::new(), None))
    }

    pub(crate) fn empty_mixed(&mut self, sizes: &[Ofr], elem: Type<'a>) -> ValueId {
        let dims: Vec<i64> = sizes.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        let dynamic: Vec<ValueId> = sizes.iter().filter_map(|s| if let Ofr::V(v) = s { Some(*v) } else { None }).collect();
        self.empty(&dims, elem, &dynamic)
    }

    pub(crate) fn mixed_sizes(&mut self, v: ValueId) -> Vec<Ofr> {
        (0..self.ty(v).dims().unwrap_or_default().len()).map(|i| self.mixed_size(v, i)).collect()
    }

    /// The size of `v`'s dim `i`: a constant where it is static, else a `tensor.dim`
    pub(crate) fn mixed_size(&mut self, v: ValueId, i: usize) -> Ofr {
        let d = self.ty(v).dims().unwrap_or_default()[i];
        if d != Dim::DYNAMIC {
            return Ofr::C(d);
        }
        Ofr::V(self.tdim(v, i as i64))
    }

    /// The structured op `op`, just made with an empty region, its body a block of one element
    /// argument per operand filled by what `body` builds (it gives what is yielded)
    pub(crate) fn structured(&mut self, op: OpId, locs: RegionLocs, body: impl FnOnce(&mut Self, &[ValueId]) -> Vec<ValueId>) {
        let ssa = self.ssa();
        let args: Vec<(Type<'a>, Option<mlircontext::Str<'a>>)> = ssa
            .operands(op)
            .iter()
            .map(|v| {
                let loc = match locs {
                    RegionLocs::Operands => ssa.value_loc(*v).cloned(),
                    RegionLocs::Unknown => Some("unknown".into()),
                };
                (ssa.value_type(*v).element_type().clone(), loc)
            })
            .collect();
        let Some(&region) = ssa.regions(op).first() else { return };
        let block = self.rw.modify(op, |s| {
            let b = s.add_block(region);
            for (t, loc) in args {
                s.add_arg(b, t, loc);
            }
            b
        });
        let saved = self.rw.insertion();
        if locs == RegionLocs::Unknown {
            self.rw.set_new_loc(Some("unknown".into()));
        }
        self.rw.set_end(block);
        let a: Vec<ValueId> = self.ssa().args(block).to_vec();
        let y = body(self, &a);
        let values_ty = y.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(linalg::Yield::default(), linalg::Yield::state(linalg::YieldParts { values: y, values_ty }, Vec::new(), None));
        if locs == RegionLocs::Unknown {
            self.rw.set_new_loc(None);
        }
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
    }

    /// A `linalg.generic` of `inputs` into `outputs`, its body what `body` builds
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn generic(&mut self, anchor: OpId, results: &[Type<'a>], inputs: &[ValueId], outputs: &[ValueId], maps: &[AffineMap], iters: &[bool], body: impl FnOnce(&mut Self, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let region = self.region(anchor);
        let (inputs_ty, outputs_ty) = (inputs.iter().map(|v| self.ty(*v)).collect(), outputs.iter().map(|v| self.ty(*v)).collect());
        let g = linalg::Generic { indexing_maps: Attribute::Array(maps.iter().map(Attribute::from).collect()), iterator_types: iterators(iters), ..Default::default() };
        let parts = linalg::GenericParts { inputs: inputs.to_vec(), outputs: outputs.to_vec(), region, inputs_ty, outputs_ty, result_tensors: results.to_vec() };
        let op = self.rw.create(g, linalg::Generic::state(parts, Vec::new(), None));
        self.structured(op, RegionLocs::Operands, body);
        op
    }

    /// A `linalg.fill` of `output` with `value`
    pub(crate) fn fill(&mut self, anchor: OpId, value: ValueId, output: ValueId, ty: Type<'a>) -> OpId {
        let region = self.region(anchor);
        let (vt, ot) = (self.ty(value), self.ty(output));
        let parts = linalg::FillParts { inputs: vec![value], outputs: vec![output], region, inputs_ty: vec![vt], outputs_ty: vec![ot], result_tensors: vec![ty] };
        let op = self.rw.create(linalg::Fill::default(), linalg::Fill::state(parts, Vec::new(), None));
        self.structured(op, RegionLocs::Unknown, |l, a| l.named_body(Named::Fill, a));
        op
    }

    /// The OpDSL body of `kind` of the block arguments `a` (the output last)
    pub(crate) fn named_body(&mut self, kind: Named, a: &[ValueId]) -> Vec<ValueId> {
        let Some(&out) = a.last() else { return Vec::new() };
        let ot = self.ty(out);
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

    pub(crate) fn binary(&mut self, f: Bin, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        let float = matches!(result, Type::Float(_));
        let boolean = matches!(result, Type::Integer { width: 1, .. });
        let rw = &mut *self.rw;
        match (f, float, boolean) {
            (Bin::Add, true, _) => rw.put(arith::AddF::default(), arith::AddF::state(arith::AddFParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Add, _, true) => rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Add, ..) => rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Sub, true, _) => rw.put(arith::SubF::default(), arith::SubF::state(arith::SubFParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Sub, ..) => rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Mul, true, _) => rw.put(arith::MulF::default(), arith::MulF::state(arith::MulFParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Mul, _, true) => rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::Mul, ..) => rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::MaxS, true, _) => rw.put(arith::MaximumF::default(), arith::MaximumF::state(arith::MaximumFParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::MaxS, ..) => rw.put(arith::MaxSI::default(), arith::MaxSI::state(arith::MaxSIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            (Bin::MaxU, ..) => rw.put(arith::MaxUI::default(), arith::MaxUI::state(arith::MaxUIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
        }
    }

    /// `v` cast to `to` as OpDSL's `TypeFn::cast_signed` (`unsigned`: `cast_unsigned`)
    pub(crate) fn cast_scalar(&mut self, v: ValueId, to: &Type<'a>, unsigned: bool) -> ValueId {
        let from = self.ty(v);
        if &from == to {
            return v;
        }
        let width = |t: &Type<'_>| t.bit_width().unwrap_or(0);
        let (in_ty, out) = (from.clone(), to.clone());
        let rw = &mut *self.rw;
        match (&from, to) {
            (Type::Float(_), Type::Integer { .. }) if unsigned => rw.put(arith::FPToUI::default(), arith::FPToUI::state(arith::FPToUIParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Float(_), Type::Integer { .. }) => rw.put(arith::FPToSI::default(), arith::FPToSI::state(arith::FPToSIParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Index, Type::Integer { .. }) | (Type::Integer { .. }, Type::Index) => rw.put(arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Integer { .. }, Type::Integer { .. }) if width(to) > width(&from) && unsigned => rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Integer { .. }, Type::Integer { .. }) if width(to) > width(&from) => rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Integer { .. }, Type::Integer { .. }) if width(to) < width(&from) => rw.put(arith::TruncI::default(), arith::TruncI::state(arith::TruncIParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Integer { .. }, Type::Float(_)) if unsigned => rw.put(arith::UIToFP::default(), arith::UIToFP::state(arith::UIToFPParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Integer { .. }, Type::Float(_)) => rw.put(arith::SIToFP::default(), arith::SIToFP::state(arith::SIToFPParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Float(_), Type::Float(_)) if width(to) > width(&from) => rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input: v, in_ty, out }, Vec::new(), None)),
            (Type::Float(_), Type::Float(_)) if width(to) < width(&from) => rw.put(arith::TruncF::default(), arith::TruncF::state(arith::TruncFParts { input: v, in_ty, out }, Vec::new(), None)),
            _ => v,
        }
    }

    /// `input` padded by the static `low` and `high` with `value`, of type `ty`
    pub(crate) fn pad_static(&mut self, anchor: OpId, input: ValueId, low: &[i64], high: &[i64], value: ValueId, ty: Type<'a>) -> ValueId {
        let rank = low.len();
        let region = self.region(anchor);
        let source_ty = self.ty(input);
        let parts = tensor::PadOpParts { source: input, low: Vec::new(), high: Vec::new(), region, source_ty, low_ty: Type::Index, high_ty: Type::Index, result: ty };
        let op = self.rw.create(tensor::PadOp { static_low: Attribute::dense_i64(low), static_high: Attribute::dense_i64(high), nofold: false }, tensor::PadOp::state(parts, Vec::new(), None));
        let r = self.ssa().regions(op)[0];
        let blk = self.rw.create_block(r, &vec![Type::Index; rank]);
        let saved = self.rw.insertion();
        self.rw.set_end(blk);
        let value_ty = self.ty(value);
        self.rw.create(tensor::YieldOp::default(), tensor::YieldOp::state(tensor::YieldOpParts { value, value_ty }, Vec::new(), None));
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        self.ssa().result(op, 0)
    }

    pub(crate) fn collapse(&mut self, v: ValueId, r: &[Vec<i64>], ty: Type<'a>) -> ValueId {
        let src_ty = self.ty(v);
        self.rw.put(tensor::CollapseShapeOp { reassociation: Reshape::attr(&r.to_vec()) }, tensor::CollapseShapeOp::state(tensor::CollapseShapeOpParts { src: v, src_ty, result: ty }, Vec::new(), None))
    }

    pub(crate) fn index(&mut self, d: i64) -> ValueId {
        self.rw.put(linalg::IndexOp { dim: Attribute::i64(d) }, linalg::IndexOp::state(linalg::IndexOpParts { result: Type::Index }, Vec::new(), None))
    }
}
