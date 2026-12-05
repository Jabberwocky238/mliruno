//! What vector's folds and canonicalization patterns share (upstream `VectorOps.cpp`): the fold
//! of each op (by kind), building extracts / broadcasts / shape casts, contractions feeding adds;
//! the patterns vector adds to other dialects' ops

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Dim, OpId, OperationState, Registry, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, tensor, ub, vector};

pub(super) use super::_ir::{elem, vshape, Perm, VectorIr, VectorRegistry};
use crate::rewrite::{FoldResult, Folded, Operands, Pattern, Rewriter};

pub(super) const POISON: i64 = -1;

pub(super) fn vrank(t: &Type<'_>) -> Option<usize> {
    vshape(t).map(|s| s.0.len())
}

pub(super) fn strides(shape: &[i64]) -> Vec<i64> {
    let mut out = vec![1; shape.len()];
    for i in (0..shape.len().saturating_sub(1)).rev() {
        out[i] = out[i + 1] * shape[i + 1];
    }
    out
}

pub(super) fn linearize(pos: &[i64], strides: &[i64]) -> i64 {
    pos.iter().zip(strides).map(|(p, s)| p * s).sum()
}

pub fn broadcastable(src: &Type<'_>, dst: &Type<'_>) -> bool {
    let Some((dshape, dscal)) = vshape(dst) else { return false };
    let Some((sshape, sscal)) = vshape(src) else { return elem(dst) == src };
    if elem(src) != elem(dst) || sshape.len() > dshape.len() {
        return false;
    }
    let lead = dshape.len() - sshape.len();
    sshape.iter().enumerate().all(|(i, d)| {
        let (dd, ds) = (dshape[lead + i], dscal[lead + i]);
        (*d == 1 && !sscal[i]) || (*d == dd && sscal[i] == ds)
    })
}


/// The vector ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum VectorFold {
    Extract,
    Insert,
    Broadcast,
    Shuffle,
    ShapeCast,
    Bitcast,
    Transpose,
    FromElements,
    ToElements,
    ConstantMask,
    Mask,
    MultiReduction,
    InsertStridedSlice,
    ExtractStridedSlice,
    Load,
    Maskedload,
    Store,
    Maskedstore,
    TransferRead,
    TransferWrite,
}


pub(super) struct Folder<'b, 'a, O> {
    pub(super) b: &'b mut SSA<'a, O>,
    pub(super) op: OpId,
    pub(super) c: Operands<'b, 'a>,
}

