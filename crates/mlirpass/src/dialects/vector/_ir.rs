//! The IR around vector's ops as its folds and patterns read and change it (an extension of
//! `SSA` for registries of vector's ops): positions, masks, transfers, constants

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Dim, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, memref, tensor, ub, vector};

use super::_canonicalize::vrank;

/// The shape of a vector type and which of its dimensions are scalable
pub(super) fn vshape(t: &Type<'_>) -> Option<(Vec<i64>, Vec<bool>)> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => {
            let dims = s.shape.as_ref()?;
            Some((dims.iter().map(|d| if let Dim::Static(n) | Dim::Scalable(n) = d { *n } else { Dim::DYNAMIC }).collect(), dims.iter().map(|d| matches!(d, Dim::Scalable(_))).collect()))
        }
        _ => None,
    }
}

pub(super) fn elem<'x, 'a>(t: &'x Type<'a>) -> &'x Type<'a> {
    t.element_type()
}

/// What vector's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait VectorRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<vector::ExtractOp<'a>>
    + Contains<vector::InsertOp<'a>>
    + Contains<vector::BroadcastOp<'a>>
    + Contains<vector::ShapeCastOp<'a>>
    + Contains<vector::Shuffle<'a>>
    + Contains<vector::TransposeOp<'a>>
    + Contains<vector::ExtractStridedSliceOp<'a>>
    + Contains<vector::InsertStridedSliceOp<'a>>
    + Contains<vector::TransferReadOp<'a>>
    + Contains<vector::TransferWriteOp<'a>>
    + Contains<vector::ConstantMaskOp<'a>>
    + Contains<vector::CreateMaskOp<'a>>
    + Contains<vector::FromElementsOp<'a>>
    + Contains<vector::ToElementsOp<'a>>
    + Contains<vector::BitCastOp<'a>>
    + Contains<arith::Constant<'a>>
    + Contains<memref::CastOp<'a>>
    + Contains<arith::AddI<'a>>
    + Contains<arith::AddF<'a>>
    + Contains<arith::MulI<'a>>
    + Contains<arith::MulF<'a>>
    + Contains<arith::AndI<'a>>
    + Contains<arith::OrI<'a>>
    + Contains<arith::XOrI<'a>>
    + Contains<arith::MaxNumF<'a>>
    + Contains<arith::MaximumF<'a>>
    + Contains<arith::MinNumF<'a>>
    + Contains<arith::MinimumF<'a>>
    + Contains<arith::MaxSI<'a>>
    + Contains<arith::MinSI<'a>>
    + Contains<arith::MaxUI<'a>>
    + Contains<arith::MinUI<'a>>
    + Contains<arith::Select<'a>>
    + Contains<vector::ContractionOp<'a>>
    + Contains<arith::SubI<'a>>
    + Contains<arith::CmpI<'a>>
    + Contains<tensor::CastOp<'a>>
    + Contains<ub::PoisonOp<'a>>
    + Contains<vector::CompressStoreOp<'a>>
    + Contains<vector::DeinterleaveOp<'a>>
    + Contains<vector::ExpandLoadOp<'a>>
    + Contains<vector::GatherOp<'a>>
    + Contains<vector::InterleaveOp<'a>>
    + Contains<vector::MaskOp<'a>>
    + Contains<vector::MaskedLoadOp<'a>>
    + Contains<vector::MaskedStoreOp<'a>>
    + Contains<vector::MultiDimReductionOp<'a>>
    + Contains<vector::ReductionOp<'a>>
    + Contains<vector::ScatterOp<'a>>
    + Contains<vector::StepOp<'a>>
    + Contains<vector::VectorScaleOp<'a>>
    + Contains<vector::LoadOp<'a>>
    + Contains<vector::StoreOp<'a>>
{
}

