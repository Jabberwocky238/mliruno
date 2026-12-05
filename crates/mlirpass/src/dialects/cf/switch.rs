
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(cf::Switch)]
    fn simplify_switch_with_only_default<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Switch<'a>) -> bool {
        let b = &*rw.body;
        if b[op].successors().len() != 1 {
            return false;
        }
        let (dest, operands) = (b[op].successors()[0], b.succ_operands(op, 0));
        rw.br(op, dest, &operands)
    }

    #[rewrite(cf::Switch)]
    fn drop_switch_cases_that_match_default<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Switch<'a>) -> bool {
        let b = &*rw.body;
        let Some((_, values)) = b.case_values(op) else { return false };
        let default = (b[op].successors()[0], b.succ_operands(op, 0));
        let mut cases = Vec::new();
        let mut changed = false;
        for (i, v) in values.into_iter().enumerate() {
            let (d, o) = (b[op].successors()[i + 1], b.succ_operands(op, i + 1));
            if d == default.0 && o == default.1 {
                changed = true;
                continue;
            }
            cases.push((v, d, o));
        }
        if !changed {
            return false;
        }
        let flag = b[op].operands()[0];
        rw.switch(op, flag, default, cases)
    }

    #[rewrite(cf::Switch)]
    fn simplify_const_switch_value<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Switch<'a>) -> bool {
        let b = &*rw.body;
        let Some(v) = b.constant_of(b[op].operands()[0]).and_then(|a| Const::try_from(&a).ok()).and_then(|c| c.as_int()) else { return false };
        let i = b.case_values(op).and_then(|(_, vals)| vals.iter().position(|x| *x == v)).map_or(0, |k| k + 1);
        let (dest, operands) = (b[op].successors()[i], b.succ_operands(op, i));
        rw.br(op, dest, &operands)
    }

    #[rewrite(cf::Switch)]
    fn simplify_pass_through_switch<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Switch<'a>) -> bool {
        let b = &*rw.body;
        let Some((_, values)) = b.case_values(op) else { return false };
        let mut changed = false;
        let mut cases = Vec::new();
        for (i, v) in values.into_iter().enumerate() {
            let (d, o) = (b[op].successors()[i + 1], b.succ_operands(op, i + 1));
            let (d, o) = match b.collapse_branch(d, &o) {
                Some(c) => {
                    changed = true;
                    c
                }
                None => (d, o),
            };
            cases.push((v, d, o));
        }
        let (d, o) = (b[op].successors()[0], b.succ_operands(op, 0));
        let default = match b.collapse_branch(d, &o) {
            Some(c) => {
                changed = true;
                c
            }
            None => (d, o),
        };
        if !changed {
            return false;
        }
        let flag = b[op].operands()[0];
        rw.switch(op, flag, default, cases)
    }

    #[rewrite(cf::Switch)]
    fn simplify_switch_from_switch_on_same_condition<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Switch<'a>) -> bool {
        let b = &*rw.body;
        let current = b[op].parent.expect("placed");
        let Some(pred) = b.single_predecessor(current) else { return false };
        let Some(ps) = b.terminator(pred).filter(|t| b[*t].is::<cf::Switch>()) else { return false };
        if b[ps].operands()[0] != b[op].operands()[0] || b[ps].successors()[0] == current {
            return false;
        }
        let i = match b[ps].successors()[1..].iter().position(|d| *d == current) {
            Some(k) => {
                let value = b.case_values(ps).map(|(_, v)| v[k]);
                value.and_then(|v| b.case_values(op).and_then(|(_, vals)| vals.iter().position(|x| *x == v))).map_or(0, |j| j + 1)
            }
            None => 0,
        };
        let (dest, operands) = (b[op].successors()[i], b.succ_operands(op, i));
        rw.br(op, dest, &operands)
    }

    #[rewrite(cf::Switch)]
    fn simplify_switch_from_default_switch_on_same_condition<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Switch<'a>) -> bool {
        let b = &*rw.body;
        let current = b[op].parent.expect("placed");
        let Some(pred) = b.single_predecessor(current) else { return false };
        let Some(ps) = b.terminator(pred).filter(|t| b[*t].is::<cf::Switch>()) else { return false };
        if b[ps].operands()[0] != b[op].operands()[0] || b[ps].successors()[0] != current {
            return false;
        }
        let pred_values = b.case_values(ps).map(|(_, v)| v).unwrap_or_default();
        let remove: Vec<ApInt> = pred_values.iter().enumerate().filter(|(i, _)| b[ps].successors()[i + 1] != current).map(|(_, v)| *v).collect();
        let Some((_, values)) = b.case_values(op) else { return false };
        let mut changed = false;
        let mut cases = Vec::new();
        for (i, v) in values.into_iter().enumerate() {
            if remove.contains(&v) {
                changed = true;
                continue;
            }
            cases.push((v, b[op].successors()[i + 1], b.succ_operands(op, i + 1)));
        }
        if !changed {
            return false;
        }
        let default = (b[op].successors()[0], b.succ_operands(op, 0));
        let flag = b[op].operands()[0];
        rw.switch(op, flag, default, cases)
    }