impl<'a, O: VectorRegistry<'a>> Folder<'_, 'a, O> {
    fn value(v: ValueId) -> FoldResult<'a> {
        Folded::Value(v).into()
    }

    fn attr(a: Attribute<'a>) -> FoldResult<'a> {
        Folded::Attr(a).into()
    }

    fn poison() -> FoldResult<'a> {
        Self::attr(Attribute::dialect("ub.poison", ""))
    }

    fn cst(&self, i: usize) -> Option<&Attribute<'a>> {
        self.c.get(i)?.as_ref()
    }

    fn dense(&self, i: usize) -> Option<Const<'a>> {
        Const::try_from(self.cst(i)?).ok().filter(|c| c.elements)
    }

    pub(super) fn fold(&mut self, kind: VectorFold) -> FoldResult<'a> {
        match kind {
            VectorFold::Extract => self.extract(),
            VectorFold::Insert => self.insert(),
            VectorFold::Broadcast => self.broadcast(),
            VectorFold::Shuffle => self.shuffle(),
            VectorFold::ShapeCast => self.shape_cast(),
            VectorFold::Bitcast => self.bitcast(),
            VectorFold::Transpose => self.transpose(),
            VectorFold::FromElements => self.from_elements(),
            VectorFold::ToElements => self.to_elements(),
            VectorFold::ConstantMask => self.constant_mask(),
            VectorFold::Mask => self.mask(),
            VectorFold::MultiReduction => {
                if self.b.dense_array(self.op, "reduction_dims").is_empty() {
                    return Self::value(self.b.operand(self.op, 0));
                }
                FoldResult::Failed
            }
            VectorFold::InsertStridedSlice => {
                if self.b.operand_ty(self.op, 0) == self.b.operand_ty(self.op, 1) {
                    return Self::value(self.b.operand(self.op, 0));
                }
                FoldResult::Failed
            }
            VectorFold::ExtractStridedSlice => self.extract_strided_slice(),
            VectorFold::Load | VectorFold::Maskedload | VectorFold::Store | VectorFold::Maskedstore => self.memref_cast(),
            VectorFold::TransferRead => self.transfer_read(),
            VectorFold::TransferWrite => self.transfer_write(),
        }
    }

    fn fold_constant_positions(&mut self) -> bool {
        let op = self.op;
        if !self.b.has_dynamic_position(op) {
            return false;
        }
        let fixed = self.b.fixed_operands(op);
        let shape = vshape(&self.b.operand_ty(op, fixed - 1)).map_or(Vec::new(), |s| s.0);
        let mut changed = false;
        let mut pos = self.b.mixed_position(op);
        let mut k = fixed;
        for (i, p) in pos.iter_mut().enumerate() {
            if p.is_ok() {
                continue;
            }
            let v = Const::try_from(self.cst(k).unwrap_or(&Attribute::Unit)).ok().filter(|c| !c.elements).and_then(|c| c.as_int()).map(ApInt::signed).map(|v| v as i64);
            k += 1;
            if let Some(v) = v
                && v >= -1
                && v < shape[i]
            {
                *p = Ok(v);
                changed = true;
            }
        }
        if changed {
            self.b.set_mixed_position(op, &pos);
        }
        changed
    }

    fn extract(&mut self) -> FoldResult<'a> {
        let (b, op) = (&*self.b, self.op);
        let src = b.operand(op, 0);
        if b.static_position(op).is_empty() && (*b.value_type(src)) == b.result_ty(op) {
            return Self::value(src);
        }
        if self.cst(0).is_some_and(Attribute::is_poison) {
            return Self::poison();
        }
        let in_place = self.fold_constant_positions();
        if self.b.static_position(op).contains(&POISON) {
            return Self::poison();
        }
        if let Some(f) = self.extract_dense() {
            return f;
        }
        let steps: [fn(&mut Self) -> Option<FoldResult<'a>>; 8] = [Self::extract_chain, Self::extract_insert_transpose, Self::extract_broadcast, Self::extract_shuffle, Self::extract_shape_cast, Self::extract_strided, Self::extract_insert_strided, Self::extract_from_elements];
        for s in steps {
            if let Some(f) = s(self) {
                return f;
            }
        }
        if in_place { FoldResult::InPlace } else { FoldResult::Failed }
    }

    fn extract_dense(&self) -> Option<FoldResult<'a>> {
        let c = self.dense(0)?;
        let rt = self.b.result_ty(self.op);
        if c.is_splat() {
            let v = c.values[0];
            return Some(Self::attr(if vrank(&rt).is_some() { Const::splat(v, rt).into() } else { Const::scalar(v, rt).into() }));
        }
        let (shape, scal) = vshape(&c.ty)?;
        if scal.contains(&true) || self.b.has_dynamic_position(self.op) {
            return None;
        }
        let mut full = vec![0; shape.len()];
        for (i, p) in self.b.static_position(self.op).into_iter().enumerate() {
            full[i] = p;
        }
        let start = linearize(&full, &strides(&shape)) as usize;
        Some(Self::attr(match vshape(&rt) {
            Some((rs, _)) => {
                let n: i64 = rs.iter().product();
                Const { ty: rt, values: c.values[start..start + n as usize].to_vec(), elements: true }.into()
            }
            None => Const::scalar(c.values[start], rt).into(),
        }))
    }

    fn extract_chain(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        let mut current = self.b.def_of::<vector::ExtractOp<'a>>(self.b.operand(self.op, 0))?;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let mut global: Vec<i64> = self.b.static_position(op).into_iter().rev().collect();
        loop {
            if self.b.has_dynamic_position(current) {
                return None;
            }
            global.extend(self.b.static_position(current).into_iter().rev());
            match self.b.def_of::<vector::ExtractOp<'a>>(self.b.operand(current, 0)) {
                Some(n) => current = n,
                None => break,
            }
        }
        let src = self.b.operand(current, 0);
        self.b.set_operand(op, 0, src);
        global.reverse();
        self.b.set_dense_array(op, "static_position", &global);
        Some(FoldResult::InPlace)
    }

    fn extract_insert_transpose(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let vector_rank = vrank(&self.b.operand_ty(op, 0))?;
        let mut extracted_rank = self.b.static_position(op).len();
        let sentinels: Vec<i64> = (0..(vector_rank - extracted_rank) as i64).map(|i| -(i + 1)).collect();
        let mut position = self.b.static_position(op);
        position.extend(&sentinels);
        let can_fold = |position: &[i64], extracted_rank: usize| position[extracted_rank..] == sentinels[..];
        let mut from = self.b.operand(op, 0);
        loop {
            let def = self.b.defining_op(from);
            let insert = def.filter(|d| self.b.is::<vector::InsertOp<'a>>(*d));
            let transpose = def.filter(|d| self.b.is::<vector::TransposeOp<'a>>(*d));
            if insert.is_none() && transpose.is_none() {
                break;
            }
            if let Some(t) = transpose {
                let perm = self.b.dense_array(t, "permutation");
                let mut inv = vec![0usize; perm.len()];
                for (i, p) in perm.iter().enumerate() {
                    inv[*p as usize] = i;
                }
                position = inv.iter().map(|i| position[*i]).collect();
                from = self.b.operand(t, 0);
                continue;
            }
            let ins = insert.expect("an insert");
            if self.b.has_dynamic_position(ins) {
                return None;
            }
            let inserted = self.b.static_position(ins);
            if inserted[..] == position[..extracted_rank] {
                let v = self.b.operand(ins, 0);
                return can_fold(&position, extracted_rank).then(|| Self::value(v));
            }
            if inserted.len() <= position.len() && position[..inserted.len()] == inserted[..] {
                position.drain(..inserted.len());
                extracted_rank = position.len() - sentinels.len();
                let v = self.b.operand(ins, 0);
                return self.extract_in_place(v, &position, extracted_rank, can_fold(&position, extracted_rank));
            }
            let contained = position.len() <= inserted.len() && inserted[..position.len()] == position[..];
            let intersects = position.iter().zip(&inserted).all(|(a, b)| *a < 0 || *b < 0 || a == b);
            if contained || intersects {
                return None;
            }
            from = self.b.operand(ins, 1);
        }
        let ok = can_fold(&position, extracted_rank);
        self.extract_in_place(from, &position, extracted_rank, ok)
    }

    fn extract_in_place(&mut self, source: ValueId, position: &[i64], rank: usize, can_fold: bool) -> Option<FoldResult<'a>> {
        if source == self.b.operand(self.op, 0) || !can_fold {
            return None;
        }
        self.b.set_dense_array(self.op, "static_position", &position[..rank]);
        self.b.set_operand(self.op, 0, source);
        Some(FoldResult::InPlace)
    }

    fn extract_broadcast(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        let def = self.b.defining_op(self.b.operand(op, 0)).filter(|d| self.b.broadcast_like(*d))?;
        let input = self.b.operand(def, 0);
        let rt = self.b.result_ty(op);
        if rt == (*self.b.value_type(input)) {
            return Some(Self::value(input));
        }
        let (in_shape, _) = vshape(self.b.value_type(input)).unwrap_or_default();
        let input_rank = in_shape.len();
        let broadcast_rank = vrank(&self.b.operand_ty(op, 0))?;
        let (ex_shape, _) = vshape(&rt).unwrap_or_default();
        let extract_rank = ex_shape.len();
        if extract_rank > input_rank {
            return None;
        }
        if vrank(&rt).is_some() && ex_shape[..] != in_shape[input_rank - extract_rank..] {
            return None;
        }
        let delta_overall = input_rank - extract_rank;
        let delta_broadcast = broadcast_rank - input_rank;
        let old = self.b.mixed_position(op);
        let new: Vec<Result<i64, ValueId>> = (0..delta_overall).map(|i| if in_shape[i] == 1 { Ok(0) } else { old[i + delta_broadcast] }).collect();
        self.b.set_operand(op, 0, input);
        self.b.set_mixed_position(op, &new);
        Some(FoldResult::InPlace)
    }

    fn extract_shuffle(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let sh = self.b.def_of::<vector::Shuffle<'a>>(self.b.operand(self.op, 0))?;
        if vrank(&self.b.result_ty(sh)) != Some(1) {
            return None;
        }
        let n = vshape(&self.b.operand_ty(sh, 0))?.0[0];
        let mask = self.b.dense_array(sh, "mask");
        let idx = mask[self.b.static_position(op)[0] as usize];
        let (src, i) = if idx < n { (self.b.operand(sh, 0), idx) } else { (self.b.operand(sh, 1), idx - n) };
        self.b.set_operand(op, 0, src);
        self.b.set_dense_array(op, "static_position", &[i]);
        Some(FoldResult::InPlace)
    }

    fn extract_shape_cast(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let sc = self.b.def_of::<vector::ShapeCastOp<'a>>(self.b.operand(self.op, 0))?;
        let (sc_src, _) = vshape(&self.b.operand_ty(sc, 0))?;
        let (ex_src, _) = vshape(&self.b.operand_ty(op, 0))?;
        let rt = self.b.result_ty(op);
        let dest = vshape(&rt).map_or(Vec::new(), |s| s.0);
        let dest_rank = dest.len();
        if dest_rank > sc_src.len() {
            return None;
        }
        let rev = |s: &[i64], n: usize| s[s.len() - n - 1];
        for i in 0..dest_rank {
            if rev(&sc_src, i) != rev(&dest, i) {
                return None;
            }
        }
        let mut pos = self.b.static_position(op);
        pos.reverse();
        let mut st = Vec::new();
        let mut stride = 1;
        for i in 0..pos.len() {
            st.push(stride);
            stride *= rev(&ex_src, i + dest_rank);
        }
        let position = linearize(&pos, &st);
        let num = sc_src.len() - dest_rank;
        let mut new_strides = Vec::new();
        stride = 1;
        for i in 0..num {
            new_strides.push(stride);
            stride *= rev(&sc_src, i + dest_rank);
        }
        new_strides.reverse();
        let mut rest = position;
        let new_pos: Vec<i64> = new_strides
            .iter()
            .map(|s| {
                let q = rest / s;
                rest %= s;
                q
            })
            .collect();
        self.b.set_dense_array(op, "static_position", &new_pos);
        let src = self.b.operand(sc, 0);
        self.b.set_operand(op, 0, src);
        Some(FoldResult::InPlace)
    }

    fn has_zero_d(&self, op: OpId) -> bool {
        let b = &*self.b;
        b.operands(op).iter().chain(b.results(op)).any(|v| vrank(&*b.value_type(*v)) == Some(0))
    }

    fn extract_strided(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let es = self.b.def_of::<vector::ExtractStridedSliceOp<'a>>(self.b.operand(self.op, 0))?;
        if self.has_zero_d(es) || self.b.ints(es, "strides").iter().any(|s| *s != 1) {
            return None;
        }
        let mut offsets = self.b.ints(es, "offsets");
        let (res, _) = vshape(&self.b.result_ty(es))?;
        let (src, _) = vshape(&self.b.operand_ty(es, 0))?;
        while let Some(&last) = offsets.last() {
            let i = offsets.len() - 1;
            if last != 0 || res[i] != src[i] {
                break;
            }
            offsets.pop();
        }
        let dest_rank = vrank(&self.b.result_ty(op)).unwrap_or(0);
        if dest_rank > src.len() - offsets.len() {
            return None;
        }
        let mut pos = self.b.static_position(op);
        for (i, o) in offsets.iter().enumerate() {
            pos[i] += o;
        }
        let s = self.b.operand(es, 0);
        self.b.set_operand(op, 0, s);
        self.b.set_dense_array(op, "static_position", &pos);
        Some(FoldResult::InPlace)
    }

    fn insert_strided_chain(&mut self, offsets: Vec<i64>, dest_rank: usize, set: impl FnOnce(&mut SSA<'a, O>, OpId, ValueId, Vec<i64>)) -> Option<FoldResult<'a>> {
        let mut ins = self.b.def_of::<vector::InsertStridedSliceOp<'a>>(self.b.operand(self.op, 0))?;
        if self.has_zero_d(ins) {
            return None;
        }
        loop {
            let (src, _) = vshape(&self.b.operand_ty(ins, 0))?;
            let (dst, _) = vshape(&self.b.operand_ty(ins, 1))?;
            let diff = dst.len() - src.len();
            if dest_rank > src.len() {
                return None;
            }
            let ins_offsets = self.b.ints(ins, "offsets");
            if self.b.ints(ins, "strides").iter().any(|s| *s != 1) {
                return None;
            }
            let mut disjoint = false;
            let mut diffs = Vec::new();
            for (dim, &offset) in offsets.iter().enumerate() {
                let start = ins_offsets[dim];
                let size = if dim < diff { 1 } else { src[dim - diff] };
                if start <= offset && offset < start + size {
                    if dim >= diff {
                        diffs.push(offset - start);
                    }
                    continue;
                }
                disjoint = true;
                break;
            }
            if !disjoint {
                let src_diff = src.len() - dest_rank;
                for i in 0..dest_rank {
                    if src[i + src_diff] != dst[i + src_diff + diff] {
                        return None;
                    }
                }
                let v = self.b.operand(ins, 0);
                set(self.b, self.op, v, diffs);
                return Some(FoldResult::InPlace);
            }
            ins = self.b.def_of::<vector::InsertStridedSliceOp<'a>>(self.b.operand(ins, 1))?;
        }
    }

    fn extract_insert_strided(&mut self) -> Option<FoldResult<'a>> {
        if self.b.has_dynamic_position(self.op) {
            return None;
        }
        let dest_rank = vrank(&self.b.result_ty(self.op)).unwrap_or(0);
        let offsets = self.b.static_position(self.op);
        self.insert_strided_chain(offsets, dest_rank, |b, op, v, diffs| {
            b.set_operand(op, 0, v);
            b.set_dense_array(op, "static_position", &diffs);
        })
    }

    fn extract_from_elements(&mut self) -> Option<FoldResult<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let fe = self.b.def_of::<vector::FromElementsOp<'a>>(self.b.operand(self.op, 0))?;
        let vt = self.b.result_ty(fe);
        let (shape, scal) = vshape(&vt)?;
        if scal.contains(&true) || self.b.result_ty(op) != *elem(&vt) {
            return None;
        }
        let idx = linearize(&self.b.static_position(op), &strides(&shape));
        Some(Self::value(self.b.operands(fe).to_vec()[idx as usize]))
    }

    fn insert(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let (v, dest) = (self.b.operand(op, 0), self.b.operand(op, 1));
        if self.b.static_position(op).is_empty() && (*self.b.value_type(v)) == self.b.result_ty(op) {
            return Self::value(v);
        }
        let in_place = self.fold_constant_positions();
        if let Some(prev) = self.b.def_of::<vector::InsertOp<'a>>(dest)
            && self.b.mixed_position(op) == self.b.mixed_position(prev)
        {
            let d = self.b.operand(prev, 1);
            self.b.set_operand(op, 1, d);
            return FoldResult::InPlace;
        }
        if self.b.static_position(op).contains(&POISON) {
            return Self::poison();
        }
        if let Some(f) = self.insert_dense() {
            return f;
        }
        if in_place { FoldResult::InPlace } else { FoldResult::Failed }
    }

    fn insert_dense(&self) -> Option<FoldResult<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let dst = self.dense(1)?;
        let src_attr = self.cst(0)?;
        let dt = self.b.operand_ty(op, 1);
        let (shape, scal) = vshape(&dt)?;
        if scal.contains(&true) {
            return None;
        }
        let n: i64 = shape.iter().product();
        if n > 256 && self.b.uses(self.b.result(op, 0)).len() != 1 {
            return None;
        }
        let mut full = vec![0; shape.len()];
        for (i, p) in self.b.static_position(op).into_iter().enumerate() {
            full[i] = p;
        }
        let begin = linearize(&full, &strides(&shape)) as usize;
        let src = Const::try_from(src_attr).ok()?;
        let inserted: Vec<Scalar> = if src.elements {
            let count = src.ty.element_count()?;
            (0..count).map(|i| src.values[if src.is_splat() { 0 } else { i }]).collect()
        } else {
            src.values.clone()
        };
        let mut all: Vec<Scalar> = (0..n as usize).map(|i| dst.values[if dst.is_splat() { 0 } else { i }]).collect();
        for (i, s) in inserted.into_iter().enumerate() {
            all[begin + i] = Self::numeric(s, elem(&dt));
        }
        Some(Self::attr(Const { ty: dt, values: all, elements: true }.into()))
    }

    fn numeric(s: Scalar, ty: &Type<'_>) -> Scalar {
        match (s, ty) {
            (Scalar::Int(i), Type::Integer { width, .. }) => Scalar::Int(ApInt::new(*width, i.signed())),
            (Scalar::Float(f), Type::Integer { width, .. }) => Scalar::Int(ApInt::new(*width, f.bits as i128)),
            (s, _) => s,
        }
    }

    fn broadcast(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let src = self.b.operand(op, 0);
        let rt = self.b.result_ty(op);
        if (*self.b.value_type(src)) == rt {
            return Self::value(src);
        }
        if let Some(sc) = self.b.def_of::<vector::ShapeCastOp<'a>>(self.b.operand(self.op, 0)) {
            let st = self.b.operand_ty(sc, 0);
            if broadcastable(&st, &rt) {
                let (s, _) = vshape(&st).unwrap_or_default();
                let (c, _) = vshape(&self.b.result_ty(sc)).unwrap_or_default();
                let n = s.len().min(c.len());
                if s[s.len() - n..] == c[c.len() - n..] {
                    let inner = self.b.operand(sc, 0);
                    self.b.set_operand(op, 0, inner);
                    return FoldResult::InPlace;
                }
            }
        }
        let Some(a) = self.cst(0) else { return FoldResult::Failed };
        if a.is_poison() {
            return Self::poison();
        }
        let Ok(c) = Const::try_from(a) else {
            if let Attribute::Float { lit, ty: Some(t) } = a
                && *t == *elem(&rt)
                && let Some(x) = Scalar::parse(lit, t)
            {
                return Self::attr(Const::splat(x, rt.clone()).into());
            }
            return FoldResult::Failed;
        };
        if !c.is_splat() || (!c.elements && c.ty != *elem(&rt)) {
            return FoldResult::Failed;
        }
        Self::attr(Const::splat(c.values[0], rt).into())
    }

    fn shuffle(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let (t1, t2) = (self.b.operand_ty(op, 0), self.b.operand_ty(op, 1));
        let Some((s1, _)) = vshape(&t1) else { return FoldResult::Failed };
        if s1.is_empty() {
            return FoldResult::Failed;
        }
        let s2 = vshape(&t2).map_or(Vec::new(), |s| s.0);
        let mask = self.b.dense_array(op, "mask");
        let step = |begin: i64, width: i64| mask.len() as i64 == width && mask.iter().enumerate().all(|(i, m)| *m == begin + i as i64);
        if step(0, s1[0]) {
            return Self::value(self.b.operand(op, 0));
        }
        if step(s1[0], s2[0]) {
            return Self::value(self.b.operand(op, 1));
        }
        let (q1, q2) = (self.cst(0).is_some_and(Attribute::is_poison), self.cst(1).is_some_and(Attribute::is_poison));
        if q1 || q2 {
            let new: Vec<i64> = mask.iter().map(|&m| if m != POISON && ((q1 && m < s1[0]) || (q2 && m >= s1[0])) { POISON } else { m }).collect();
            if new != mask {
                self.b.set_dense_array(op, "mask", &new);
                return FoldResult::InPlace;
            }
        }
        let (Some(a1), Some(a2)) = (self.cst(0), self.cst(1)) else { return FoldResult::Failed };
        let (p1, p2) = (a1.is_poison(), a2.is_poison());
        if p1 && p2 {
            return Self::poison();
        }
        if s1.len() != 1 {
            return FoldResult::Failed;
        }
        let expand = |a: &Attribute<'a>, n: i64| -> Option<Vec<Scalar>> {
            let c = Const::try_from(a).ok().filter(|c| c.elements)?;
            Some((0..n as usize).map(|i| c.values[if c.is_splat() { 0 } else { i }]).collect())
        };
        let e2 = if p2 { Vec::new() } else { expand(a2, s2[0]).unwrap_or_default() };
        let e1 = if p1 { Vec::new() } else { expand(a1, s1[0]).unwrap_or_default() };
        if (!p2 && e2.is_empty()) || (!p1 && e1.is_empty()) {
            return FoldResult::Failed;
        }
        let poison_elem = if !p1 { e1[0] } else { e2[0] };
        let values: Vec<Scalar> = mask
            .iter()
            .map(|&m| {
                if m == POISON {
                    poison_elem
                } else if m < s1[0] {
                    if p1 { poison_elem } else { e1[m as usize] }
                } else if p2 {
                    poison_elem
                } else {
                    e2[(m - s1[0]) as usize]
                }
            })
            .collect();
        Self::attr(Const { ty: self.b.result_ty(op), values, elements: true }.into())
    }

    fn shape_cast(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        let src = self.b.operand(op, 0);
        if (*self.b.value_type(src)) == rt {
            return Self::value(src);
        }
        if let Some(prev) = self.b.def_of::<vector::ShapeCastOp<'a>>(self.b.operand(self.op, 0)) {
            let s = self.b.operand(prev, 0);
            self.b.set_operand(op, 0, s);
            return FoldResult::InPlace;
        }
        if let Some(t) = self.b.def_of::<vector::TransposeOp<'a>>(self.b.operand(self.op, 0)) {
            if self.b.order_preserving(t) {
                let s = self.b.operand(t, 0);
                self.b.set_operand(op, 0, s);
                return FoldResult::InPlace;
            }
            return FoldResult::Failed;
        }
        if let Some(bc) = self.b.def_of::<vector::BroadcastOp<'a>>(self.b.operand(self.op, 0))
            && self.b.operand_ty(bc, 0) == rt
        {
            return Self::value(self.b.operand(bc, 0));
        }
        match self.cst(0) {
            Some(a) if a.is_poison() => Self::poison(),
            Some(a) => match Const::try_from(a).ok().filter(|c| c.elements) {
                Some(c) => Self::attr(Const { ty: rt, ..c }.into()),
                None => FoldResult::Failed,
            },
            None => FoldResult::Failed,
        }
    }

    fn bitcast(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        let src = self.b.operand(op, 0);
        if (*self.b.value_type(src)) == rt {
            return Self::value(src);
        }
        if let Some(prev) = self.b.def_of::<vector::BitCastOp<'a>>(self.b.operand(self.op, 0)) {
            let s = self.b.operand(prev, 0);
            if (*self.b.value_type(s)) == rt {
                return Self::value(s);
            }
            self.b.set_operand(op, 0, s);
            return FoldResult::InPlace;
        }
        let Some(c) = self.dense(0) else { return FoldResult::Failed };
        if !c.is_splat() {
            return FoldResult::Failed;
        }
        let (se, de) = (elem(&c.ty).clone(), elem(&rt).clone());
        match (c.values[0], &se, &de) {
            (Scalar::Float(f), Type::Float(mlircontext::FloatKind::F16), Type::Float(mlircontext::FloatKind::F32)) => {
                let bits = f.bits as u32 & 0xffff;
                let packed = (bits << 16) | bits;
                let Some(v) = mlircontext::ApFloat::from_bits(mlircontext::FloatKind::F32, u64::from(packed)) else { return FoldResult::Failed };
                Self::attr(Const::splat(Scalar::Float(v), rt).into())
            }
            (Scalar::Int(i), Type::Integer { width: sw, .. }, Type::Integer { width: dw, .. }) if dw > sw && dw % sw == 0 => {
                let mut bits = i.unsigned() & ((1u128 << sw) - 1);
                let unit = bits;
                for _ in 0..dw / sw - 1 {
                    bits = (bits << sw) | unit;
                }
                Self::attr(Const::splat(Scalar::Int(ApInt::new(*dw, bits as i128)), rt).into())
            }
            _ => FoldResult::Failed,
        }
    }

    fn transpose(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        if let Some(a) = self.cst(0) {
            if a.is_poison() {
                return Self::poison();
            }
            if let Some(c) = Const::try_from(a).ok().filter(|c| c.elements && c.is_splat()) {
                return Self::attr(Const { ty: rt, ..c }.into());
            }
        }
        if self.b.operand_ty(op, 0) == rt && self.b.order_preserving(op) {
            return Self::value(self.b.operand(op, 0));
        }
        FoldResult::Failed
    }

    fn from_elements(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let elems = self.b.operands(op).to_vec();
        if let Some(&first) = elems.first()
            && let Some(te) = self.b.def_of::<vector::ToElementsOp<'a>>(first)
            && elems.iter().all(|e| self.b.defining_op(*e) == Some(te))
        {
            let input = self.b.operand(te, 0);
            if (*self.b.value_type(input)) == self.b.result_ty(op) && self.b.results(te) == elems {
                return Self::value(input);
            }
        }
        if elems.is_empty() || self.c.iter().any(|c| c.as_ref().is_none_or(Attribute::is_poison)) {
            return FoldResult::Failed;
        }
        let rt = self.b.result_ty(op);
        let et = elem(&rt).clone();
        if !matches!(et, Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return FoldResult::Failed;
        }
        let mut values = Vec::new();
        for c in self.c {
            let Some(s) = c.as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).map(|c| c.values[0]) else { return FoldResult::Failed };
            values.push(Self::numeric(s, &et));
        }
        Self::attr(Const { ty: rt, values, elements: true }.into())
    }

    fn to_elements(&mut self) -> FoldResult<'a> {
        let op = self.op;
        if let Some(fe) = self.b.def_of::<vector::FromElementsOp<'a>>(self.b.operand(self.op, 0)) {
            return FoldResult::Results(self.b.operands(fe).to_vec().iter().map(|v| Folded::Value(*v)).collect());
        }
        if let Some(bc) = self.b.def_of::<vector::BroadcastOp<'a>>(self.b.operand(self.op, 0)) {
            let s = self.b.operand(bc, 0);
            if vrank(self.b.value_type(s)).is_some() {
                return FoldResult::Failed;
            }
            let n = self.b.results(op).len();
            return FoldResult::Results(vec![Folded::Value(s); n]);
        }
        FoldResult::Failed
    }

    fn constant_mask(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let bounds = self.b.dense_array(op, "mask_dim_sizes");
        let rt = self.b.result_ty(op);
        let sizes = vshape(&rt).map_or(Vec::new(), |s| s.0);
        let splat = |v: bool| Self::attr(Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), rt.clone()).into());
        if sizes.is_empty() {
            return splat(bounds.first() == Some(&1));
        }
        if bounds == sizes {
            return splat(true);
        }
        if bounds.iter().all(|b| *b == 0) {
            return splat(false);
        }
        FoldResult::Failed
    }

    fn mask(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let region = self.b.region(op, 0);
        let Some(&block) = self.b.blocks(region).first() else { return FoldResult::Failed };
        let ops: Vec<OpId> = self.b.block_ops(block).collect();
        let passthru = self.b.operands(op).len() > 1;
        if ops.len() == 1 && !passthru {
            let y = ops[0];
            return FoldResult::Results(self.b.operands(y).to_vec().iter().map(|v| Folded::Value(*v)).collect());
        }
        if self.b.mask_format(self.b.operand(op, 0)) != Some(true) || ops.len() < 2 {
            return FoldResult::Failed;
        }
        let maskable = ops[0];
        let results = self.b.results(maskable).to_vec();
        self.b.move_op(maskable, mlircontext::At::Before(op));
        FoldResult::Results(results.into_iter().map(Folded::Value).collect())
    }

    fn extract_strided_slice(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        if self.b.operand_ty(op, 0) == rt {
            return Self::value(self.b.operand(op, 0));
        }
        if self.strided_from_insert_chain() {
            return FoldResult::InPlace;
        }
        let Some(c) = self.dense(0) else { return FoldResult::Failed };
        if c.is_splat() {
            return Self::attr(Const::splat(c.values[0], rt).into());
        }
        if self.b.ints(op, "strides").iter().any(|s| *s != 1) {
            return FoldResult::Failed;
        }
        let (Some((src, _)), Some((slice, _))) = (vshape(&c.ty), vshape(&rt)) else { return FoldResult::Failed };
        let st = strides(&src);
        let mut offsets = vec![0; slice.len()];
        for (i, o) in self.b.ints(op, "offsets").into_iter().enumerate() {
            offsets[i] = o;
        }
        let mut pos = offsets.clone();
        let mut values = Vec::new();
        loop {
            values.push(c.values[linearize(&pos, &st) as usize]);
            let mut d = pos.len();
            let more = loop {
                if d == 0 {
                    break false;
                }
                d -= 1;
                pos[d] += 1;
                if pos[d] < slice[d] + offsets[d] {
                    break true;
                }
                pos[d] = offsets[d];
            };
            if !more {
                break;
            }
        }
        Self::attr(Const { ty: rt, values, elements: true }.into())
    }

    fn strided_from_insert_chain(&mut self) -> bool {
        let op = self.op;
        let (eo, es, esz) = (self.b.ints(op, "offsets"), self.b.ints(op, "strides"), self.b.ints(op, "sizes"));
        let src_rank = vrank(&self.b.operand_ty(op, 0));
        let mut ins = self.b.def_of::<vector::InsertStridedSliceOp<'a>>(self.b.operand(self.op, 0));
        while let Some(i) = ins {
            if src_rank != vrank(&self.b.operand_ty(i, 0)) {
                return false;
            }
            let (io, is) = (self.b.ints(i, "offsets"), self.b.ints(i, "strides"));
            if eo.len() > io.len() {
                return false;
            }
            let (ishape, _) = vshape(&self.b.operand_ty(i, 0)).unwrap_or_default();
            let (mut partial, mut disjoint) = (false, false);
            let mut diffs = Vec::new();
            for dim in 0..eo.len() {
                if es[dim] != is[dim] {
                    return false;
                }
                let (start, offset, size) = (io[dim], eo[dim], esz[dim]);
                let end = start + ishape[dim];
                if start <= offset && offset < end {
                    if offset + size > end {
                        partial = true;
                    }
                    diffs.push(offset - start);
                    continue;
                }
                disjoint = true;
                break;
            }
            if !disjoint && !partial {
                let v = self.b.operand(i, 0);
                self.b.set_operand(op, 0, v);
                self.b.set_prop(op, "offsets", Attribute::int_array(&diffs));
                return true;
            }
            if !disjoint {
                return false;
            }
            ins = self.b.def_of::<vector::InsertStridedSliceOp<'a>>(self.b.operand(i, 1));
        }
        false
    }

    fn transfer_read(&mut self) -> FoldResult<'a> {
        if let Some(v) = self.fold_raw() {
            return Self::value(v);
        }
        if self.b.transfer_in_bounds(self.op) || self.b.transfer_full_mask(self.op) {
            return FoldResult::InPlace;
        }
        if let f @ FoldResult::InPlace = self.memref_cast() {
            return f;
        }
        self.tensor_cast()
    }

    fn transfer_write(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let b = &*self.b;
        let base = b.operand(op, 1);
        let tensor = matches!(b.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        if tensor && let Some(read) = b.def_of::<vector::TransferReadOp<'a>>(b.operand(op, 0)) {
            let (rp, wp) = (b.perm(read), b.perm(op));
            let minor = |p: &Option<Perm>| p.as_ref().is_some_and(Perm::minor_identity);
            let zero = |vs: Vec<ValueId>| vs.iter().all(|v| b.const_index(*v) == Some(0));
            let rshape = vshape(&b.result_ty(read)).map(|s| s.0);
            let tshape = (*b.value_type(base)).shape().map(|d| d.iter().map(|x| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>());
            if b.transfer_rank(op) != 0
                && b.transfer_rank(read) != 0
                && minor(&rp)
                && minor(&wp)
                && b.transfer_rank(read) == b.transfer_rank(op)
                && !b.out_of_bounds(read)
                && !b.out_of_bounds(op)
                && b.transfer_mask(read).is_none()
                && b.transfer_mask(op).is_none()
                && b.value_type(b.operand(read, 0)) == b.value_type(base)
                && b.result_ty(read) == b.operand_ty(op, 0)
                && rshape == tshape
                && zero(b.transfer_indices(read))
                && zero(b.transfer_indices(op))
            {
                return Self::value(b.operand(read, 0));
            }
            if b.operand(read, 0) == base && b.transfer_indices(read) == b.transfer_indices(op) && b.prop(read, "permutation_map") == b.prop(op, "permutation_map") && b.result_ty(read) == b.operand_ty(op, 0) && b.transfer_mask(read).is_none() && b.transfer_mask(op).is_none() {
                return Self::value(b.operand(read, 0));
            }
        }
        if self.b.transfer_in_bounds(op) || self.b.transfer_full_mask(op) {
            return FoldResult::InPlace;
        }
        self.memref_cast()
    }

    fn fold_raw(&self) -> Option<ValueId> {
        let (b, op) = (&*self.b, self.op);
        let base = b.operand(op, 0);
        if !matches!(b.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some()) {
            return None;
        }
        let mut w = b.def_of::<vector::TransferWriteOp<'a>>(base);
        while let Some(write) = w {
            let same = !b.out_of_bounds(write) && b.transfer_indices(write) == b.transfer_indices(op) && b.operand_ty(write, 0) == b.result_ty(op) && b.prop(write, "permutation_map") == b.prop(op, "permutation_map") && b.transfer_mask(write).is_none() && b.transfer_mask(op).is_none();
            if same {
                return Some(b.operand(write, 0));
            }
            if !b.disjoint_transfers(write, op) {
                break;
            }
            w = b.def_of::<vector::TransferWriteOp<'a>>(b.operand(write, 1));
        }
        None
    }

    fn tensor_cast(&mut self) -> FoldResult<'a> {
        let op = self.op;
        let mut changed = false;
        for i in 0..self.b.operands(op).len() {
            let v = self.b.operand(op, i);
            let Some(cast) = self.b.def_of::<tensor::CastOp<'a>>(v) else { continue };
            let src = self.b.operand(cast, 0);
            if preserves_static(self.b.value_type(v), self.b.value_type(src)) {
                self.b.set_operand(op, i, src);
                changed = true;
            }
        }
        if changed { FoldResult::InPlace } else { FoldResult::Failed }
    }

    fn memref_cast(&mut self) -> FoldResult<'a> {
        if self.b.fold_memref_cast(self.op, None) { FoldResult::InPlace } else { FoldResult::Failed }
    }
}