impl<'a, O> VectorRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<vector::ExtractOp<'a>>
        + Contains<vector::InsertOp<'a>>
        + Contains<vector::BroadcastOp<'a>>
        + Contains<vector::ShapeCastOp<'a>>
        + Contains<vector::Shuffle<'a>>
        + Contains<vector::TransposeOp<'a>>
        + Contains<vector::ExtractStridedSliceOp<'a>>
        + Contains<vector::InsertStridedSliceOp<'a>>
        + Contains<vector::TransferReadOp<'a>>
        + Contains<vector::TransferWriteOp<'a>>
        + Contains<vector::ConstantMaskOp<'a>>
        + Contains<vector::CreateMaskOp<'a>>
        + Contains<vector::FromElementsOp<'a>>
        + Contains<vector::ToElementsOp<'a>>
        + Contains<vector::BitCastOp<'a>>
        + Contains<arith::Constant<'a>>
        + Contains<memref::CastOp<'a>>
        + Contains<arith::AddI<'a>>
        + Contains<arith::AddF<'a>>
        + Contains<arith::MulI<'a>>
        + Contains<arith::MulF<'a>>
        + Contains<arith::AndI<'a>>
        + Contains<arith::OrI<'a>>
        + Contains<arith::XOrI<'a>>
        + Contains<arith::MaxNumF<'a>>
        + Contains<arith::MaximumF<'a>>
        + Contains<arith::MinNumF<'a>>
        + Contains<arith::MinimumF<'a>>
        + Contains<arith::MaxSI<'a>>
        + Contains<arith::MinSI<'a>>
        + Contains<arith::MaxUI<'a>>
        + Contains<arith::MinUI<'a>>
        + Contains<arith::Select<'a>>
        + Contains<vector::ContractionOp<'a>>
        + Contains<arith::SubI<'a>>
        + Contains<arith::CmpI<'a>>
        + Contains<tensor::CastOp<'a>>
        + Contains<ub::PoisonOp<'a>>
        + Contains<vector::CompressStoreOp<'a>>
        + Contains<vector::DeinterleaveOp<'a>>
        + Contains<vector::ExpandLoadOp<'a>>
        + Contains<vector::GatherOp<'a>>
        + Contains<vector::InterleaveOp<'a>>
        + Contains<vector::MaskOp<'a>>
        + Contains<vector::MaskedLoadOp<'a>>
        + Contains<vector::MaskedStoreOp<'a>>
        + Contains<vector::MultiDimReductionOp<'a>>
        + Contains<vector::ReductionOp<'a>>
        + Contains<vector::ScatterOp<'a>>
        + Contains<vector::StepOp<'a>>
        + Contains<vector::VectorScaleOp<'a>>
        + Contains<vector::LoadOp<'a>>
        + Contains<vector::StoreOp<'a>>
{
}

/// The order of a transfer's permutation map: its dimensions, and the dimension of each result
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Perm {
    pub(super) dims: usize,
    pub(super) results: Vec<Option<usize>>,
}

impl Perm {
    fn parse(body: &str) -> Option<Self> {
        let (dims, results) = body.trim().trim_start_matches('<').trim_end_matches('>').split_once("->")?;
        let list = |t: &str| -> Vec<String> { t.trim().trim_start_matches('(').trim_end_matches(')').split(',').map(|x| x.trim().into()).filter(|x: &String| !x.is_empty()).collect() };
        let dims = list(dims.split('[').next()?).len();
        let results = list(results).into_iter().map(|r| if r == "0" { Some(None) } else { r.strip_prefix('d')?.parse().ok().map(Some) }).collect::<Option<Vec<_>>>()?;
        Some(Self { dims, results })
    }

    pub(super) fn minor_identity(&self) -> bool {
        let n = self.results.len();
        n <= self.dims && self.results.iter().enumerate().all(|(i, r)| *r == Some(self.dims - n + i))
    }
}

