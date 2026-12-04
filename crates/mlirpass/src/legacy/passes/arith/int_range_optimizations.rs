use alloc::vec::Vec;

use mlirformat::arith::{RemSI, RemUI};
use mlirformat::interfaces::types::IntegerValueRange;
use mlirformat::{Attribute, Error, Trait, Type};

use crate::{BlockId, Body, GreedyConfig, IntRanges, OpId, PatternSet, Run, ValueId};

/// ArithIntRangeOpts (IntRangeOptimizations.cpp): the values `IntegerRangeAnalysis` knows to be
/// one value made constants (`MaterializeKnownConstantValues`), remainders of what is known to be
/// below the modulus their left operand (`DeleteTrivialRem`), then what folds folded
#[crate::pass("int-range-optimizations")]
pub struct IntRangeOptimizations;

impl Run for IntRangeOptimizations {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut ranges = IntRanges::solve(body, op);
        let inferred: Vec<(OpId, Vec<IntegerValueRange>)> = ranges.inferred().map(|(o, a)| (o, a.to_vec())).collect();
        for (o, args) in inferred {
            let name = body[o].name();
            let ns = name.split_once('.').map_or(&*name, |(d, _)| d);
            if let Some(d) = body.ctx.interfaces.of(ns) {
                d.int_ranges_inferred(body, o, &args);
            }
        }
        let ops = body.ops_in(op);
        for o in ops.into_iter().skip(1) {
            if body[o].parent.is_none() {
                continue;
            }
            if !Self::materialize_op(body, &mut ranges, o) {
                Self::trivial_rem(body, &ranges, o);
            }
        }
        let config = GreedyConfig::default();
        for r in body[op].regions() {
            body.apply_greedily(r, &PatternSet::default(), &config);
        }
        Ok(())
    }
}

impl IntRangeOptimizations {
    /// `MaterializeKnownConstantValues` on `o`: whether it erased the op
    fn materialize_op(body: &mut Body<'_>, ranges: &mut IntRanges, o: OpId) -> bool {
        if body.has(o, Trait::ConstantLike) {
            return false;
        }
        let results = body[o].results.to_vec();
        let mut all = !results.is_empty();
        for r in results {
            all &= Self::replace(body, ranges, r, o, None) || body[r].uses.is_empty();
        }
        if all && body.would_be_trivially_dead(o) {
            body.erase(o);
            return true;
        }
        for region in body[o].regions() {
            for blk in body[region].blocks.clone() {
                for a in body[blk].args.clone() {
                    Self::replace(body, ranges, a, o, Some(blk));
                }
            }
        }
        false
    }

    /// `maybeReplaceWithConstant`: `v`, used and known to be one value, replaced by a constant of
    /// it made by the dialect of the op making it (`arith`'s where that makes none): before op
    /// `o`, or at the start of `block` of an argument
    fn replace(body: &mut Body<'_>, ranges: &mut IntRanges, v: ValueId, o: OpId, block: Option<BlockId>) -> bool {
        if body[v].uses.is_empty() {
            return false;
        }
        let Some(c) = ranges.single(v) else { return false };
        let ty = body[v].ty.clone();
        if !matches!(ty, Type::Index | Type::Integer { .. }) {
            return false;
        }
        let attr = Attribute::integer(c.signed(), ty.clone());
        let name = body[o].name();
        let ns = name.split_once('.').map_or(&*name, |(d, _)| d);
        let made = body.ctx.interfaces.of(ns).and_then(|d| d.materialize(&attr, &ty)).or_else(|| body.ctx.interfaces.of("arith").and_then(|d| d.materialize(&attr, &ty)));
        let Some(made) = made else { return false };
        let k = body.create_op(made);
        match block {
            Some(blk) => body.insert(k, blk, Some(0)),
            None => body.insert_before(k, o),
        }
        let r = body[k].results[0];
        ranges.copy(v, r);
        body.replace_all_uses(v, r);
        true
    }

    /// `DeleteTrivialRem`: `arith.remsi` or `arith.remui` of a constant positive modulus whose
    /// left operand is known to be at least 0 and below it, that operand
    fn trivial_rem(body: &mut Body<'_>, ranges: &IntRanges, o: OpId) {
        let (lhs, rhs, unsigned) = if let Some(r) = body[o].typed::<RemUI>() {
            (r.lhs, r.rhs, true)
        } else if let Some(r) = body[o].typed::<RemSI>() {
            (r.lhs, r.rhs, false)
        } else {
            return;
        };
        let Some(modulus) = body.int_constant(rhs) else { return };
        if modulus <= 0 {
            return;
        }
        let Some(range) = ranges.get(lhs).0 else { return };
        let (min, max) = if unsigned { (range.umin, range.umax) } else { (range.smin, range.smax) };
        let below = |x: mlirformat::ApInt| !x.is_negative() && x.unsigned() < modulus as u128;
        if !below(min) || !below(max) || min.unsigned() > max.unsigned() {
            return;
        }
        let result = body[o].results[0];
        body.replace_all_uses(result, lhs);
        body.erase(o);
    }
}