/// Whether casting `source` to `target` keeps every static dim (upstream
/// `tensor::preservesStaticInformation`)
pub(super) fn preserves_static(source: &Type<'_>, target: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(t)) = (source, target) else { return false };
    let (Some(ss), Some(ts)) = (&s.shape, &t.shape) else { return false };
    s.kind == ShapedKind::Tensor && t.kind == s.kind && s.elem == t.elem && s.extras == t.extras && ss.len() == ts.len() && !ss.iter().zip(ts).any(|(a, b)| matches!(a, Dim::Static(_)) && !matches!(b, Dim::Static(_)))
}

pub(super) fn splat_source<'a, O: VectorRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<ValueId> {
    let d = b.def_of::<vector::BroadcastOp<'a>>(v)?;
    let s = b.operand(d, 0);
    vrank(b.value_type(s)).is_none().then_some(s)
}

pub(super) fn kind<'a, O: VectorRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<alloc::string::String> {
    match b.prop(op, "kind")? {
        Attribute::Extended { ext, .. } => Some(ext.inner()?.into()),
        _ => None,
    }
}

/// The type of `src` (a vector) indexed at `pos`
pub(super) fn extracted_ty<'a>(ty: &Type<'a>, n: usize) -> Type<'a> {
    let (shape, scal) = vshape(ty).expect("a vector");
    if n == shape.len() { elem(ty).clone() } else { Type::vector(&shape[n..], &scal[n..], elem(ty).clone()) }
}