/// Vector's view of the SSA
pub(super) trait VectorIr<'a, O> {
    fn prop(&self, op: OpId, name: &str) -> Option<Attribute<'a>>;
    fn set_prop(&mut self, op: OpId, name: &str, a: Attribute<'a>);
    fn def_of<T>(&self, v: ValueId) -> Option<OpId>
    where
        O: Contains<T>;
    fn result_ty(&self, op: OpId) -> Type<'a>;
    fn constant_of(&self, v: ValueId) -> Option<Attribute<'a>>;
    fn const_int(&self, v: ValueId) -> Option<ApInt>;
    fn const_index(&self, v: ValueId) -> Option<i64>;
    fn ints(&self, op: OpId, name: &str) -> Vec<i64>;
    fn xfer_parts(&self, op: OpId) -> (ValueId, Vec<ValueId>, ValueId, Option<ValueId>);
    fn set_xfer_mask(&mut self, op: OpId, mask: Option<ValueId>);
    fn fold_memref_cast(&mut self, op: OpId, inner: Option<ValueId>) -> bool;
    fn dense_array(&self, op: OpId, name: &str) -> Vec<i64>;
    fn set_dense_array(&mut self, op: OpId, name: &str, v: &[i64]);
    fn static_position(&self, op: OpId) -> Vec<i64>;
    fn fixed_operands(&self, op: OpId) -> usize;
    fn has_dynamic_position(&self, op: OpId) -> bool;
    fn mixed_position(&self, op: OpId) -> Vec<Result<i64, ValueId>>;
    fn set_mixed_position(&mut self, op: OpId, pos: &[Result<i64, ValueId>]);
    fn operand_ty(&self, op: OpId, i: usize) -> Type<'a>;
    fn broadcast_like(&self, op: OpId) -> bool;
    fn order_preserving(&self, op: OpId) -> bool;
    fn mask_format(&self, mask: ValueId) -> Option<bool>;
    fn perm(&self, op: OpId) -> Option<Perm>;
    fn transfer_rank(&self, op: OpId) -> usize;
    fn transfer_indices(&self, op: OpId) -> Vec<ValueId>;
    fn transfer_mask(&self, op: OpId) -> Option<ValueId>;
    fn in_bounds(&self, op: OpId) -> Vec<bool>;
    fn out_of_bounds(&self, op: OpId) -> bool;
    fn transfer_in_bounds(&mut self, op: OpId) -> bool;
    fn transfer_full_mask(&mut self, op: OpId) -> bool;
    fn disjoint_transfers(&self, a: OpId, b: OpId) -> bool;
}

