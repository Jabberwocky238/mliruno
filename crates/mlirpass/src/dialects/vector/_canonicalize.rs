use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{tensor, vector_hand};

use mlirformat::{arith, Attribute, Dim, ShapedKind, Type};

use super::vshape;
use crate::{Body, Def, Fold, Folded, OpId, ValueId};
use mlirformat::{ApInt, Const, Scalar};
use mlirformat::vector;
use mlirformat::ub;

const POISON: i64 = -1;

fn vrank(t: &Type<'_>) -> Option<usize> {
    vshape(t).map(|s| s.0.len())
}

fn elem<'x, 'a>(t: &'x Type<'a>) -> &'x Type<'a> {
    t.element_type()
}

fn strides(shape: &[i64]) -> Vec<i64> {
    let mut out = vec![1; shape.len()];
    for i in (0..shape.len().saturating_sub(1)).rev() {
        out[i] = out[i + 1] * shape[i + 1];
    }
    out
}

fn linearize(pos: &[i64], strides: &[i64]) -> i64 {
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

impl<'a> Body<'a> {
    fn dense_array(&self, op: OpId, name: &str) -> Vec<i64> {
        self[op].get(name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
    }

    fn set_dense_array(&mut self, op: OpId, name: &str, v: &[i64]) {
        self[op].set(name, Attribute::dense_i64(&v));
    }

    fn static_position(&self, op: OpId) -> Vec<i64> {
        self.dense_array(op, "static_position")
    }

    fn fixed_operands(&self, op: OpId) -> usize {
        if self[op].is::<vector::InsertOp>() { 2 } else { 1 }
    }

    fn has_dynamic_position(&self, op: OpId) -> bool {
        self[op].operands().len() > self.fixed_operands(op)
    }

    fn mixed_position(&self, op: OpId) -> Vec<Result<i64, ValueId>> {
        let dynamic_operands = self[op].operands();
        let mut dynamic = dynamic_operands[self.fixed_operands(op)..].iter();
        self.static_position(op).into_iter().map(|p| if p == Dim::DYNAMIC { Err(*dynamic.next().expect("dynamic position")) } else { Ok(p) }).collect()
    }

    fn set_mixed_position(&mut self, op: OpId, pos: &[Result<i64, ValueId>]) {
        let mut operands: Vec<ValueId> = self[op].operands()[..self.fixed_operands(op)].to_vec();
        operands.extend(pos.iter().filter_map(|p| p.err()));
        let statics: Vec<i64> = pos.iter().map(|p| p.unwrap_or(Dim::DYNAMIC)).collect();
        self.set_operands(op, operands);
        self.set_dense_array(op, "static_position", &statics);
    }


    fn operand_ty(&self, op: OpId, i: usize) -> Type<'a> {
        self[self[op].operands()[i]].ty.clone()
    }

    fn broadcast_like(&self, op: OpId) -> bool {
        if self[op].is::<vector::BroadcastOp>() { true } else if self[op].is::<vector::ShapeCastOp>() {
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
}

/// The vector ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum VectorFold {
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

crate::patterns::canonicalize::op_folds!(implement_folds, Folder::fold_op;
    vector::ExtractOp => VectorFold::Extract,
    vector::InsertOp => VectorFold::Insert,
    vector::BroadcastOp => VectorFold::Broadcast,
    vector_hand::Shuffle => VectorFold::Shuffle,
    vector::ShapeCastOp => VectorFold::ShapeCast,
    vector::BitCastOp => VectorFold::Bitcast,
    vector::TransposeOp => VectorFold::Transpose,
    vector::FromElementsOp => VectorFold::FromElements,
    vector::ToElementsOp => VectorFold::ToElements,
    vector::ConstantMaskOp => VectorFold::ConstantMask,
    vector::MaskOp => VectorFold::Mask,
    vector::MultiDimReductionOp => VectorFold::MultiReduction,
    vector::InsertStridedSliceOp => VectorFold::InsertStridedSlice,
    vector::ExtractStridedSliceOp => VectorFold::ExtractStridedSlice,
    vector::LoadOp => VectorFold::Load,
    vector::MaskedLoadOp => VectorFold::Maskedload,
    vector::StoreOp => VectorFold::Store,
    vector::MaskedStoreOp => VectorFold::Maskedstore,
    vector::TransferReadOp => VectorFold::TransferRead,
    vector::TransferWriteOp => VectorFold::TransferWrite,
);

pub struct Folder<'b, 'a> {
    pub b: &'b mut Body<'a>,
    pub op: OpId,
    pub c: &'b [Option<Attribute<'a>>],
}

impl<'a> Folder<'_, 'a> {
    fn value(v: ValueId) -> Fold<'a> {
        Folded::Value(v).into()
    }

    fn attr(a: Attribute<'a>) -> Fold<'a> {
        Folded::Attr(a).into()
    }

    fn poison() -> Fold<'a> {
        Self::attr(Attribute::dialect("ub.poison", ""))
    }

    fn cst(&self, i: usize) -> Option<&Attribute<'a>> {
        self.c.get(i)?.as_ref()
    }

    fn dense(&self, i: usize) -> Option<Const<'a>> {
        Const::try_from(self.cst(i)?).ok().filter(|c| c.elements)
    }

    fn fold_op(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: VectorFold) -> Fold<'a> {
        Folder { b, op, c }.fold(kind)
    }

    fn fold(&mut self, kind: VectorFold) -> Fold<'a> {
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
                    return Self::value(self.b[self.op].operands()[0]);
                }
                Fold::Failed
            }
            VectorFold::InsertStridedSlice => {
                if self.b.operand_ty(self.op, 0) == self.b.operand_ty(self.op, 1) {
                    return Self::value(self.b[self.op].operands()[0]);
                }
                Fold::Failed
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

    fn extract(&mut self) -> Fold<'a> {
        let (b, op) = (&*self.b, self.op);
        let src = b[op].operands()[0];
        if b.static_position(op).is_empty() && b[src].ty == b.result_ty(op) {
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
        let steps: [fn(&mut Self) -> Option<Fold<'a>>; 8] = [Self::extract_chain, Self::extract_insert_transpose, Self::extract_broadcast, Self::extract_shuffle, Self::extract_shape_cast, Self::extract_strided, Self::extract_insert_strided, Self::extract_from_elements];
        for s in steps {
            if let Some(f) = s(self) {
                return f;
            }
        }
        if in_place { Fold::InPlace } else { Fold::Failed }
    }

    fn extract_dense(&self) -> Option<Fold<'a>> {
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

    fn extract_chain(&mut self) -> Option<Fold<'a>> {
        let op = self.op;
        let mut current = self.b.def_of::<vector::ExtractOp>(self.b[self.op].operands()[0])?;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let mut global: Vec<i64> = self.b.static_position(op).into_iter().rev().collect();
        loop {
            if self.b.has_dynamic_position(current) {
                return None;
            }
            global.extend(self.b.static_position(current).into_iter().rev());
            match self.b.def_of::<vector::ExtractOp>(self.b[current].operands()[0]) {
                Some(n) => current = n,
                None => break,
            }
        }
        let src = self.b[current].operands()[0];
        self.b.set_operand(op, 0, src);
        global.reverse();
        self.b.set_dense_array(op, "static_position", &global);
        Some(Fold::InPlace)
    }

    fn extract_insert_transpose(&mut self) -> Option<Fold<'a>> {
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
        let mut from = self.b[op].operands()[0];
        loop {
            let def = self.b.def_op(from);
            let insert = def.filter(|d| self.b[*d].is::<vector::InsertOp>());
            let transpose = def.filter(|d| self.b[*d].is::<vector::TransposeOp>());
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
                from = self.b[t].operands()[0];
                continue;
            }
            let ins = insert.expect("an insert");
            if self.b.has_dynamic_position(ins) {
                return None;
            }
            let inserted = self.b.static_position(ins);
            if inserted[..] == position[..extracted_rank] {
                let v = self.b[ins].operands()[0];
                return can_fold(&position, extracted_rank).then(|| Self::value(v));
            }
            if inserted.len() <= position.len() && position[..inserted.len()] == inserted[..] {
                position.drain(..inserted.len());
                extracted_rank = position.len() - sentinels.len();
                let v = self.b[ins].operands()[0];
                return self.extract_in_place(v, &position, extracted_rank, can_fold(&position, extracted_rank));
            }
            let contained = position.len() <= inserted.len() && inserted[..position.len()] == position[..];
            let intersects = position.iter().zip(&inserted).all(|(a, b)| *a < 0 || *b < 0 || a == b);
            if contained || intersects {
                return None;
            }
            from = self.b[ins].operands()[1];
        }
        let ok = can_fold(&position, extracted_rank);
        self.extract_in_place(from, &position, extracted_rank, ok)
    }

    fn extract_in_place(&mut self, source: ValueId, position: &[i64], rank: usize, can_fold: bool) -> Option<Fold<'a>> {
        if source == self.b[self.op].operands()[0] || !can_fold {
            return None;
        }
        self.b.set_dense_array(self.op, "static_position", &position[..rank]);
        self.b.set_operand(self.op, 0, source);
        Some(Fold::InPlace)
    }

    fn extract_broadcast(&mut self) -> Option<Fold<'a>> {
        let op = self.op;
        let def = self.b.def_op(self.b[op].operands()[0]).filter(|d| self.b.broadcast_like(*d))?;
        let input = self.b[def].operands()[0];
        let rt = self.b.result_ty(op);
        if rt == self.b[input].ty {
            return Some(Self::value(input));
        }
        let (in_shape, _) = vshape(&self.b[input].ty).unwrap_or_default();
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
        Some(Fold::InPlace)
    }

    fn extract_shuffle(&mut self) -> Option<Fold<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let sh = self.b.def_of::<vector_hand::Shuffle>(self.b[self.op].operands()[0])?;
        if vrank(&self.b.result_ty(sh)) != Some(1) {
            return None;
        }
        let n = vshape(&self.b.operand_ty(sh, 0))?.0[0];
        let mask = self.b.dense_array(sh, "mask");
        let idx = mask[self.b.static_position(op)[0] as usize];
        let (src, i) = if idx < n { (self.b[sh].operands()[0], idx) } else { (self.b[sh].operands()[1], idx - n) };
        self.b.set_operand(op, 0, src);
        self.b.set_dense_array(op, "static_position", &[i]);
        Some(Fold::InPlace)
    }

    fn extract_shape_cast(&mut self) -> Option<Fold<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let sc = self.b.def_of::<vector::ShapeCastOp>(self.b[self.op].operands()[0])?;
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
        let src = self.b[sc].operands()[0];
        self.b.set_operand(op, 0, src);
        Some(Fold::InPlace)
    }

    fn has_zero_d(&self, op: OpId) -> bool {
        let b = &*self.b;
        b[op].operands().iter().chain(&b[op].results).any(|v| vrank(&b[*v].ty) == Some(0))
    }

    fn extract_strided(&mut self) -> Option<Fold<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let es = self.b.def_of::<vector::ExtractStridedSliceOp>(self.b[self.op].operands()[0])?;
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
        let s = self.b[es].operands()[0];
        self.b.set_operand(op, 0, s);
        self.b.set_dense_array(op, "static_position", &pos);
        Some(Fold::InPlace)
    }

    fn insert_strided_chain(&mut self, offsets: Vec<i64>, dest_rank: usize, set: impl FnOnce(&mut Body<'a>, OpId, ValueId, Vec<i64>)) -> Option<Fold<'a>> {
        let mut ins = self.b.def_of::<vector::InsertStridedSliceOp>(self.b[self.op].operands()[0])?;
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
                let v = self.b[ins].operands()[0];
                set(self.b, self.op, v, diffs);
                return Some(Fold::InPlace);
            }
            ins = self.b.def_of::<vector::InsertStridedSliceOp>(self.b[ins].operands()[1])?;
        }
    }

    fn extract_insert_strided(&mut self) -> Option<Fold<'a>> {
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

    fn extract_from_elements(&mut self) -> Option<Fold<'a>> {
        let op = self.op;
        if self.b.has_dynamic_position(op) {
            return None;
        }
        let fe = self.b.def_of::<vector::FromElementsOp>(self.b[self.op].operands()[0])?;
        let vt = self.b.result_ty(fe);
        let (shape, scal) = vshape(&vt)?;
        if scal.contains(&true) || self.b.result_ty(op) != *elem(&vt) {
            return None;
        }
        let idx = linearize(&self.b.static_position(op), &strides(&shape));
        Some(Self::value(self.b[fe].operands()[idx as usize]))
    }

    fn insert(&mut self) -> Fold<'a> {
        let op = self.op;
        let (v, dest) = (self.b[op].operands()[0], self.b[op].operands()[1]);
        if self.b.static_position(op).is_empty() && self.b[v].ty == self.b.result_ty(op) {
            return Self::value(v);
        }
        let in_place = self.fold_constant_positions();
        if let Some(prev) = self.b.def_of::<vector::InsertOp>(dest)
            && self.b.mixed_position(op) == self.b.mixed_position(prev)
        {
            let d = self.b[prev].operands()[1];
            self.b.set_operand(op, 1, d);
            return Fold::InPlace;
        }
        if self.b.static_position(op).contains(&POISON) {
            return Self::poison();
        }
        if let Some(f) = self.insert_dense() {
            return f;
        }
        if in_place { Fold::InPlace } else { Fold::Failed }
    }

    fn insert_dense(&self) -> Option<Fold<'a>> {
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
        if n > 256 && self.b[self.b[op].results[0]].uses.len() != 1 {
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

    fn broadcast(&mut self) -> Fold<'a> {
        let op = self.op;
        let src = self.b[op].operands()[0];
        let rt = self.b.result_ty(op);
        if self.b[src].ty == rt {
            return Self::value(src);
        }
        if let Some(sc) = self.b.def_of::<vector::ShapeCastOp>(self.b[self.op].operands()[0]) {
            let st = self.b.operand_ty(sc, 0);
            if broadcastable(&st, &rt) {
                let (s, _) = vshape(&st).unwrap_or_default();
                let (c, _) = vshape(&self.b.result_ty(sc)).unwrap_or_default();
                let n = s.len().min(c.len());
                if s[s.len() - n..] == c[c.len() - n..] {
                    let inner = self.b[sc].operands()[0];
                    self.b.set_operand(op, 0, inner);
                    return Fold::InPlace;
                }
            }
        }
        let Some(a) = self.cst(0) else { return Fold::Failed };
        if a.is_poison() {
            return Self::poison();
        }
        let Ok(c) = Const::try_from(a) else {
            if let Attribute::Float { lit, ty: Some(t) } = a
                && *t == *elem(&rt)
                && let Ok(d) = mlirformat::Parser::read(&alloc::format!("dense<{lit}> : {rt}"), |p| p.attr())
            {
                return Self::attr(d.owned());
            }
            return Fold::Failed;
        };
        if !c.is_splat() || (!c.elements && c.ty != *elem(&rt)) {
            return Fold::Failed;
        }
        Self::attr(Const::splat(c.values[0], rt).into())
    }

    fn shuffle(&mut self) -> Fold<'a> {
        let op = self.op;
        let (t1, t2) = (self.b.operand_ty(op, 0), self.b.operand_ty(op, 1));
        let Some((s1, _)) = vshape(&t1) else { return Fold::Failed };
        if s1.is_empty() {
            return Fold::Failed;
        }
        let s2 = vshape(&t2).map_or(Vec::new(), |s| s.0);
        let mask = self.b.dense_array(op, "mask");
        let step = |begin: i64, width: i64| mask.len() as i64 == width && mask.iter().enumerate().all(|(i, m)| *m == begin + i as i64);
        if step(0, s1[0]) {
            return Self::value(self.b[op].operands()[0]);
        }
        if step(s1[0], s2[0]) {
            return Self::value(self.b[op].operands()[1]);
        }
        let (q1, q2) = (self.cst(0).is_some_and(Attribute::is_poison), self.cst(1).is_some_and(Attribute::is_poison));
        if q1 || q2 {
            let new: Vec<i64> = mask.iter().map(|&m| if m != POISON && ((q1 && m < s1[0]) || (q2 && m >= s1[0])) { POISON } else { m }).collect();
            if new != mask {
                self.b.set_dense_array(op, "mask", &new);
                return Fold::InPlace;
            }
        }
        let (Some(a1), Some(a2)) = (self.cst(0), self.cst(1)) else { return Fold::Failed };
        let (p1, p2) = (a1.is_poison(), a2.is_poison());
        if p1 && p2 {
            return Self::poison();
        }
        if s1.len() != 1 {
            return Fold::Failed;
        }
        let expand = |a: &Attribute<'a>, n: i64| -> Option<Vec<Scalar>> {
            let c = Const::try_from(a).ok().filter(|c| c.elements)?;
            Some((0..n as usize).map(|i| c.values[if c.is_splat() { 0 } else { i }]).collect())
        };
        let e2 = if p2 { Vec::new() } else { expand(a2, s2[0]).unwrap_or_default() };
        let e1 = if p1 { Vec::new() } else { expand(a1, s1[0]).unwrap_or_default() };
        if (!p2 && e2.is_empty()) || (!p1 && e1.is_empty()) {
            return Fold::Failed;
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

    fn shape_cast(&mut self) -> Fold<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        let src = self.b[op].operands()[0];
        if self.b[src].ty == rt {
            return Self::value(src);
        }
        if let Some(prev) = self.b.def_of::<vector::ShapeCastOp>(self.b[self.op].operands()[0]) {
            let s = self.b[prev].operands()[0];
            self.b.set_operand(op, 0, s);
            return Fold::InPlace;
        }
        if let Some(t) = self.b.def_of::<vector::TransposeOp>(self.b[self.op].operands()[0]) {
            if self.b.order_preserving(t) {
                let s = self.b[t].operands()[0];
                self.b.set_operand(op, 0, s);
                return Fold::InPlace;
            }
            return Fold::Failed;
        }
        if let Some(bc) = self.b.def_of::<vector::BroadcastOp>(self.b[self.op].operands()[0])
            && self.b.operand_ty(bc, 0) == rt
        {
            return Self::value(self.b[bc].operands()[0]);
        }
        match self.cst(0) {
            Some(a) if a.is_poison() => Self::poison(),
            Some(a) => match Const::try_from(a).ok().filter(|c| c.elements) {
                Some(c) => Self::attr(Const { ty: rt, ..c }.into()),
                None => Fold::Failed,
            },
            None => Fold::Failed,
        }
    }

    fn bitcast(&mut self) -> Fold<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        let src = self.b[op].operands()[0];
        if self.b[src].ty == rt {
            return Self::value(src);
        }
        if let Some(prev) = self.b.def_of::<vector::BitCastOp>(self.b[self.op].operands()[0]) {
            let s = self.b[prev].operands()[0];
            if self.b[s].ty == rt {
                return Self::value(s);
            }
            self.b.set_operand(op, 0, s);
            return Fold::InPlace;
        }
        let Some(c) = self.dense(0) else { return Fold::Failed };
        if !c.is_splat() {
            return Fold::Failed;
        }
        let (se, de) = (elem(&c.ty).clone(), elem(&rt).clone());
        match (c.values[0], &se, &de) {
            (Scalar::Float(f), Type::Float(mlirformat::FloatKind::F16), Type::Float(mlirformat::FloatKind::F32)) => {
                let bits = f.bits as u32 & 0xffff;
                let packed = (bits << 16) | bits;
                let Some(v) = mlirformat::ApFloat::from_bits(mlirformat::FloatKind::F32, u64::from(packed)) else { return Fold::Failed };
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
            _ => Fold::Failed,
        }
    }

    fn transpose(&mut self) -> Fold<'a> {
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
            return Self::value(self.b[op].operands()[0]);
        }
        Fold::Failed
    }

    fn from_elements(&mut self) -> Fold<'a> {
        let op = self.op;
        let elems = self.b[op].operands();
        if let Some(&first) = elems.first()
            && let Some(te) = self.b.def_of::<vector::ToElementsOp>(first)
            && elems.iter().all(|e| self.b.def_op(*e) == Some(te))
        {
            let input = self.b[te].operands()[0];
            if self.b[input].ty == self.b.result_ty(op) && self.b[te].results == elems {
                return Self::value(input);
            }
        }
        if elems.is_empty() || self.c.iter().any(|c| c.as_ref().is_none_or(Attribute::is_poison)) {
            return Fold::Failed;
        }
        let rt = self.b.result_ty(op);
        let et = elem(&rt).clone();
        if !matches!(et, Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return Fold::Failed;
        }
        let mut values = Vec::new();
        for c in self.c {
            let Some(s) = c.as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).map(|c| c.values[0]) else { return Fold::Failed };
            values.push(Self::numeric(s, &et));
        }
        Self::attr(Const { ty: rt, values, elements: true }.into())
    }

    fn to_elements(&mut self) -> Fold<'a> {
        let op = self.op;
        if let Some(fe) = self.b.def_of::<vector::FromElementsOp>(self.b[self.op].operands()[0]) {
            return Fold::Results(self.b[fe].operands().iter().map(|v| Folded::Value(*v)).collect());
        }
        if let Some(bc) = self.b.def_of::<vector::BroadcastOp>(self.b[self.op].operands()[0]) {
            let s = self.b[bc].operands()[0];
            if vrank(&self.b[s].ty).is_some() {
                return Fold::Failed;
            }
            let n = self.b[op].results.len();
            return Fold::Results(vec![Folded::Value(s); n]);
        }
        Fold::Failed
    }

    fn constant_mask(&mut self) -> Fold<'a> {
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
        Fold::Failed
    }

    fn mask(&mut self) -> Fold<'a> {
        let op = self.op;
        let region = self.b[op].regions()[0];
        let Some(&block) = self.b[region].blocks.first() else { return Fold::Failed };
        let ops = self.b.block_ops(block);
        let passthru = self.b[op].operands().len() > 1;
        if ops.len() == 1 && !passthru {
            let y = ops[0];
            return Fold::Results(self.b[y].operands().iter().map(|v| Folded::Value(*v)).collect());
        }
        if self.b.mask_format(self.b[op].operands()[0]) != Some(true) || ops.len() < 2 {
            return Fold::Failed;
        }
        let maskable = ops[0];
        let results = self.b[maskable].results.clone();
        for r in &results {
            self.b.drop_value_uses(*r);
        }
        self.b.detach(maskable);
        self.b.insert_before(maskable, op);
        Fold::Results(results.into_iter().map(Folded::Value).collect())
    }

    fn extract_strided_slice(&mut self) -> Fold<'a> {
        let op = self.op;
        let rt = self.b.result_ty(op);
        if self.b.operand_ty(op, 0) == rt {
            return Self::value(self.b[op].operands()[0]);
        }
        if self.strided_from_insert_chain() {
            return Fold::InPlace;
        }
        let Some(c) = self.dense(0) else { return Fold::Failed };
        if c.is_splat() {
            return Self::attr(Const::splat(c.values[0], rt).into());
        }
        if self.b.ints(op, "strides").iter().any(|s| *s != 1) {
            return Fold::Failed;
        }
        let (Some((src, _)), Some((slice, _))) = (vshape(&c.ty), vshape(&rt)) else { return Fold::Failed };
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
        let mut ins = self.b.def_of::<vector::InsertStridedSliceOp>(self.b[self.op].operands()[0]);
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
                let v = self.b[i].operands()[0];
                self.b.set_operand(op, 0, v);
                self.b[op].set("offsets", Attribute::int_array(&diffs));
                return true;
            }
            if !disjoint {
                return false;
            }
            ins = self.b.def_of::<vector::InsertStridedSliceOp>(self.b[i].operands()[1]);
        }
        false
    }

    fn transfer_read(&mut self) -> Fold<'a> {
        if let Some(v) = self.fold_raw() {
            return Self::value(v);
        }
        if self.b.transfer_in_bounds(self.op) || self.b.transfer_full_mask(self.op) {
            return Fold::InPlace;
        }
        if let f @ Fold::InPlace = self.memref_cast() {
            return f;
        }
        self.tensor_cast()
    }

    fn transfer_write(&mut self) -> Fold<'a> {
        let op = self.op;
        let b = &*self.b;
        let base = b[op].operands()[1];
        let tensor = matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        if tensor && let Some(read) = b.def_of::<vector::TransferReadOp>(b[op].operands()[0]) {
            let (rp, wp) = (b.perm(read), b.perm(op));
            let minor = |p: &Option<Perm>| p.as_ref().is_some_and(Perm::minor_identity);
            let zero = |vs: Vec<ValueId>| vs.iter().all(|v| b.const_index(*v) == Some(0));
            let rshape = vshape(&b.result_ty(read)).map(|s| s.0);
            let tshape = b[base].ty.shape().map(|d| d.iter().map(|x| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>());
            if b.transfer_rank(op) != 0
                && b.transfer_rank(read) != 0
                && minor(&rp)
                && minor(&wp)
                && b.transfer_rank(read) == b.transfer_rank(op)
                && !b.out_of_bounds(read)
                && !b.out_of_bounds(op)
                && b.transfer_mask(read).is_none()
                && b.transfer_mask(op).is_none()
                && b[b[read].operands()[0]].ty == b[base].ty
                && b.result_ty(read) == b.operand_ty(op, 0)
                && rshape == tshape
                && zero(b.transfer_indices(read))
                && zero(b.transfer_indices(op))
            {
                return Self::value(b[read].operands()[0]);
            }
            if b[read].operands()[0] == base && b.transfer_indices(read) == b.transfer_indices(op) && b[read].get("permutation_map") == b[op].get("permutation_map") && b.result_ty(read) == b.operand_ty(op, 0) && b.transfer_mask(read).is_none() && b.transfer_mask(op).is_none() {
                return Self::value(b[read].operands()[0]);
            }
        }
        if self.b.transfer_in_bounds(op) || self.b.transfer_full_mask(op) {
            return Fold::InPlace;
        }
        self.memref_cast()
    }

    fn fold_raw(&self) -> Option<ValueId> {
        let (b, op) = (&*self.b, self.op);
        let base = b[op].operands()[0];
        if !matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some()) {
            return None;
        }
        let mut w = b.def_of::<vector::TransferWriteOp>(base);
        while let Some(write) = w {
            let same = !b.out_of_bounds(write) && b.transfer_indices(write) == b.transfer_indices(op) && b.operand_ty(write, 0) == b.result_ty(op) && b[write].get("permutation_map") == b[op].get("permutation_map") && b.transfer_mask(write).is_none() && b.transfer_mask(op).is_none();
            if same {
                return Some(b[write].operands()[0]);
            }
            if !b.disjoint_transfers(write, op) {
                break;
            }
            w = b.def_of::<vector::TransferWriteOp>(b[write].operands()[1]);
        }
        None
    }

    fn tensor_cast(&mut self) -> Fold<'a> {
        let op = self.op;
        let mut changed = false;
        for i in 0..self.b[op].operands().len() {
            let v = self.b[op].operands()[i];
            let Some(cast) = self.b.def_of::<tensor::CastOp>(v) else { continue };
            let src = self.b[cast].operands()[0];
            if Body::preserves_static(&self.b[v].ty, &self.b[src].ty) {
                self.b.set_operand(op, i, src);
                changed = true;
            }
        }
        if changed { Fold::InPlace } else { Fold::Failed }
    }

    fn memref_cast(&mut self) -> Fold<'a> {
        if self.b.fold_memref_cast(self.op, None) { Fold::InPlace } else { Fold::Failed }
    }
}