/// A `vector.extract` of `src` at the static `pos`, at the insertion point
pub(super) fn vextract<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, src: ValueId, pos: &[i64]) -> ValueId {
    let source_ty = rw.ssa().value_type(src).clone();
    let result = extracted_ty(&source_ty, pos.len());
    let parts = vector::ExtractOpParts { source: src, dynamic_position: Vec::new(), source_ty, dynamic_position_ty: Type::Index, result };
    rw.put(vector::ExtractOp { static_position: Attribute::dense_i64(pos) }, vector::ExtractOp::state(parts, Vec::new(), None))
}

/// As [`vextract`] (upstream `createOrFold`): the new op is on the driver's worklist, which folds it
pub(super) fn vextract_or_fold<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, src: ValueId, pos: &[i64]) -> ValueId {
    vextract(rw, src, pos)
}

pub(super) fn replace_broadcast<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, ty: Type<'a>) -> bool {
    let source_ty = rw.ssa().value_type(src).clone();
    let state = vector::BroadcastOp::state(vector::BroadcastOpParts { source: src, source_ty, vector: ty }, Vec::new(), None);
    rw.replace_with(op, vector::BroadcastOp::default(), state);
    true
}

pub(super) fn replace_shape_cast<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, ty: Type<'a>) -> bool {
    let source_ty = rw.ssa().value_type(src).clone();
    let state = vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: src, source_ty, result: ty }, Vec::new(), None);
    rw.replace_with(op, vector::ShapeCastOp::default(), state);
    true
}