impl<'a, O: VectorRegistry<'a>> VectorIr<'a, O> for SSA<'a, O> {
    fn prop(&self, op: OpId, name: &str) -> Option<Attribute<'a>> {
        mlirformat::Registry::prop(self.op(op), name)
    }

    /// Property `name` of `op` set: one of the vector ops whose properties the folds change
    fn set_prop(&mut self, op: OpId, name: &str, a: Attribute<'a>) {
        let a = Some(a);
        // a property the op does not take is refused by set_prop and left as it was
        if let Some(x) = self.get_mut::<vector::ExtractOp<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        } else if let Some(x) = self.get_mut::<vector::InsertOp<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        } else if let Some(x) = self.get_mut::<vector::Shuffle<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        } else if let Some(x) = self.get_mut::<vector::ExtractStridedSliceOp<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        } else if let Some(x) = self.get_mut::<vector::InsertStridedSliceOp<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        } else if let Some(x) = self.get_mut::<vector::TransferReadOp<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        } else if let Some(x) = self.get_mut::<vector::TransferWriteOp<'a>>(op) {
            let _ = mlirformat::Op::set_prop(x, name, a);
        }
    }

    fn def_of<T>(&self, v: ValueId) -> Option<OpId>
    where
        O: Contains<T>,
    {
        self.defining_op(v).filter(|d| self.is::<T>(*d))
    }

    fn result_ty(&self, op: OpId) -> Type<'a> {
        self.value_type(self.result(op, 0)).clone()
    }

    fn constant_of(&self, v: ValueId) -> Option<Attribute<'a>> {
        self.get::<arith::Constant<'a>>(self.defining_op(v)?).map(|c| c.value.clone())
    }

    fn const_int(&self, v: ValueId) -> Option<ApInt> {
        Const::try_from(&self.constant_of(v)?).ok().filter(|c| !c.elements)?.as_int()
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        Some(self.const_int(v)?.signed() as i64)
    }

    fn ints(&self, op: OpId, name: &str) -> Vec<i64> {
        self.prop(op, name).as_ref().and_then(Attribute::int_values).unwrap_or_default()
    }

    fn xfer_parts(&self, op: OpId) -> (ValueId, Vec<ValueId>, ValueId, Option<ValueId>) {
        if self.is::<vector::TransferReadOp<'a>>(op) {
            return (vector::TransferReadOp::base(self, op), vector::TransferReadOp::indices(self, op).to_vec(), vector::TransferReadOp::padding(self, op), vector::TransferReadOp::mask(self, op).first().copied());
        }
        (vector::TransferWriteOp::base(self, op), vector::TransferWriteOp::indices(self, op).to_vec(), vector::TransferWriteOp::value_to_store(self, op), vector::TransferWriteOp::mask(self, op).first().copied())
    }

    /// Transfer `op` given mask `mask`, or none: its group of mask operands (the last)
    fn set_xfer_mask(&mut self, op: OpId, mask: Option<ValueId>) {
        let g = self.spec(op).operands.len() - 1;
        let mask: Vec<ValueId> = mask.into_iter().collect();
        self.set_operand_group(op, g, &mask);
    }

    fn fold_memref_cast(&mut self, op: OpId, inner: Option<ValueId>) -> bool {
        let mut folded = false;
        for i in 0..self.operands(op).len() {
            let v = self.operand(op, i);
            let Some(c) = self.def_of::<memref::CastOp<'a>>(v) else { continue };
            let src = self.operand(c, 0);
            let ranked = matches!(self.value_type(src), Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some());
            if Some(v) != inner && ranked {
                self.set_operand(op, i, src);
                folded = true;
            }
        }
        folded
    }

    fn dense_array(&self, op: OpId, name: &str) -> Vec<i64> {
        self.prop(op, name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
    }

    fn set_dense_array(&mut self, op: OpId, name: &str, v: &[i64]) {
        self.set_prop(op, name, Attribute::dense_i64(&v));
    }

    fn static_position(&self, op: OpId) -> Vec<i64> {
        self.dense_array(op, "static_position")
    }

    fn fixed_operands(&self, op: OpId) -> usize {
        if self.is::<vector::InsertOp<'a>>(op) { 2 } else { 1 }
    }

    fn has_dynamic_position(&self, op: OpId) -> bool {
        self.operands(op).len() > self.fixed_operands(op)
    }

    fn mixed_position(&self, op: OpId) -> Vec<Result<i64, ValueId>> {
        let dynamic_operands = self.operands(op).to_vec();
        let mut dynamic = dynamic_operands[self.fixed_operands(op)..].iter();
        self.static_position(op).into_iter().map(|p| if p == Dim::DYNAMIC { Err(*dynamic.next().expect("dynamic position")) } else { Ok(p) }).collect()
    }

    fn set_mixed_position(&mut self, op: OpId, pos: &[Result<i64, ValueId>]) {
        let mut operands: Vec<ValueId> = self.operands(op)[..self.fixed_operands(op)].to_vec();
        operands.extend(pos.iter().filter_map(|p| p.err()));
        let statics: Vec<i64> = pos.iter().map(|p| p.unwrap_or(Dim::DYNAMIC)).collect();
        self.set_operand_group(op, self.fixed_operands(op), &operands[self.fixed_operands(op)..]);
        self.set_dense_array(op, "static_position", &statics);
    }


    fn operand_ty(&self, op: OpId, i: usize) -> Type<'a> {
        self.value_type(self.operand(op, i)).clone()
    }

    fn broadcast_like(&self, op: OpId) -> bool {
        if self.is::<vector::BroadcastOp<'a>>(op) { true } else if self.is::<vector::ShapeCastOp<'a>>(op) {
                let (Some((s, _)), Some((d, _))) = (vshape(&self.operand_ty(op, 0)), vshape(&self.result_ty(op))) else { return false };
                d.len() >= s.len() && d[d.len() - s.len()..] == s[..]
            } else { false }
    }

    fn order_preserving(&self, op: OpId) -> bool {
        let perm = self.dense_array(op, "permutation");
        let Some((shape, scal)) = vshape(&self.operand_ty(op, 0)) else { return false };
        let mut current = 0;
        for p in perm {
            let unit = shape[p as usize] == 1 && !scal[p as usize];
            if !unit {
                if p < current {
                    return false;
                }
                current = p;
            }
        }
        true
    }
    fn mask_format(&self, mask: ValueId) -> Option<bool> {
        let d = self.defining_op(mask)?;
        if self.is::<arith::Constant<'a>>(d) {
                let c = Const::try_from(&self.prop(d, "value")?).ok().filter(|c| c.elements)?;
                let n = c.ty.element_count()?;
                let mut val: i64 = 0;
                for i in 0..n {
                    let b = c.values[if c.is_splat() { 0 } else { i }].int()?.is_one();
                    if b && val >= 0 {
                        val += 1;
                    } else if !b && val <= 0 {
                        val -= 1;
                    } else {
                        return None;
                    }
                }
                (val != 0).then_some(val > 0)
            } else if self.is::<vector::ConstantMaskOp<'a>>(d) {
                let masks = self.dense_array(d, "mask_dim_sizes");
                let shape = vshape(&self.result_ty(d))?.0;
                let all_true = masks.iter().zip(&shape).all(|(m, s)| m >= s);
                let all_false = masks.iter().all(|m| *m <= 0);
                if all_true {
                    Some(true)
                } else if all_false {
                    Some(false)
                } else {
                    None
                }
            } else if self.is::<vector::CreateMaskOp<'a>>(d) {
                for o in self.operands(d) {
                    if let Some(c) = self.def_of::<arith::Constant<'a>>(*o).and_then(|c| Const::try_from(&self.prop(c, "value")?).ok()).and_then(|c| c.as_int())
                        && c.signed() <= 0
                    {
                        return Some(false);
                    }
                }
                None
            } else { None }
    }
    fn perm(&self, op: OpId) -> Option<Perm> {
        match self.prop(op, "permutation_map")? {
            Attribute::Builtin { body, .. } => Perm::parse(&body),
            _ => None,
        }
    }

    fn transfer_rank(&self, op: OpId) -> usize {
        let v = if self.is::<vector::TransferReadOp<'a>>(op) { self.result_ty(op) } else { self.operand_ty(op, 0) };
        vrank(&v).unwrap_or(0)
    }

    fn transfer_indices(&self, op: OpId) -> Vec<ValueId> {
        self.xfer_parts(op).1
    }

    fn transfer_mask(&self, op: OpId) -> Option<ValueId> {
        self.xfer_parts(op).3
    }

    fn in_bounds(&self, op: OpId) -> Vec<bool> {
        match self.prop(op, "in_bounds") {
            Some(Attribute::Array(a)) => a.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
            _ => vec![false; self.transfer_rank(op)],
        }
    }

    fn out_of_bounds(&self, op: OpId) -> bool {
        self.in_bounds(op).contains(&false)
    }

    fn transfer_in_bounds(&mut self, op: OpId) -> bool {
        let rank = self.transfer_rank(op);
        if rank == 0 {
            return false;
        }
        let Some(perm) = self.perm(op) else { return false };
        let shaped = if self.is::<vector::TransferReadOp<'a>>(op) { self.operand_ty(op, 0) } else { self.operand_ty(op, 1) };
        let sshape: Vec<i64> = shaped.shape().map_or(Vec::new(), |d| d.iter().map(|x| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC }).collect());
        let vt = if self.is::<vector::TransferReadOp<'a>>(op) { self.result_ty(op) } else { self.operand_ty(op, 0) };
        let (vs, _) = vshape(&vt).unwrap_or_default();
        let indices = self.transfer_indices(op);
        let old = self.in_bounds(op);
        let mut new = Vec::new();
        let mut changed = false;
        let mut non_bcast = Vec::new();
        for i in 0..rank {
            if old[i] {
                new.push(true);
                continue;
            }
            let mut ib = false;
            if let Some(Some(d)) = perm.results.get(i) {
                ib = sshape.get(*d).is_some_and(|s| *s != Dim::DYNAMIC) && self.const_index(indices[*d]).is_some_and(|c| c + vs[i] <= sshape[*d]);
                non_bcast.push(i);
            }
            new.push(ib);
            changed |= ib;
        }
        if non_bcast.iter().all(|i| new[*i]) {
            for (i, r) in perm.results.iter().enumerate() {
                if r.is_none() {
                    changed |= !new[i];
                    new[i] = true;
                }
            }
        }
        if !changed {
            return false;
        }
        self.set_prop(op, "in_bounds", Attribute::Array(new.into_iter().map(Attribute::Bool).collect()));
        true
    }

    fn transfer_full_mask(&mut self, op: OpId) -> bool {
        let Some(m) = self.transfer_mask(op) else { return false };
        if self.mask_format(m) != Some(true) {
            return false;
        }
        self.set_xfer_mask(op, None);
        true
    }

    fn disjoint_transfers(&self, a: OpId, b: OpId) -> bool {
        let vt = |o: OpId| if self.is::<vector::TransferReadOp<'a>>(o) { self.result_ty(o) } else { self.operand_ty(o, 0) };
        let (ta, tb) = (vt(a), vt(b));
        if ta != tb {
            return false;
        }
        let (ia, ib) = (self.transfer_indices(a), self.transfer_indices(b));
        let (vs, _) = vshape(&ta).unwrap_or_default();
        let offset = ia.len() - vs.len();
        for i in 0..ia.len() {
            let (ca, cb) = (self.const_index(ia[i]), self.const_index(ib[i]));
            let (Some(x), Some(y)) = (ca, cb) else { continue };
            if i < offset {
                if x != y {
                    return true;
                }
            } else if (x - y).abs() >= vs[i - offset] {
                return true;
            }
        }
        false
    }
}