impl<'a> Body<'a> {
    pub fn mask_format(&self, mask: ValueId) -> Option<bool> {
        let d = self.def_op(mask)?;
        if self[d].is::<arith::Constant>() {
                let c = Const::try_from(&self[d].get("value")?).ok().filter(|c| c.elements)?;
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
            } else if self[d].is::<vector::ConstantMaskOp>() {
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
            } else if self[d].is::<vector::CreateMaskOp>() {
                for o in &self[d].operands() {
                    if let Some(c) = self.def_of::<arith::Constant>(*o).and_then(|c| Const::try_from(&self[c].get("value")?).ok()).and_then(|c| c.as_int())
                        && c.signed() <= 0
                    {
                        return Some(false);
                    }
                }
                None
            } else { None }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Perm {
    dims: usize,
    results: Vec<Option<usize>>,
}

impl Perm {
    fn parse(body: &str) -> Option<Self> {
        let (dims, results) = body.trim().trim_start_matches('<').trim_end_matches('>').split_once("->")?;
        let list = |t: &str| -> Vec<String> { t.trim().trim_start_matches('(').trim_end_matches(')').split(',').map(|x| x.trim().into()).filter(|x: &String| !x.is_empty()).collect() };
        let dims = list(dims.split('[').next()?).len();
        let results = list(results).into_iter().map(|r| if r == "0" { Some(None) } else { r.strip_prefix('d')?.parse().ok().map(Some) }).collect::<Option<Vec<_>>>()?;
        Some(Self { dims, results })
    }

    fn minor_identity(&self) -> bool {
        let n = self.results.len();
        n <= self.dims && self.results.iter().enumerate().all(|(i, r)| *r == Some(self.dims - n + i))
    }
}

use alloc::string::String;

impl<'a> Body<'a> {
    fn perm(&self, op: OpId) -> Option<Perm> {
        match self[op].get("permutation_map")? {
            Attribute::Builtin { body, .. } => Perm::parse(&body),
            _ => None,
        }
    }

    fn transfer_rank(&self, op: OpId) -> usize {
        let v = if self[op].is::<vector::TransferReadOp>() { self.result_ty(op) } else { self.operand_ty(op, 0) };
        vrank(&v).unwrap_or(0)
    }

    fn transfer_indices(&self, op: OpId) -> Vec<ValueId> {
        self.xfer_parts(op).1
    }

    fn transfer_mask(&self, op: OpId) -> Option<ValueId> {
        self.xfer_parts(op).3
    }

    fn in_bounds(&self, op: OpId) -> Vec<bool> {
        match self[op].get("in_bounds") {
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
        let shaped = if self[op].is::<vector::TransferReadOp>() { self.operand_ty(op, 0) } else { self.operand_ty(op, 1) };
        let sshape: Vec<i64> = shaped.shape().map_or(Vec::new(), |d| d.iter().map(|x| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC }).collect());
        let vt = if self[op].is::<vector::TransferReadOp>() { self.result_ty(op) } else { self.operand_ty(op, 0) };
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
        self[op].set("in_bounds", Attribute::Array(new.into_iter().map(Attribute::Bool).collect()));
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
        let vt = |o: OpId| if self[o].is::<vector::TransferReadOp>() { self.result_ty(o) } else { self.operand_ty(o, 0) };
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

fn splat_source(b: &Body<'_>, v: ValueId) -> Option<ValueId> {
    let d = b.def_of::<vector::BroadcastOp>(v)?;
    let s = b[d].operands()[0];
    vrank(&b[s].ty).is_none().then_some(s)
}

fn kind(b: &Body<'_>, op: OpId) -> Option<alloc::string::String> {
    match b[op].get("kind")? {
        Attribute::Extended { ext, .. } => Some(ext.inner()?.into()),
        _ => None,
    }
}

impl<'a> crate::Rewriter<'_, 'a> {
    fn vextract(&mut self, src: ValueId, pos: &[i64]) -> ValueId {
        let ty = self.body[src].ty.clone();
        let (shape, scal) = vshape(&ty).expect("a vector");
        let rt = if pos.len() == shape.len() { elem(&ty).clone() } else { Type::vector(&shape[pos.len()..], &scal[pos.len()..], elem(&ty).clone()) };
        let o = self.emit(vector::ExtractOp { source: src, static_position: Attribute::dense_i64(pos), source_ty: self.body[src].ty.clone(), dynamic_position_ty: Type::Index, result: rt, ..Default::default() });
        self.body[o].results[0]
    }

    fn vextract_or_fold(&mut self, src: ValueId, pos: &[i64]) -> ValueId {
        let ty = self.body[src].ty.clone();
        let (shape, scal) = vshape(&ty).expect("a vector");
        let rt = if pos.len() == shape.len() { elem(&ty).clone() } else { Type::vector(&shape[pos.len()..], &scal[pos.len()..], elem(&ty).clone()) };
        self.emit_or_fold(vector::ExtractOp { source: src, static_position: Attribute::dense_i64(pos), source_ty: self.body[src].ty.clone(), dynamic_position_ty: Type::Index, result: rt, ..Default::default() })[0]
    }

    fn replace_broadcast(&mut self, op: OpId, src: ValueId, ty: Type<'a>) -> bool {
        let st = self.body[src].ty.clone();
        self.replace_by(op, vector::BroadcastOp { source: src, source_ty: st, vector: ty, ..Default::default() });
        true
    }

    fn replace_shape_cast(&mut self, op: OpId, src: ValueId, ty: Type<'a>) -> bool {
        let st = self.body[src].ty.clone();
        self.replace_by(op, vector::ShapeCastOp { source: src, source_ty: st, result: ty, ..Default::default() });
        true
    }

    pub fn arith_reduction(&mut self, kind: &str, v1: ValueId, acc: ValueId, fastmath: Option<Attribute<'a>>, mask: Option<ValueId>) -> ValueId {
        let ty = self.body[v1].ty.clone();
        let float = matches!(elem(&ty), Type::Float(_));
        let f = if float { fastmath } else { None };
        let (l, r, t) = (v1, acc, ty.clone());
        let new: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> = match (kind, float) {
            ("add", false) => alloc::boxed::Box::new(arith::AddI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("add", true) => alloc::boxed::Box::new(arith::AddF { lhs: l, rhs: r, fastmath: f, result: t, ..Default::default() }),
            ("mul", false) => alloc::boxed::Box::new(arith::MulI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("mul", true) => alloc::boxed::Box::new(arith::MulF { lhs: l, rhs: r, fastmath: f, result: t, ..Default::default() }),
            ("and", _) => alloc::boxed::Box::new(arith::AndI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("or", _) => alloc::boxed::Box::new(arith::OrI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("xor", _) => alloc::boxed::Box::new(arith::XOrI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("maxnumf", _) => alloc::boxed::Box::new(arith::MaxNumF { lhs: l, rhs: r, fastmath: f, result: t, ..Default::default() }),
            ("maximumf", _) => alloc::boxed::Box::new(arith::MaximumF { lhs: l, rhs: r, fastmath: f, result: t, ..Default::default() }),
            ("minnumf", _) => alloc::boxed::Box::new(arith::MinNumF { lhs: l, rhs: r, fastmath: f, result: t, ..Default::default() }),
            ("minimumf", _) => alloc::boxed::Box::new(arith::MinimumF { lhs: l, rhs: r, fastmath: f, result: t, ..Default::default() }),
            ("maxsi", _) => alloc::boxed::Box::new(arith::MaxSI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("minsi", _) => alloc::boxed::Box::new(arith::MinSI { lhs: l, rhs: r, result: t, ..Default::default() }),
            ("maxui", _) => alloc::boxed::Box::new(arith::MaxUI { lhs: l, rhs: r, result: t, ..Default::default() }),
            _ => alloc::boxed::Box::new(arith::MinUI { lhs: l, rhs: r, result: t, ..Default::default() }),
        };
        let r = self.emit_boxed_or_fold(new)[0];
        match mask {
            Some(m) => self.emit_or_fold(arith::Select { condition: m, true_value: r, false_value: acc, condition_ty: self.body[m].ty.clone(), result: ty, ..Default::default() })[0],
            None => r,
        }
    }
}

fn masking_op(b: &Body<'_>, op: OpId) -> Option<OpId> {
    let p = b.parent_op(op)?;
    (b[p].is::<vector::MaskOp>()).then_some(p)
}

pub struct VectorCanon;


fn contract_add(rw: &mut crate::Rewriter<'_, '_>, op: OpId) -> bool {
    for (x, other) in [(0, 1), (1, 0)] {
        let b = &*rw.body;
        let (v, o) = (b[op].operands()[x], b[op].operands()[other]);
        let Some(c) = b.def_of::<vector::ContractionOp>(v) else { continue };
        let acc = b[c].operands()[2];
        let Some(k) = b.def_of::<arith::Constant>(acc) else { continue };
        let zero = b[k].get("value").and_then(|a| Const::try_from(&a).ok()).is_some_and(|c| c.values.iter().all(|s| match s {
            Scalar::Int(i) => i.is_zero(),
            Scalar::Float(f) => f.bits == 0,
            Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => false,
        }));
        if !zero {
            continue;
        }
        let mut map = crate::Mapping::default();
        map.map(acc, o);
        rw.set_before(op);
        let n = rw.clone(c, &mut map);
        let r = rw.body[n].results[0];
        rw.replace_op(op, &[r]);
        return true;
    }
    false
}

fn zero_based_seq(b: &Body<'_>, v: ValueId) -> bool {
    let Some((s, sc)) = vshape(&b[v].ty) else { return false };
    if s.len() != 1 || sc[0] {
        return false;
    }
    if b.def_of::<vector::StepOp>(v).is_some() {
        return true;
    }
    let Some(c) = b.constant_of(v).and_then(|a| Const::try_from(&a).ok()).filter(|c| c.elements) else { return false };
    (0..s[0] as usize).all(|i| c.values.get(if c.is_splat() { 0 } else { i }).and_then(|x| x.int()).map(|x| x.signed()) == Some(i as i128))
}

fn vscale_multiplier(b: &Body<'_>, v: ValueId) -> Option<i64> {
    if b.def_of::<vector::VectorScaleOp>(v).is_some() {
        return Some(1);
    }
    let m = b.def_of::<arith::MulI>(v)?;
    let (l, r) = (b[m].operands()[0], b[m].operands()[1]);
    if b.def_of::<vector::VectorScaleOp>(l).is_some() {
        return b.const_index(r);
    }
    if b.def_of::<vector::VectorScaleOp>(r).is_some() {
        return b.const_index(l);
    }
    None
}

impl VectorCanon {
    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ArithCanon::materialize(value, ty)
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(ElideUnitDimsInMultiDimReduction);
        set.add(ElideSingleElementReduction);
        set.add(ExtractOpFromBroadcast);
        set.add(ExtractOpFromCreateMask);
        set.add(ExtractOpFromConstantMask);
        set.add(ExtractToShapeCast);
        set.add(FoldExtractFromInsertUnitDim);
        set.add(ExtractFromShapeCastToShapeCast);
        set.add(ExtractFromFromElements);
        set.add(ToElementsOfBroadcast);
        set.add(FromElementsAsBroadcast);
        set.add(FromElementsToShapeCast);
        set.add(BroadcastFolder);
        set.add(BroadcastToShapeCast);
        set.add(ShuffleSplat);
        set.add(ShuffleInterleave);
        set.add(Canonicalize0DShuffleOp);
        set.add(FoldUnusedShuffleOperand);
        set.add(InsertToBroadcast);
        set.add(InsertSplatToSplat);
        set.add(InsertChainFullyInitialized);
        set.add(FoldInsertStridedSliceSplat);
        set.add(FoldInsertStridedSliceOfExtract);
        set.add(InsertStridedSliceConstantFolder);
        set.add(StridedSliceFolder);
        set.add(InterleaveDeinterleaveFolder);
        set.add(TransferReadAfterWriteToBroadcast);
        set.add(SwapExtractSliceOfTransferWrite);
        set.add(StridedSliceCreateMaskFolder);
        set.add(StridedSliceConstantMaskFolder);
        set.add(StridedSliceBroadcast);
        set.add(StridedSliceSplat);
        set.add(ContiguousExtractStridedSliceToExtract);
        set.add(FoldWaw);
        set.add(MaskedLoadFolder);
        set.add(MaskedStoreFolder);
        set.add(GatherFolder);
        set.add(FoldContiguousGather);
        set.add(ScatterFolder);
        set.add(FoldContiguousScatter);
        set.add(ExpandLoadFolder);
        set.add(CompressStoreFolder);
        set.add(ShapeCastCreateMaskFolderTrailingOneDim);
        set.add(ShapeCastBroadcastFolder);
        set.add(FoldShapeCastOfFromElements);
        set.add(FoldTransposeCreateMask);
        set.add(FoldTransposeShapeCast);
        set.add(TransposeFolder);
        set.add(FoldTransposeSplat);
        set.add(FoldTransposeFromElements);
        set.add(FoldTransposeBroadcast);
        set.add(CanonicalizeContractAddI);
        set.add(CanonicalizeContractAddF);
        set.add(CreateMaskFolder);
        set.add(CanonicalizeEmptyMaskOp);
        set.add(StepCompareFolder);
    }
}

impl VectorCanon {
    pub fn to_vector_patterns(set: &mut crate::PatternSet) {
        set.add(CreateMaskFolder);
        set.add(MaskedLoadFolder);
        set.add(MaskedStoreFolder);
        set.add(GatherFolder);
        set.add(ScatterFolder);
        set.add(ExpandLoadFolder);
        set.add(CompressStoreFolder);
        set.add(StridedSliceConstantMaskFolder);
        set.add(TransposeFolder);
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector_hand::Shuffle)]
    fn fold_unused_shuffle_operand<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector_hand::Shuffle<'a>) -> bool {
        let b = &*rw.body;
        let mask = b.dense_array(op, "mask");
        let rt = b.result_ty(op);
        let poison = |t: Type<'a>| ub::PoisonOp { value: Some(Attribute::dialect("ub.poison", "")), result: t, ..Default::default() };
        if mask.iter().all(|m| *m == POISON) {
            rw.replace_by(op, poison(rt));
            return true;
        }
        let lead = vshape(&b.operand_ty(op, 0)).and_then(|(s, _)| s.first().copied()).unwrap_or(1);
        let is_poison = |v: ValueId| b.def_of::<ub::PoisonOp>(v).is_some();
        let used = [mask.iter().any(|m| *m != POISON && *m < lead), mask.iter().any(|m| *m != POISON && *m >= lead)];
        for i in 0..2 {
            let v = b[op].operands()[i];
            if !used[i] && !is_poison(v) {
                let t = b[v].ty.clone();
                rw.set_before(op);
                let p = rw.put(poison(t));
                rw.modify(op, |b| b.set_operand(op, i, p));
                return true;
            }
        }
        false
    }

    #[rewrite(vector_hand::Shuffle)]
    fn shuffle_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector_hand::Shuffle<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        if splat_source(b, b[op].operands()[1]) != Some(s) {
            return false;
        }
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector_hand::Shuffle)]
    fn shuffle_interleave<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector_hand::Shuffle<'a>) -> bool {
        let b = &*rw.body;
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
        let (a, c) = (b[op].operands()[0], b[op].operands()[1]);
        rw.replace_by(op, vector::InterleaveOp { lhs: a, rhs: c, lhs_ty: rw.body[a].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector_hand::Shuffle)]
    fn canonicalize0_d_shuffle_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector_hand::Shuffle<'a>) -> bool {
        let b = &*rw.body;
        let t1 = b.operand_ty(op, 0);
        let mask = b.dense_array(op, "mask");
        if vrank(&t1) != Some(0) || mask.len() != 1 {
            return false;
        }
        let rt = Type::vector(&[1], &[false], elem(&t1).clone());
        let src = if mask[0] == 0 { b[op].operands()[0] } else { b[op].operands()[1] };
        rw.replace_broadcast(op, src, rt)
    }

    #[rewrite(arith::AddI)]
    fn canonicalize_contract_add_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        contract_add(rw, op)
    }

    #[rewrite(arith::AddF)]
    fn canonicalize_contract_add_f<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddF<'a>) -> bool {
        contract_add(rw, op)
    }

    #[rewrite(tensor::InsertSliceOp)]
    fn swap_extract_slice_of_transfer_write<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::InsertSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let unit = |l: &[mlirformat::interfaces::types::Ofr]| l.iter().all(|x| b.ofr_int(*x) == Some(1));
        let ins = b.slice_lists(op);
        if !unit(&ins[2]) {
            return false;
        }
        let Some(ext) = b.def_of::<tensor::ExtractSliceOp>(b[op].operands()[0]) else { return false };
        let exl = b.slice_lists(ext);
        let ext_r = b[ext].results[0];
        if !unit(&exl[2]) || b[ext_r].uses.len() != 1 {
            return false;
        }
        let Some(write) = b.def_of::<vector::TransferWriteOp>(b[ext].operands()[0]) else { return false };
        if b[write].results.first().is_none_or(|r| b[*r].uses.len() != 1) {
            return false;
        }
        let src_ty = b[b[op].operands()[0]].ty.clone();
        if vrank(&src_ty) != Some(b.transfer_rank(write)) && src_ty.shape().map(|s| s.len()) != Some(b.transfer_rank(write)) {
            return false;
        }
        if !exl[0].iter().all(|x| b.ofr_int(*x) == Some(0)) || !b.transfer_indices(write).iter().all(|v| b.const_index(*v) == Some(0)) {
            return false;
        }
        if ins[1].len() != exl[1].len() || ins[1].iter().zip(&exl[1]).any(|(x, y)| x != y && (b.ofr_int(*x).is_none() || b.ofr_int(*x) != b.ofr_int(*y))) {
            return false;
        }
        let Some(perm) = b.perm(write) else { return false };
        let base_ty = b[b[write].operands()[1]].ty.clone();
        let Some(tshape) = base_ty.shape().map(|d| d.iter().map(|x| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC }).collect::<Vec<i64>>()) else { return false };
        let written: Vec<i64> = perm.results.iter().map(|r| r.map_or(0, |d| tshape[d])).collect();
        let vec = b[write].operands()[0];
        if b.transfer_mask(write).is_some() || vshape(&b[vec].ty).map(|s| s.0) != Some(written) {
            return false;
        }
        let indices = b.transfer_indices(write);
        let Some(pmap) = b[write].typed::<vector::TransferWriteOp>().map(|w| w.permutation_map.clone()) else { return false };
        let dest = b[op].operands()[1];
        rw.set_before(op);
        let slice = rw.emit(crate::patterns::slice::extract_slice(&rw.body, dest, &ins, src_ty.clone()));
        let sv = rw.body[slice].results[0];
        let in_bounds = Attribute::Array(vec![Attribute::Bool(false); perm.results.len()]);
        let vt = rw.body[vec].ty.clone();
        let wv = rw.put(vector::TransferWriteOp { value_to_store: vec, base: sv, indices: indices.to_vec(), permutation_map: pmap, in_bounds, value_to_store_ty: vt, base_ty: src_ty.clone(), indices_ty: Type::Index, result: vec![src_ty], ..Default::default() });
        rw.modify(op, |b| b.set_operand(op, 0, wv));
        true
    }