/// `v1 <kind> acc` (upstream `makeArithReduction`), selected by `mask` against `acc`; the new
/// ops are on the driver's worklist, which folds them
pub(crate) fn arith_reduction<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, kind: &str, v1: ValueId, acc: ValueId, fastmath: Option<Attribute<'a>>, mask: Option<ValueId>) -> ValueId {
    let ty = rw.ssa().value_type(v1).clone();
    let float = matches!(elem(&ty), Type::Float(_));
    let f = if float { fastmath } else { None };
    let (lhs, rhs, result) = (v1, acc, ty.clone());
    let r = match (kind, float) {
        ("add", false) => rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs, rhs, result }, Vec::new(), None)),
        ("add", true) => rw.put(arith::AddF { fastmath: f, ..Default::default() }, arith::AddF::state(arith::AddFParts { lhs, rhs, result }, Vec::new(), None)),
        ("mul", false) => rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs, rhs, result }, Vec::new(), None)),
        ("mul", true) => rw.put(arith::MulF { fastmath: f, ..Default::default() }, arith::MulF::state(arith::MulFParts { lhs, rhs, result }, Vec::new(), None)),
        ("and", _) => rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs, rhs, result }, Vec::new(), None)),
        ("or", _) => rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs, rhs, result }, Vec::new(), None)),
        ("xor", _) => rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs, rhs, result }, Vec::new(), None)),
        ("maxnumf", _) => rw.put(arith::MaxNumF { fastmath: f, ..Default::default() }, arith::MaxNumF::state(arith::MaxNumFParts { lhs, rhs, result }, Vec::new(), None)),
        ("maximumf", _) => rw.put(arith::MaximumF { fastmath: f, ..Default::default() }, arith::MaximumF::state(arith::MaximumFParts { lhs, rhs, result }, Vec::new(), None)),
        ("minnumf", _) => rw.put(arith::MinNumF { fastmath: f, ..Default::default() }, arith::MinNumF::state(arith::MinNumFParts { lhs, rhs, result }, Vec::new(), None)),
        ("minimumf", _) => rw.put(arith::MinimumF { fastmath: f, ..Default::default() }, arith::MinimumF::state(arith::MinimumFParts { lhs, rhs, result }, Vec::new(), None)),
        ("maxsi", _) => rw.put(arith::MaxSI::default(), arith::MaxSI::state(arith::MaxSIParts { lhs, rhs, result }, Vec::new(), None)),
        ("minsi", _) => rw.put(arith::MinSI::default(), arith::MinSI::state(arith::MinSIParts { lhs, rhs, result }, Vec::new(), None)),
        ("maxui", _) => rw.put(arith::MaxUI::default(), arith::MaxUI::state(arith::MaxUIParts { lhs, rhs, result }, Vec::new(), None)),
        _ => rw.put(arith::MinUI::default(), arith::MinUI::state(arith::MinUIParts { lhs, rhs, result }, Vec::new(), None)),
    };
    match mask {
        Some(m) => {
            let condition_ty = rw.ssa().value_type(m).clone();
            let parts = arith::SelectParts { condition: m, true_value: r, false_value: acc, condition_ty, result: ty };
            rw.put(arith::Select::default(), arith::Select::state(parts, Vec::new(), None))
        }
        None => r,
    }
}

