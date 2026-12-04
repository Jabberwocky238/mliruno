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

#[crate::patterns]
impl VectorCanon {
    #[rewrite(vector::MultiDimReductionOp)]
    fn elide_unit_dims_in_multi_dim_reduction<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MultiDimReductionOp<'a>) -> bool {
        let b = &*rw.body;
        let (shape, _) = vshape(&b.operand_ty(op, 0)).unwrap_or_default();
        let reduced = b.dense_array(op, "reduction_dims");
        if shape.iter().enumerate().any(|(i, d)| reduced.contains(&(i as i64)) && *d != 1) {
            return false;
        }
        let Some(k) = kind(b, op) else { return false };
        let mask_op = masking_op(b, op);
        let root = mask_op.unwrap_or(op);
        let mask = mask_op.map(|m| b[m].operands()[0]);
        let (src, acc) = (b[op].operands()[0], b[op].operands()[1]);
        let dt = b.result_ty(op);
        rw.set_before(root);
        let (cast, mask) = if let Some((ds, dsc)) = vshape(&dt) {
            let mask = mask.map(|m| {
                let mt = Type::vector(&ds, &dsc, Type::int(1));
                let o = rw.emit(vector::ShapeCastOp { source: m, source_ty: rw.body[m].ty.clone(), result: mt, ..Default::default() });
                rw.body[o].results[0]
            });
            let o = rw.emit(vector::ShapeCastOp { source: src, source_ty: rw.body[src].ty.clone(), result: dt, ..Default::default() });
            (rw.body[o].results[0], mask)
        } else {
            let mask = mask.map(|m| {
                let r = vrank(&rw.body[m].ty).unwrap_or(0);
                rw.vextract(m, &vec![0; r])
            });
            let r = vrank(&rw.body[src].ty).unwrap_or(0);
            (rw.vextract(src, &vec![0; r]), mask)
        };
        let r = rw.arith_reduction(&k, acc, cast, None, mask);
        rw.replace_op(root, &[r]);
        true
    }

    #[rewrite(vector::ReductionOp)]
    fn elide_single_element_reduction<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ReductionOp<'a>) -> bool {
        let b = &*rw.body;
        let (shape, _) = vshape(&b.operand_ty(op, 0)).unwrap_or_default();
        if !shape.is_empty() && shape[0] != 1 {
            return false;
        }
        let Some(k) = kind(b, op) else { return false };
        let mask_op = masking_op(b, op);
        let root = mask_op.unwrap_or(op);
        let mask = mask_op.map(|m| b[m].operands()[0]);
        let v = b[op].operands()[0];
        let acc = b[op].operands().get(1).copied();
        let fm = b[op].get("fastmath");
        rw.set_before(root);
        let mask = mask.map(|m| {
            let r = vrank(&rw.body[m].ty).unwrap_or(0);
            rw.vextract(m, &vec![0; r])
        });
        let r = vrank(&rw.body[v].ty).unwrap_or(0);
        let mut result = rw.vextract(v, &vec![0; r]);
        if let Some(a) = acc {
            result = rw.arith_reduction(&k, result, a, fm, mask);
        }
        rw.replace_op(root, &[result]);
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_op_from_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(def) = b.def_op(b[op].operands()[0]).filter(|d| b.broadcast_like(*d)) else { return false };
        let rt = b.result_ty(op);
        if vrank(&rt).is_none() {
            return false;
        }
        let src = b[def].operands()[0];
        if !broadcastable(&b[src].ty, &rt) {
            return false;
        }
        rw.replace_broadcast(op, src, rt)
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_op_from_create_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::CreateMaskOp>(b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        if vrank(&rt).is_none() {
            return false;
        }
        let operands = b[cm].operands();
        let pos = b.static_position(op);
        let (mshape, _) = vshape(&b.result_ty(cm)).unwrap_or_default();
        let mut unknown = false;
        let mut all_false = b.mask_format(b[op].operands()[0]) == Some(false);
        let mut i = 0;
        while !all_false && i < pos.len() {
            let Some(bound) = b.def_of::<arith::Constant>(operands[i]).and_then(|c| b.const_index(b[c].results[0])) else {
                unknown = true;
                i += 1;
                continue;
            };
            if pos[i] != Dim::DYNAMIC {
                all_false |= pos[i] >= bound;
            } else if bound < mshape[i] {
                unknown = true;
            }
            i += 1;
        }
        if all_false {
            let c: Attribute = Const::splat(Scalar::Int(ApInt::new(1, 0)), rt.clone()).into();
            rw.replace_by(op, arith::Constant { value: c, result: rt, ..Default::default() });
        } else if !unknown {
            { let o_: &[ValueId] = &operands[pos.len()..]; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        } else {
            return false;
        }
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_op_from_constant_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::ConstantMaskOp>(b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        let pos = b.static_position(op);
        let sizes = b.dense_array(cm, "mask_dim_sizes");
        let (mshape, _) = vshape(&b.result_ty(cm)).unwrap_or_default();
        let constant = |rw: &mut crate::Rewriter<'_, 'a>, v: bool| {
            let value: Attribute = match &rt {
                Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), rt.clone()).into(),
                _ => Attribute::Bool(v),
            };
            rw.replace_by(op, arith::Constant { value, result: rt.clone(), ..Default::default() });
        };
        for (i, p) in pos.iter().enumerate() {
            if *p == Dim::DYNAMIC {
                if sizes[i] == mshape[i] {
                    continue;
                }
                return false;
            }
            if *p >= sizes[i] {
                constant(rw, false);
                return true;
            }
        }
        if vrank(&rt).is_some() {
            let inner = sizes[pos.len()..].to_vec();
            rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&inner), result: rt, ..Default::default() });
        } else {
            constant(rw, true);
        }
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b.result_ty(op);
        let (Some(n), Some(m)) = (vshape(&rt).map(|(s, _)| s.iter().product::<i64>()), vshape(&b.operand_ty(op, 0)).map(|(s, _)| s.iter().product::<i64>())) else { return false };
        if vrank(&rt).is_none() || n != m {
            return false;
        }
        if !b.mixed_position(op).iter().all(|p| *p == Ok(0) || p.err().is_some_and(|v| b.ofr_int(mlirformat::interfaces::types::Ofr::V(v)) == Some(0))) {
            return false;
        }
        let src = b[op].operands()[0];
        rw.replace_by(op, vector::ShapeCastOp { source: src, source_ty: rw.body[src].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn fold_extract_from_insert_unit_dim<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        if b.has_dynamic_position(op) {
            return false;
        }
        let Some(ins) = b.def_of::<vector::InsertOp>(b[op].operands()[0]) else { return false };
        if b.has_dynamic_position(ins) {
            return false;
        }
        let (ep, ip) = (b.static_position(op), b.static_position(ins));
        if ep.len() >= ip.len() || ep[..] != ip[..ep.len()] {
            return false;
        }
        let Some((ss, _)) = vshape(&b.operand_ty(op, 0)) else { return false };
        if ss[ep.len()..].iter().any(|d| *d != 1) {
            return false;
        }
        let value = b[ins].operands()[0];
        let rt = b.result_ty(op);
        if vrank(&b[value].ty).is_some() { rw.replace_shape_cast(op, value, rt) } else { rw.replace_broadcast(op, value, rt) }
    }

    #[rewrite(vector::BroadcastOp)]
    fn broadcast_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let rt = b.result_ty(op);
        let (Some((ss, _)), Some((ds, _))) = (vshape(&b[src].ty), vshape(&rt)) else { return false };
        if ss.iter().product::<i64>() != ds.iter().product::<i64>() {
            return false;
        }
        rw.replace_by(op, vector::ShapeCastOp { source: src, source_ty: rw.body[src].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ShapeCastOp)]
    fn fold_shape_cast_of_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ShapeCastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(fe) = b.def_of::<vector::FromElementsOp>(b[op].operands()[0]) else { return false };
        let elems = b[fe].operands().to_vec();
        let rt = b.result_ty(op);
        { let o_: &[ValueId] = &elems; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: rt, ..Default::default() }) };
        true
    }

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

    #[rewrite(vector::ExtractOp)]
    fn extract_from_shape_cast_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(sc) = b.def_of::<vector::ShapeCastOp>(b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        let (Some((ts, _)), Some((ss, _))) = (vshape(&rt), vshape(&b.operand_ty(sc, 0))) else { return false };
        if ts.iter().product::<i64>() != ss.iter().product::<i64>() {
            return false;
        }
        let s = b[sc].operands()[0];
        rw.replace_shape_cast(op, s, rt)
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_from_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        if b.has_dynamic_position(op) {
            return false;
        }
        let rt = b.result_ty(op);
        let Some((rs, rsc)) = vshape(&rt) else { return false };
        let Some(fe) = b.def_of::<vector::FromElementsOp>(b[op].operands()[0]) else { return false };
        let Some((is, isc)) = vshape(&b.result_ty(fe)) else { return false };
        if rsc.contains(&true) || isc.contains(&true) {
            return false;
        }
        let mut first = b.static_position(op);
        first.extend(core::iter::repeat_n(0, rs.len()));
        let flat = linearize(&first, &strides(&is)) as usize;
        let n: i64 = rs.iter().product();
        let elems = b[fe].operands()[flat..flat + n as usize].to_vec();
        { let o_: &[ValueId] = &elems; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::ToElementsOp)]
    fn to_elements_of_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ToElementsOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let Some((ss, _)) = vshape(&b[src].ty) else { return false };
        let Some((ds, _)) = vshape(&b.operand_ty(op, 0)) else { return false };
        let et = elem(&b[src].ty).clone();
        let n: i64 = ss.iter().product();
        rw.set_before(op);
        let o = rw.emit(vector::ToElementsOp { source: src, source_ty: rw.body[src].ty.clone(), elements: (vec![et; n as usize]).to_vec(), ..Default::default() });
        let elems = rw.body[o].results.clone();
        let (dst_st, src_st) = (strides(&ds), strides(&ss));
        let count: i64 = ds.iter().product();
        let mut repl = Vec::new();
        for lin in 0..count {
            let mut rest = lin;
            let idx: Vec<i64> = dst_st.iter().map(|s| { let q = rest / s; rest %= s; q }).collect();
            let si: Vec<i64> = (0..ss.len()).map(|k| if ss[k] == 1 { 0 } else { idx[ds.len() - ss.len() + k] }).collect();
            repl.push(elems[linearize(&si, &src_st) as usize]);
        }
        rw.replace_op(op, &repl);
        true
    }

    #[rewrite(vector::FromElementsOp)]
    fn from_elements_as_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::FromElementsOp<'a>) -> bool {
        let b = &*rw.body;
        let e = &b[op].operands();
        if e.is_empty() || !e.iter().all(|v| *v == e[0]) {
            return false;
        }
        let (s, rt) = (e[0], b.result_ty(op));
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::FromElementsOp)]
    fn from_elements_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::FromElementsOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b.result_ty(op);
        let Some((rs, _)) = vshape(&rt) else { return false };
        let num: i64 = rs.iter().product();
        if num == 1 {
            return false;
        }
        let mut source = None;
        let mut combined = Vec::new();
        let mut expected = Vec::new();
        for (i, e) in b[op].operands().iter().enumerate() {
            let Some(ex) = b.def_of::<vector::ExtractOp>(*e) else { return false };
            let src = b[ex].operands()[0];
            if i == 0 {
                source = Some(src);
            } else if Some(src) != source {
                return false;
            }
            let pos = b.static_position(ex);
            let Some((shape, _)) = vshape(&b[src].ty).filter(|(shape, _)| shape.len() == pos.len()) else { return false };
            if i == 0 {
                let mut suffix = 1;
                let mut index = pos.len();
                while index > 0 && pos[index - 1] == 0 && suffix < num {
                    suffix *= shape[index - 1];
                    index -= 1;
                }
                if suffix != num {
                    return false;
                }
                expected = pos.clone();
                combined = pos[..index].to_vec();
            } else if expected != pos {
                return false;
            }
            for d in (0..expected.len()).rev() {
                expected[d] += 1;
                if expected[d] < shape[d] {
                    break;
                }
                expected[d] = 0;
            }
        }
        let Some(source) = source else { return false };
        rw.set_before(op);
        let x = rw.vextract_or_fold(source, &combined);
        rw.replace_shape_cast(op, x, rt)
    }

    #[rewrite(vector::BroadcastOp)]
    fn broadcast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let (s, rt) = (b[inner].operands()[0], b.result_ty(op));
        rw.replace_broadcast(op, s, rt)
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

    #[rewrite(vector::InsertOp)]
    fn insert_to_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertOp<'a>) -> bool {
        let b = &*rw.body;
        let vt = b.operand_ty(op, 0);
        let Some((vs, _)) = vshape(&vt) else { return false };
        let dt = b.operand_ty(op, 1);
        let dn: i64 = vshape(&dt).map_or(1, |s| s.0.iter().product());
        if dn != vs.iter().product::<i64>() {
            return false;
        }
        let v = b[op].operands()[0];
        rw.replace_broadcast(op, v, dt)
    }

    #[rewrite(vector::InsertOp)]
    fn insert_splat_to_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        if splat_source(b, b[op].operands()[1]) != Some(s) {
            return false;
        }
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::InsertOp)]
    fn insert_chain_fully_initialized<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertOp<'a>) -> bool {
        let b = &*rw.body;
        let dt = b.operand_ty(op, 1);
        let Some((ds, dsc)) = vshape(&dt) else { return false };
        if dsc.contains(&true) {
            return false;
        }
        let r = b[op].results[0];
        if b[r].uses.iter().any(|u| b[u.op].is::<vector::InsertOp>() && u.index == 1) {
            return false;
        }
        let mut chain = Vec::new();
        let mut current = Some(op);
        while let Some(c) = current {
            if b.has_dynamic_position(c) {
                return false;
            }
            chain.push(c);
            current = b.def_of::<vector::InsertOp>(b[c].operands()[1]);
            if let Some(n) = current && b[b[n].results[0]].uses.len() != 1 {
                return false;
            }
        }
        let size: i64 = ds.iter().product();
        let st = strides(&ds);
        let mut init = vec![false; size as usize];
        let mut count = 0;
        let mut pending = Vec::new();
        for c in chain {
            let pos = b.static_position(c);
            if pos.contains(&POISON) {
                return false;
            }
            let mut full = vec![0; ds.len()];
            full[..pos.len()].copy_from_slice(&pos);
            let begin = linearize(&full, &st);
            let v = b[c].operands()[0];
            let n: i64 = vshape(&b[v].ty).map_or(1, |s| s.0.iter().product());
            for i in begin..begin + n {
                if !init[i as usize] {
                    init[i as usize] = true;
                    count += 1;
                }
            }
            pending.push((begin, n, v));
            if count == size {
                break;
            }
        }
        if count != size {
            return false;
        }
        let mut elements = vec![None; size as usize];
        rw.set_before(op);
        for (begin, n, v) in pending.into_iter().rev() {
            let vt = rw.body[v].ty.clone();
            if vrank(&vt).is_none() {
                elements[begin as usize] = Some(v);
                continue;
            }
            let o = rw.emit(vector::ToElementsOp { source: v, source_ty: rw.body[v].ty.clone(), elements: (vec![elem(&vt).clone(); n as usize]).to_vec(), ..Default::default() });
            for (i, e) in rw.body[o].results.clone().into_iter().enumerate() {
                elements[begin as usize + i] = Some(e);
            }
        }
        let elements: Vec<ValueId> = elements.into_iter().map(|e| e.expect("fully initialized")).collect();
        { let o_: &[ValueId] = &elements; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: dt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::InsertStridedSliceOp)]
    fn fold_insert_strided_slice_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let dst = b[op].operands()[1];
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        if splat_source(b, dst) != Some(s) {
            return false;
        }
        rw.replace_op(op, &[dst]);
        true
    }

    #[rewrite(vector::InsertStridedSliceOp)]
    fn fold_insert_strided_slice_of_extract<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(es) = b.def_of::<vector::ExtractStridedSliceOp>(b[op].operands()[0]) else { return false };
        let dst = b[op].operands()[1];
        if b[es].operands()[0] != dst || b[es].get("strides") != b[op].get("strides") || b[es].get("offsets") != b[op].get("offsets") {
            return false;
        }
        rw.replace_op(op, &[dst]);
        true
    }

    #[rewrite(vector::InsertStridedSliceOp)]
    fn insert_strided_slice_constant_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let (src, dst) = (b[op].operands()[0], b[op].operands()[1]);
        let (Some(da), Some(sa)) = (b.constant_of(dst), b.constant_of(src)) else { return false };
        let dt = b[dst].ty.clone();
        let Some((ds, dsc)) = vshape(&dt) else { return false };
        if dsc.contains(&true) {
            return false;
        }
        let dn: i64 = ds.iter().product();
        if dn > 256 && b[dst].uses.len() != 1 {
            return false;
        }
        if da.is_poison() || sa.is_poison() || b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let (Ok(dc), Ok(sc)) = (Const::try_from(&da), Const::try_from(&sa)) else { return false };
        let Some((ss, _)) = vshape(&b[src].ty) else { return false };
        let rank_diff = ds.len() - ss.len();
        let offsets = b.ints(op, "offsets");
        let dst_st = strides(&ds);
        let mut values: Vec<Scalar> = (0..dn as usize).map(|i| dc.values[if dc.is_splat() { 0 } else { i }]).collect();
        let sn: i64 = ss.iter().product();
        let mut pos = offsets.clone();
        let mut k = 0usize;
        loop {
            values[linearize(&pos, &dst_st) as usize] = sc.values[if sc.is_splat() { 0 } else { k }];
            k += 1;
            if k as i64 >= sn {
                break;
            }
            let mut d = pos.len();
            loop {
                if d == rank_diff {
                    break;
                }
                d -= 1;
                pos[d] += 1;
                if pos[d] < ss[d - rank_diff] + offsets[d] {
                    break;
                }
                pos[d] = offsets[d];
            }
        }
        let c: Attribute = Const { ty: dt.clone(), values, elements: true }.into();
        rw.replace_by(op, arith::Constant { value: c, result: dt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(first) = b.def_of::<vector::ExtractStridedSliceOp>(b[op].operands()[0]) else { return false };
        if [op, first].iter().any(|o| b.ints(*o, "strides").iter().any(|s| *s != 1)) {
            return false;
        }
        let (o1, s1, o2, s2) = (b.ints(first, "offsets"), b.ints(first, "sizes"), b.ints(op, "offsets"), b.ints(op, "sizes"));
        let src = b[first].operands()[0];
        let Some(shape) = b[src].ty.shape().map(|d| d.iter().map(|x| if let mlirformat::Dim::Static(n) | mlirformat::Dim::Scalable(n) = x { *n } else { 0 }).collect::<Vec<i64>>()) else { return false };
        let rank = o1.len().max(o2.len());
        let offsets: Vec<i64> = (0..rank).map(|i| o1.get(i).copied().unwrap_or(0) + o2.get(i).copied().unwrap_or(0)).collect();
        let sizes: Vec<i64> = (0..rank).map(|i| s2.get(i).or(s1.get(i)).copied().unwrap_or(shape[i])).collect();
        let rt = b.result_ty(op);
        let st = b[src].ty.clone();
        rw.replace_by(op, vector::ExtractStridedSliceOp { source: src, offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&vec![1; rank]), source_ty: st, result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_create_mask_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::CreateMaskOp>(b[op].operands()[0]) else { return false };
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let sizes = b[cm].operands();
        let offsets = b.ints(op, "offsets");
        let n = offsets.len().min(b.ints(op, "sizes").len()).min(sizes.len());
        let rt = b.result_ty(op);
        rw.set_before(op);
        let mut new = Vec::new();
        for i in 0..n {
            let ty = rw.body[sizes[i]].ty.clone();
            let c = rw.emit(arith::Constant { value: Attribute::Int { lit: alloc::format!("{}", offsets[i]).into(), ty: Some(ty.clone()) }, result: ty.clone(), ..Default::default() });
            let cv = rw.body[c].results[0];
            let s = rw.emit(arith::SubI { lhs: sizes[i], rhs: cv, result: ty, ..Default::default() });
            new.push(rw.body[s].results[0]);
        }
        new.extend(&sizes[n..]);
        { let o_: &[ValueId] = &new; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_constant_mask_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::ConstantMaskOp>(b[op].operands()[0]) else { return false };
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let dims = b.dense_array(cm, "mask_dim_sizes");
        let (offsets, sizes) = (b.ints(op, "offsets"), b.ints(op, "sizes"));
        let mut new: Vec<i64> = dims.iter().zip(offsets.iter().zip(&sizes)).map(|(m, (o, s))| 0.max((o + s).min(*m) - o)).collect();
        new.extend(&dims[new.len()..]);
        if new.contains(&0) {
            new = vec![0; dims.len()];
        }
        let rt = b.result_ty(op);
        rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&new), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let (ss, ssc) = vshape(&b[src].ty).unwrap_or_default();
        let rt = b.result_ty(op);
        let Some((ds, _)) = vshape(&rt) else { return false };
        let diff = ds.len() - ss.len();
        let needs = (0..ss.len()).any(|i| ss[i] != 1 && ss[i] != ds[i + diff]);
        let mut source = src;
        if needs {
            let mut offsets: Vec<i64> = b.ints(op, "offsets").into_iter().skip(diff).collect();
            let mut sizes: Vec<i64> = b.ints(op, "sizes").into_iter().skip(diff).collect();
            let st: Vec<i64> = b.ints(op, "strides").into_iter().skip(diff).collect();
            for i in 0..ss.len() {
                if ss[i] == 1 {
                    offsets[i] = 0;
                    sizes[i] = 1;
                }
            }
            let mut shape = ss.clone();
            shape[..sizes.len()].copy_from_slice(&sizes);
            let t = Type::vector(&shape, &ssc, elem(&b[src].ty).clone());
            rw.set_before(op);
            let o = rw.emit(vector::ExtractStridedSliceOp { source: src, offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&st), source_ty: rw.body[src].ty.clone(), result: t, ..Default::default() });
            source = rw.body[o].results[0];
        }
        rw.replace_broadcast(op, source, rt)
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn contiguous_extract_strided_slice_to_extract<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let src = b[op].operands()[0];
        let Some((ss, ssc)) = vshape(&b[src].ty) else { return false };
        if ssc.contains(&true) || ss.is_empty() {
            return false;
        }
        let sizes = b.ints(op, "sizes");
        let mut n = sizes.len();
        while n > 0 && sizes[n - 1] == ss[n - 1] {
            n -= 1;
        }
        if n == 0 || (n == ss.len() && sizes.len() == ss.len()) || sizes[..n].iter().any(|s| *s != 1) {
            return false;
        }
        while n + 1 < sizes.len() && sizes[n] == 1 {
            n += 1;
        }
        let offsets = b.ints(op, "offsets");
        let rt = b.result_ty(op);
        rw.set_before(op);
        let x = rw.vextract(src, &offsets[..n]);
        rw.replace_shape_cast(op, x, rt)
    }

    #[rewrite(vector::MaskedLoadOp)]
    fn masked_load_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MaskedLoadOp<'a>) -> bool {
        Self::masked_load_fold(rw, op)
    }

    fn masked_load_fold(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId) -> bool {
        let b = &*rw.body;
        let n = b[op].operands().len();
        match b.mask_format(b[op].operands()[n - 2]) {
            Some(true) => {
                let operands = b[op].operands()[..n - 2].to_vec();
                let rt = b.result_ty(op);
                { let o_: &[ValueId] = &operands; rw.replace_by(op, vector::LoadOp { base: o_[0], indices: o_[1..].to_vec(), base_ty: rw.body[o_[0]].ty.clone(), indices_ty: Type::Index, result: rt, ..Default::default() }) };
            }
            Some(false) => {
                let p = b[op].operands()[n - 1];
                rw.replace_op(op, &[p]);
            }
            None => return false,
        }
        true
    }

    #[rewrite(vector::ExpandLoadOp)]
    fn expand_load_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExpandLoadOp<'a>) -> bool {
        Self::masked_load_fold(rw, op)
    }

    #[rewrite(vector::MaskedStoreOp)]
    fn masked_store_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MaskedStoreOp<'a>) -> bool {
        Self::masked_store_fold(rw, op)
    }

    fn masked_store_fold(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId) -> bool {
        let b = &*rw.body;
        let n = b[op].operands().len();
        match b.mask_format(b[op].operands()[n - 2]) {
            Some(true) => {
                let mut operands = vec![b[op].operands()[n - 1]];
                operands.extend(&b[op].operands()[..n - 2]);
                { let o_: &[ValueId] = &operands; rw.replace_by(op, vector::StoreOp { value_to_store: o_[0], base: o_[1], indices: o_[2..].to_vec(), value_to_store_ty: rw.body[o_[0]].ty.clone(), base_ty: rw.body[o_[1]].ty.clone(), indices_ty: Type::Index, ..Default::default() }) };
            }
            Some(false) => rw.erase_op(op),
            None => return false,
        }
        true
    }

    #[rewrite(vector::CompressStoreOp)]
    fn compress_store_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::CompressStoreOp<'a>) -> bool {
        Self::masked_store_fold(rw, op)
    }

    #[rewrite(vector::GatherOp)]
    fn gather_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::GatherOp<'a>) -> bool {
        let b = &*rw.body;
        let n = b[op].operands().len();
        if b.mask_format(b[op].operands()[n - 2]) != Some(false) {
            return false;
        }
        let p = b[op].operands()[n - 1];
        rw.replace_op(op, &[p]);
        true
    }

    #[rewrite(vector::GatherOp)]
    fn fold_contiguous_gather<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::GatherOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[0];
        if !matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef) {
            return false;
        }
        let n = b[op].operands().len();
        if !zero_based_seq(b, b[op].operands()[n - 3]) {
            return false;
        }
        let mut operands = b[op].operands()[..n - 3].to_vec();
        operands.extend(&b[op].operands()[n - 2..]);
        let rt = b.result_ty(op);
        { let o_: &[ValueId] = &operands; rw.replace_by(op, vector::MaskedLoadOp { base: o_[0], indices: o_[1..o_.len() - 2].to_vec(), mask: o_[o_.len() - 2], pass_thru: o_[o_.len() - 1], base_ty: rw.body[o_[0]].ty.clone(), indices_ty: Type::Index, mask_ty: rw.body[o_[o_.len() - 2]].ty.clone(), pass_thru_ty: rw.body[o_[o_.len() - 1]].ty.clone(), result: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::ScatterOp)]
    fn scatter_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ScatterOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[0];
        let memref = matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef);
        let tensor = matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        if !memref && !tensor {
            return false;
        }
        let n = b[op].operands().len();
        if b.mask_format(b[op].operands()[n - 2]) != Some(false) {
            return false;
        }
        if memref {
            rw.erase_op(op);
        } else {
            rw.replace_op(op, &[base]);
        }
        true
    }

    #[rewrite(vector::ScatterOp)]
    fn fold_contiguous_scatter<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ScatterOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[0];
        if !matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef) {
            return false;
        }
        let n = b[op].operands().len();
        if !zero_based_seq(b, b[op].operands()[n - 3]) {
            return false;
        }
        let mut operands = b[op].operands()[..n - 3].to_vec();
        operands.extend(&b[op].operands()[n - 2..]);
        { let o_: &[ValueId] = &operands; rw.replace_by(op, vector::MaskedStoreOp { base: o_[0], indices: o_[1..o_.len() - 2].to_vec(), mask: o_[o_.len() - 2], value_to_store: o_[o_.len() - 1], base_ty: rw.body[o_[0]].ty.clone(), indices_ty: Type::Index, mask_ty: rw.body[o_[o_.len() - 2]].ty.clone(), value_to_store_ty: rw.body[o_[o_.len() - 1]].ty.clone(), ..Default::default() }) };
        true
    }

    #[rewrite(vector::ShapeCastOp)]
    fn shape_cast_create_mask_folder_trailing_one_dim<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ShapeCastOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let def = b.def_op(src).filter(|d| b[*d].is::<vector::CreateMaskOp>() || b[*d].is::<vector::ConstantMaskOp>());
        let Some(def) = def else { return false };
        let rt = b.result_ty(op);
        let Some((ss, ssc)) = vshape(&b[src].ty) else { return false };
        let (mut ns, mut nsc) = (ss.clone(), ssc.clone());
        while ns.last() == Some(&1) && nsc.last() == Some(&false) {
            ns.pop();
            nsc.pop();
        }
        if ns.is_empty() {
            ns = vec![*ss.last().expect("rank > 0")];
            nsc = vec![*ssc.last().expect("rank > 0")];
        }
        if Type::vector(&ns, &nsc, elem(&rt).clone()) != rt {
            return false;
        }
        let drop = ss.len() - vrank(&rt).unwrap_or(0);
        if drop == 0 {
            return false;
        }
        if b[def].is::<vector::CreateMaskOp>() {
            let ops = b[def].operands();
            if ops[ops.len() - drop..].iter().any(|o| b.def_of::<arith::Constant>(*o).is_none() || b.const_index(*o) != Some(1)) {
                return false;
            }
            { let o_: &[ValueId] = &ops[..ops.len() - drop]; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        } else {
            let dims = b.dense_array(def, "mask_dim_sizes");
            if dims[dims.len() - drop..].iter().any(|d| *d != 1) {
                return false;
            }
            rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims[..dims.len() - drop]), result: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(vector::ShapeCastOp)]
    fn shape_cast_broadcast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ShapeCastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let rt = b.result_ty(op);
        if let Some((ss, _)) = vshape(&b[src].ty) {
            let rn: i64 = vshape(&rt).map_or(1, |s| s.0.iter().product());
            if ss.iter().product::<i64>() == rn {
                return rw.replace_shape_cast(op, src, rt);
            }
        }
        if vrank(&b[src].ty).is_none() || broadcastable(&b[src].ty, &rt) {
            return rw.replace_broadcast(op, src, rt);
        }
        false
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_create_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let perm = b.dense_array(op, "permutation");
        let rt = b.result_ty(op);
        if let Some(cm) = b.def_of::<vector::CreateMaskOp>(src) {
            let ops: Vec<ValueId> = perm.iter().map(|p| b[cm].operands()[*p as usize]).collect();
            { let o_: &[ValueId] = &ops; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
            return true;
        }
        let Some(cm) = b.def_of::<vector::ConstantMaskOp>(src) else { return false };
        let dims = b.dense_array(cm, "mask_dim_sizes");
        let new: Vec<i64> = perm.iter().map(|p| dims[*p as usize]).collect();
        rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&new), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(sc) = b.def_of::<vector::ShapeCastOp>(b[op].operands()[0]) else { return false };
        if !b.order_preserving(op) {
            return false;
        }
        let (s, rt) = (b[sc].operands()[0], b.result_ty(op));
        rw.replace_shape_cast(op, s, rt)
    }

    #[rewrite(vector::TransposeOp)]
    fn transpose_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(parent) = b.def_of::<vector::TransposeOp>(b[op].operands()[0]) else { return false };
        let (p1, p2) = (b.dense_array(parent, "permutation"), b.dense_array(op, "permutation"));
        let perm: Vec<i64> = p2.iter().map(|i| p1[*i as usize]).collect();
        let (s, rt) = (b[parent].operands()[0], b.result_ty(op));
        rw.replace_by(op, vector::TransposeOp { vector: s, permutation: Attribute::dense_i64(&perm), vector_ty: rw.body[s].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(fe) = b.def_of::<vector::FromElementsOp>(b[op].operands()[0]) else { return false };
        let (Some((ss, _)), rt) = (vshape(&b.result_ty(fe)), b.result_ty(op)) else { return false };
        let Some((ds, _)) = vshape(&rt) else { return false };
        let perm = b.dense_array(op, "permutation");
        let mut inv = vec![0usize; perm.len()];
        for (i, p) in perm.iter().enumerate() {
            inv[*p as usize] = i;
        }
        let (sst, dst) = (strides(&ss), strides(&ds));
        let old = b[fe].operands();
        let n: i64 = ds.iter().product();
        let new: Vec<ValueId> = (0..n)
            .map(|lin| {
                let mut rest = lin;
                let di: Vec<i64> = dst.iter().map(|s| { let q = rest / s; rest %= s; q }).collect();
                let si: Vec<i64> = (0..ss.len()).map(|j| di[inv[j]]).collect();
                old[linearize(&si, &sst) as usize]
            })
            .collect();
        { let o_: &[ValueId] = &new; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let rt = b.result_ty(op);
        if let Some((is, _)) = vshape(&b[src].ty) {
            let perm = b.dense_array(op, "permutation");
            let delta = vrank(&rt).unwrap_or(0) - is.len();
            let mut low = 0usize;
            for i in 0..is.len() {
                let end = is[i] != 1 || (i != 0 && is[i - 1] != 1);
                if end {
                    let high = i + delta;
                    if (low..high).any(|k| (perm[k] as usize) < low || perm[k] as usize >= high) {
                        return false;
                    }
                    low = high;
                }
            }
        }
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

    #[rewrite(vector::TransferWriteOp)]
    fn fold_waw<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransferWriteOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[1];
        if !matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some()) {
            return false;
        }
        let mut target = op;
        let mut w = b.def_of::<vector::TransferWriteOp>(base);
        while let Some(def) = w {
            let same = b.transfer_indices(def) == b.transfer_indices(op) && b.transfer_mask(def) == b.transfer_mask(op) && b.operand_ty(def, 0) == b.operand_ty(op, 0) && b[def].get("permutation_map") == b[op].get("permutation_map");
            if same {
                let nb = b[def].operands()[1];
                rw.modify(target, |b| b.set_operand(target, 1, nb));
                return true;
            }
            if !b.disjoint_transfers(def, op) || b[b[def].results[0]].uses.len() != 1 {
                break;
            }
            target = def;
            w = b.def_of::<vector::TransferWriteOp>(b[def].operands()[1]);
        }
        false
    }

    #[rewrite(vector::CreateMaskOp)]
    fn create_mask_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::CreateMaskOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b.result_ty(op);
        let (mut shape, mut scal) = vshape(&rt).unwrap_or_default();
        if shape.is_empty() {
            shape = vec![1];
            scal = vec![false];
        }
        let mut dims = Vec::new();
        for (i, v) in b[op].operands().iter().enumerate() {
            if let Some(c) = b.const_index(*v) {
                if scal[i] && c >= 0 {
                    return false;
                }
                dims.push(c);
            } else if let Some(m) = vscale_multiplier(b, *v) {
                if m < shape[i] {
                    return false;
                }
                dims.push(m);
            } else {
                return false;
            }
        }
        for (d, s) in dims.iter_mut().zip(&shape) {
            *d = (*d).clamp(0, *s);
        }
        if dims.contains(&0) {
            dims = vec![0; dims.len()];
        }
        rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::TransferReadOp)]
    fn transfer_read_after_write_to_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransferReadOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(write) = b.def_of::<vector::TransferWriteOp>(b[op].operands()[0]) else { return false };
        let tensor = |v: ValueId| matches!(&b[v].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor);
        if !tensor(b[op].operands()[0]) || !tensor(b[write].operands()[1]) {
            return false;
        }
        if b.transfer_mask(op).is_some() || b.transfer_mask(write).is_some() || b.transfer_indices(op) != b.transfer_indices(write) || b.out_of_bounds(op) || b.out_of_bounds(write) {
            return false;
        }
        let (Some(rp), Some(wp)) = (b.perm(op), b.perm(write)) else { return false };
        let read_ty = b.result_ty(op);
        let written = b[write].operands()[0];
        let (Some((rshape, rscal)), Some((wshape, _))) = (vshape(&read_ty), vshape(&b[written].ty)) else { return false };
        let chunk = |p: &Perm, shape: &[i64]| {
            let mut c = vec![1i64; p.dims];
            for (r, n) in p.results.iter().zip(shape) {
                if let Some(d) = r {
                    c[*d] = *n;
                }
            }
            c
        };
        if chunk(&rp, &rshape) != chunk(&wp, &wshape) {
            return false;
        }
        let inv: Vec<Option<usize>> = (0..wp.dims).map(|t| wp.results.iter().position(|r| *r == Some(t))).collect();
        let composed: Vec<Option<usize>> = rp.results.iter().map(|r| r.and_then(|t| inv[t])).collect();
        if (0..wp.results.len()).any(|i| !composed.contains(&Some(i))) {
            return false;
        }
        let broadcast: Vec<usize> = composed.iter().enumerate().filter(|(_, c)| c.is_none()).map(|(i, _)| i).collect();
        let nb = broadcast.len();
        let mut inv_perm = broadcast.clone();
        inv_perm.resize(composed.len(), 0);
        for (i, c) in composed.iter().enumerate() {
            if let Some(d) = c {
                inv_perm[d + nb] = i;
            }
        }
        let shape: Vec<i64> = inv_perm.iter().map(|i| rshape[*i]).collect();
        let scal: Vec<bool> = inv_perm.iter().map(|i| rscal[*i]).collect();
        let mut perm = vec![0i64; inv_perm.len()];
        for (i, p) in inv_perm.iter().enumerate() {
            perm[*p] = i as i64;
        }
        let bty = Type::vector(&shape, &scal, read_ty.element_type().clone());
        rw.set_before(op);
        let bc = rw.emit(vector::BroadcastOp { source: written, source_ty: rw.body[written].ty.clone(), vector: bty, ..Default::default() });
        let bv = rw.body[bc].results[0];
        rw.replace_by(op, vector::TransposeOp { vector: bv, permutation: Attribute::dense_i64(&perm), vector_ty: rw.body[bv].ty.clone(), result: read_ty, ..Default::default() });
        true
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

    #[rewrite(vector::InterleaveOp)]
    fn interleave_deinterleave_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InterleaveOp<'a>) -> bool {
        let b = &*rw.body;
        let (l, r) = (b[op].operands()[0], b[op].operands()[1]);
        let (Def::Result(dl, 0), Def::Result(dr, 1)) = (b[l].def, b[r].def) else { return false };
        if dl != dr || !b[dl].is::<vector::DeinterleaveOp>() {
            return false;
        }
        let src = b[dl].operands()[0];
        rw.replace_op(op, &[src]);
        true
    }

    #[rewrite(vector::MaskOp)]
    fn canonicalize_empty_mask_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MaskOp<'a>) -> bool {
        let b = &*rw.body;
        let region = b[op].regions()[0];
        let Some(&block) = b[region].blocks.first() else { return false };
        if b.len_ops(block) != 1 || b[op].operands().len() < 2 {
            return false;
        }
        let y = b.first_op(block).expect("an op in the block");
        let (m, p, v) = (b[op].operands()[0], b[op].operands()[1], b[y].operands()[0]);
        let types = b.types(&b[op].results.clone());
        let mask_shape = vshape(&b[m].ty).map(|s| s.0);
        if types.iter().any(|t| vshape(t).map(|s| s.0) != mask_shape) {
            return false;
        }
        rw.replace_by(op, arith::Select { condition: m, true_value: v, false_value: p, condition_ty: rw.body[m].ty.clone(), result: types[0].clone(), ..Default::default() });
        true
    }

    #[rewrite(vector::StepOp)]
    fn step_compare_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::StepOp<'a>) -> bool {
        let b = &*rw.body;
        let r = b[op].results[0];
        let n: i64 = vshape(&b[r].ty).map_or(1, |s| s.0.iter().product());
        for u in b[r].uses.iter().rev() {
            if !b[u.op].is::<arith::CmpI>() || u.index != 0 {
                continue;
            }
            let Some(c) = b.const_index(b[u.op].operands()[1]) else { continue };
            let Some(pred) = b[u.op].get("predicate").and_then(|a| if let Attribute::Int { lit, .. } = a { lit.parse::<i64>().ok() } else { None }) else { continue };
            let splat = match pred {
                6 | 9 if n <= c => Some(pred == 6),
                7 | 8 if n - 1 <= c => Some(pred == 7),
                0 | 1 if n <= c => Some(pred == 1),
                _ => None,
            };
            let Some(v) = splat else { continue };
            let cmp = u.op;
            let ty = b[b[cmp].results[0]].ty.clone();
            if vrank(&ty).is_none() {
                continue;
            }
            rw.set_after(cmp);
            let c: Attribute = Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), ty.clone()).into();
            let o = rw.emit(arith::Constant { value: c, result: ty, ..Default::default() });
            let nv = rw.body[o].results[0];
            rw.replace_op(cmp, &[nv]);
            return true;
        }
        false
    }
}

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
