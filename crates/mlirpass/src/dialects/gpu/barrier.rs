
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(gpu::BarrierOp)]
    fn erase_redundant_barrier<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, this: gpu::BarrierOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(next) = b.next_op(op) else { return false };
        let Some(other) = b[next].typed::<gpu::BarrierOp>() else { return false };
        if this.scope != other.scope || this.named_barrier != other.named_barrier {
            return false;
        }
        if let Some(mut mine) = spaces(&this.address_spaces) {
            let merged = match spaces(&other.address_spaces) {
                None => Some(None),
                Some(theirs) if theirs != mine => {
                    for a in theirs {
                        if !mine.contains(&a) {
                            mine.push(a);
                        }
                    }
                    Some(Some(Attribute::Array(mine)))
                }
                Some(_) => None,
            };
            if let Some(spaces) = merged {
                rw.update::<gpu::BarrierOp>(op, |bar| {
                        bar.address_spaces = spaces;
                });
            }
        }
        rw.erase_op(next);
        true
    }