pub(super) fn types<'a, O: Registry>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

pub(super) fn replace_by<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: (T, OperationState<'a>)) -> OpId {
    rw.replace_with(op, new.0, new.1)
}

pub(super) fn put<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, new: (T, OperationState<'a>)) -> ValueId {
    rw.put(new.0, new.1)
}

pub(super) fn emit<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, new: (T, OperationState<'a>)) -> OpId {
    rw.create(new.0, new.1)
}

/// A masked load (`vector.maskedload` / `vector.expandload`) of an all-true mask → a
/// `vector.load`; of an all-false mask → its pass-through
pub(super) fn masked_load_fold<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let n = b.operands(op).len();
    match b.mask_format(b.operand(op, n - 2)) {
        Some(true) => {
            let base = b.operand(op, 0);
            let indices = b.operands(op)[1..n - 2].to_vec();
            let parts = vector::LoadOpParts { base, indices, base_ty: b.value_type(base).clone(), indices_ty: Type::Index, result: b.result_ty(op) };
            rw.replace_with(op, vector::LoadOp::default(), vector::LoadOp::state(parts, Vec::new(), None));
        }
        Some(false) => {
            let p = b.operand(op, n - 1);
            rw.replace_op(op, &[p]);
        }
        None => return false,
    }
    true
}

