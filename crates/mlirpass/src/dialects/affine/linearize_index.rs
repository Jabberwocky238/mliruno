
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine::AffineLinearizeIndexOp)]
    fn cancel_linearize_of_delinearize_portion<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let lin_basis = b.padded_basis(op);
        let multi = b.multi_index(op);
        let disjoint = b.disjoint(op);
        struct M { d: OpId, lin_start: usize, delin_start: usize, len: usize }
        let mut matches: Vec<M> = Vec::new();
        let mut seen = Vec::new();
        let mut i = 0;
        while i < multi.len() {
            let Def::Result(d, r) = b[multi[i]].def else { i += 1; continue };
            if !b[d].is::<affine::AffineDelinearizeIndexOp>() {
                i += 1;
                continue;
            }
            let r = r as usize;
            let delin_basis = b.padded_basis(d);
            let (fd, fl) = (delin_basis[r], lin_basis[i]);
            let bounds_match = fd == fl;
            let both_front = i == 0 && r == 0;
            let known = disjoint && r == 0 && fd == Ofr::None;
            if !bounds_match && !both_front && !known {
                i += 1;
                continue;
            }
            let outs = b[d].results.len();
            let mut j = 1;
            while j + i < multi.len() && j + r < outs {
                if multi[i + j] != b[d].results[r + j] || lin_basis[i + j] != delin_basis[r + j] {
                    break;
                }
                j += 1;
            }
            if j <= 1 || seen.contains(&d) {
                i += 1;
                continue;
            }
            seen.push(d);
            matches.push(M { d, lin_start: i, delin_start: r, len: j });
            i += j;
        }
        if matches.is_empty() {
            return false;
        }
        let mut repls: Vec<Vec<ValueId>> = Vec::new();
        let mut new_index = Vec::new();
        let mut new_basis = Vec::new();
        let mut prev = 0;
        for m in &matches {
            new_index.extend(&multi[prev..m.lin_start]);
            new_basis.extend(&lin_basis[prev..m.lin_start]);
            prev = m.lin_start + m.len;
            rw.set_before(m.d);
            let merge = lin_basis[m.lin_start..m.lin_start + m.len].to_vec();
            let size = rw.product(&merge);
            let b = &*rw.body;
            if m.len == b[m.d].results.len() {
                new_index.push(b[m.d].operands()[0]);
                new_basis.push(size);
                repls.push(Vec::new());
                continue;
            }
            let mut nb = b.padded_basis(m.d);
            nb.splice(m.delin_start..m.delin_start + m.len, [size]);
            let index = b[m.d].operands()[0];
            let fresh = rw.delinearize(index, &nb, true);
            let combined = fresh[m.delin_start];
            let residual = rw.delinearize(combined, &merge, true);
            let mut r = fresh[..m.delin_start].to_vec();
            r.extend(residual);
            r.extend(&fresh[m.delin_start + 1..]);
            repls.push(r);
            new_index.push(combined);
            new_basis.push(size);
        }
        new_index.extend(&multi[prev..]);
        new_basis.extend(&lin_basis[prev..]);
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let new = rw.linearize_op(&new_index, &new_basis, disjoint, ty);
        rw.replace_by(op, new);
        for (m, r) in matches.iter().zip(repls) {
            if !r.is_empty() {
                rw.replace_op(m.d, &r);
            }
        }
        true
    }

    #[rewrite(affine::AffineLinearizeIndexOp)]
    fn drop_linearize_leading_zero<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let multi = b.multi_index(op);
        let Some(&lead) = multi.first() else { return false };
        if b.splat_int(lead).map(|i| i.signed() as i64) != Some(0) {
            return false;
        }
        if multi.len() == 1 {
            rw.replace_op(op, &[lead]);
            return true;
        }
        let mut basis = b.mixed_basis(op);
        if b.has_outer_bound(op) {
            basis.remove(0);
        }
        let disjoint = b.disjoint(op);
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let new = rw.linearize_op(&multi[1..], &basis, disjoint, ty);
        rw.replace_by(op, new);
        true
    }

    #[rewrite(affine::AffineLinearizeIndexOp)]
    fn drop_linearize_unit_components_if_disjoint_or_zero<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let multi = b.multi_index(op);
        let n = multi.len();
        let disjoint = b.disjoint(op);
        let (mut idx, mut basis) = (Vec::new(), Vec::new());
        let mut rest = &multi[..];
        if !b.has_outer_bound(op) {
            idx.push(multi[0]);
            rest = &multi[1..];
        }
        for (i, e) in rest.iter().zip(b.mixed_basis(op)) {
            if b.ofr_const(e) != Some(1) {
                idx.push(*i);
                basis.push(e);
                continue;
            }
            if !disjoint && b.splat_int(*i).map(|i| i.signed() as i64) != Some(0) {
                idx.push(*i);
                basis.push(e);
            }
        }
        if idx.len() == n {
            return false;
        }
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        if idx.is_empty() {
            rw.set_before(op);
            let z = rw.zero_of(&ty);
            rw.replace_op(op, &[z]);
            return true;
        }
        let new = rw.linearize_op(&idx, &basis, disjoint, ty);
        rw.replace_by(op, new);
        true
    }
