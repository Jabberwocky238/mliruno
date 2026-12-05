//! `canonicalize` (upstream `Canonicalizer.cpp`): the greedy driver with every op's fold and
//! every dialect's canonicalization patterns, on the regions of the op

use alloc::vec::Vec;
use mlircontext::{Error, OpId, SSA};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, DialectList, Folding, GreedyConfig, NoFolding, Rewriter, Rewrites, Selection};

/// `canonicalize`. Not yet among its options: `cse-constants`, `cse-between-iterations` (the
/// driver does not dedup constants), `filter-dialects`.
pub struct Canonicalizer;

impl<'a, O: Rewrites<'a>, X: Executor + Sync> Pass<'a, O, X> for Canonicalizer {
    const NAME: &'static str = "canonicalize";
    const OPTIONS: &'static [&'static str] = &["top-down", "region-simplify", "max-iterations", "max-num-rewrites", "test-convergence", "disable-patterns", "enable-patterns", "fold"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, o: &Options<'_>, _: &X) -> Result<(), Error> {
        let limit = |v: i64| (v >= 0).then_some(v as u64);
        let config = GreedyConfig {
            top_down: o.flag("top-down", true)?,
            max_iterations: limit(o.value::<i64>("max-iterations", 10)?).map_or(u32::MAX, |v| v.min(u32::MAX as u64) as u32),
            max_rewrites: limit(o.value::<i64>("max-num-rewrites", -1)?),
            erase_dead: true,
        };
        let simplify = match o.get("region-simplify").unwrap_or("normal") {
            "disabled" => false,
            "normal" | "aggressive" => true,
            v => return Err(Error(alloc::format!("option `region-simplify`: `{v}` is not one of disabled, normal, aggressive"))),
        };
        let (disabled, enabled) = (o.list("disable-patterns"), o.list("enable-patterns"));
        let patterns: Selection<'a, O, <<O as Rewrites<'a>>::Dialects as DialectList<'a, O>>::Patterns> = Selection::filtered(|n| !disabled.contains(&n) && (enabled.is_empty() || enabled.contains(&n)));
        if simplify {
            // upstream's region simplification: unreachable blocks go (merging identical blocks
            // and dropping dead block arguments are not done yet)
            let regions: Vec<_> = ssa.regions(op).to_vec();
            Rewriter::new(ssa).erase_unreachable_blocks(&regions);
        }
        let done = if o.flag("fold", true)? { apply_greedily::<O, _, Folding>(ssa, op, &patterns, &config) } else { apply_greedily::<O, _, NoFolding>(ssa, op, &patterns, &config) };
        match done {
            Ok(_) => Ok(()),
            Err(_) if o.flag("test-convergence", false)? => Err(Error("Canonicalizer failed to converge".into())),
            Err(_) => Ok(()),
        }
    }
}