/// A masked store (`vector.maskedstore` / `vector.compressstore`) of an all-true mask → a
/// `vector.store`; of an all-false mask → nothing
pub(super) fn masked_store_fold<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let n = b.operands(op).len();
    match b.mask_format(b.operand(op, n - 2)) {
        Some(true) => {
            let (value_to_store, base) = (b.operand(op, n - 1), b.operand(op, 0));
            let indices = b.operands(op)[1..n - 2].to_vec();
            let parts = vector::StoreOpParts { value_to_store, base, indices, value_to_store_ty: b.value_type(value_to_store).clone(), base_ty: b.value_type(base).clone(), indices_ty: Type::Index };
            rw.replace_with(op, vector::StoreOp::default(), vector::StoreOp::state(parts, Vec::new(), None));
        }
        Some(false) => rw.erase_op(op),
        None => return false,
    }
    true
}

pub(super) fn masking_op<'a, O: VectorRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<OpId> {
    let p = b.parent_op(op)?;
    (b.is::<vector::MaskOp<'a>>(p)).then_some(p)
}


/// `add(contract(a, b, 0), o)` → `contract(a, b, o)`: a new contraction accumulating into `o`
pub(super) fn contract_add<'a, O: VectorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    for (x, other) in [(0, 1), (1, 0)] {
        let b = rw.ssa();
        let (v, o) = (b.operand(op, x), b.operand(op, other));
        let Some(c) = b.def_of::<vector::ContractionOp<'a>>(v) else { continue };
        let acc = b.operand(c, 2);
        let Some(k) = b.def_of::<arith::Constant<'a>>(acc) else { continue };
        let zero = b.get::<arith::Constant<'a>>(k).and_then(|k| Const::try_from(&k.value).ok()).is_some_and(|c| c.values.iter().all(|s| match s {
            Scalar::Int(i) => i.is_zero(),
            Scalar::Float(f) => f.bits == 0,
            Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => false,
        }));
        if !zero {
            continue;
        }
        let Some(props) = b.get::<vector::ContractionOp<'a>>(c).cloned() else { continue };
        let (lhs, rhs) = (b.operand(c, 0), b.operand(c, 1));
        let parts = vector::ContractionOpParts {
            lhs,
            rhs,
            acc: o,
            lhs_ty: b.value_type(lhs).clone(),
            rhs_ty: b.value_type(rhs).clone(),
            acc_ty: b.value_type(o).clone(),
            result: b.value_type(v).clone(),
        };
        rw.replace_with(op, props, vector::ContractionOp::state(parts, Vec::new(), None));
        return true;
    }
    false
}

pub(super) fn zero_based_seq<'a, O: VectorRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> bool {
    let Some((s, sc)) = vshape(b.value_type(v)) else { return false };
    if s.len() != 1 || sc[0] {
        return false;
    }
    if b.def_of::<vector::StepOp<'a>>(v).is_some() {
        return true;
    }
    let Some(c) = b.constant_of(v).and_then(|a| Const::try_from(&a).ok()).filter(|c| c.elements) else { return false };
    (0..s[0] as usize).all(|i| c.values.get(if c.is_splat() { 0 } else { i }).and_then(|x| x.int()).map(|x| x.signed()) == Some(i as i128))
}

pub(super) fn vscale_multiplier<'a, O: VectorRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    if b.def_of::<vector::VectorScaleOp<'a>>(v).is_some() {
        return Some(1);
    }
    let m = b.def_of::<arith::MulI<'a>>(v)?;
    let (l, r) = (b.operand(m, 0), b.operand(m, 1));
    if b.def_of::<vector::VectorScaleOp<'a>>(l).is_some() {
        return b.const_index(r);
    }
    if b.def_of::<vector::VectorScaleOp<'a>>(r).is_some() {
        return b.const_index(l);
    }
    None
}

// ---- canonicalization patterns ----

/// `FoldUnusedShuffleOperand` (upstream's canonicalization pattern of the name)
pub struct FoldUnusedShuffleOperand;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldUnusedShuffleOperand {
    const NAME: &'static str = "FoldUnusedShuffleOperand";

    fn matches(op: &O) -> bool {
        Contains::<vector::Shuffle<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let mask = b.dense_array(op, "mask");
        let rt = b.result_ty(op);
        let poison = |t: Type<'a>| (ub::PoisonOp { value: Some(Attribute::dialect("ub.poison", "")), ..Default::default() }, ub::PoisonOp::state(ub::PoisonOpParts { result: t }, Vec::new(), None));
        if mask.iter().all(|m| *m == POISON) {
            replace_by(rw, op, poison(rt));
            return true;
        }
        let lead = vshape(&b.operand_ty(op, 0)).and_then(|(s, _)| s.first().copied()).unwrap_or(1);
        let is_poison = |v: ValueId| b.def_of::<ub::PoisonOp<'a>>(v).is_some();
        let used = [mask.iter().any(|m| *m != POISON && *m < lead), mask.iter().any(|m| *m != POISON && *m >= lead)];
        for i in 0..2 {
            let v = b.operand(op, i);
            if !used[i] && !is_poison(v) {
                let t = b.value_type(v).clone();
                rw.set_before(op);
                let p = put(rw, poison(t));
                rw.modify(op, |b| b.set_operand(op, i, p));
                return true;
            }
        }
        false
    }
}

/// `ShuffleSplat` (upstream's canonicalization pattern of the name)
pub struct ShuffleSplat;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ShuffleSplat {
    const NAME: &'static str = "ShuffleSplat";

    fn matches(op: &O) -> bool {
        Contains::<vector::Shuffle<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(s) = splat_source(b, b.operand(op, 0)) else { return false };
        if splat_source(b, b.operand(op, 1)) != Some(s) {
            return false;
        }
        let rt = b.result_ty(op);
        replace_broadcast(rw, op, s, rt)
    }
}

/// `ShuffleInterleave` (upstream's canonicalization pattern of the name)
pub struct ShuffleInterleave;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ShuffleInterleave {
    const NAME: &'static str = "ShuffleInterleave";

    fn matches(op: &O) -> bool {
        Contains::<vector::Shuffle<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = b.result_ty(op);
        let Some((rs, rsc)) = vshape(&rt) else { return false };
        if rsc.contains(&true) || rs.len() != 1 {
            return false;
        }
        let (t1, t2) = (b.operand_ty(op, 0), b.operand_ty(op, 1));
        let n1: i64 = vshape(&t1).map_or(1, |s| s.0.iter().product());
        if t1 != t2 || n1 * 2 != rs[0] {
            return false;
        }
        let mask = b.dense_array(op, "mask");
        let half = rs[0] / 2;
        if (0..half).any(|i| mask[2 * i as usize] != i || mask[2 * i as usize + 1] != half + i) {
            return false;
        }
        let (a, c) = (b.operand(op, 0), b.operand(op, 1));
        { let new__ = (vector::InterleaveOp { ..Default::default() }, vector::InterleaveOp::state(vector::InterleaveOpParts { lhs: a, rhs: c, lhs_ty: rw.ssa().value_type(a).clone(), result: rt }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `Canonicalize0DShuffleOp` (upstream's canonicalization pattern of the name)
pub struct Canonicalize0DShuffleOp;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for Canonicalize0DShuffleOp {
    const NAME: &'static str = "Canonicalize0DShuffleOp";

    fn matches(op: &O) -> bool {
        Contains::<vector::Shuffle<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let t1 = b.operand_ty(op, 0);
        let mask = b.dense_array(op, "mask");
        if vrank(&t1) != Some(0) || mask.len() != 1 {
            return false;
        }
        let rt = Type::vector(&[1], &[false], elem(&t1).clone());
        let src = if mask[0] == 0 { b.operand(op, 0) } else { b.operand(op, 1) };
        replace_broadcast(rw, op, src, rt)
    }
}

/// `CanonicalizeContractAddI` (upstream's canonicalization pattern of the name)
pub struct CanonicalizeContractAddI;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for CanonicalizeContractAddI {
    const NAME: &'static str = "CanonicalizeContractAddI";

    fn matches(op: &O) -> bool {
        Contains::<arith::AddI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        contract_add(rw, op)
    }
}

/// `CanonicalizeContractAddF` (upstream's canonicalization pattern of the name)
pub struct CanonicalizeContractAddF;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for CanonicalizeContractAddF {
    const NAME: &'static str = "CanonicalizeContractAddF";

    fn matches(op: &O) -> bool {
        Contains::<arith::AddF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        contract_add(rw, op)
    }
}
