//! EraseUnusedOperandsAndResults.cpp: the patterns that drop the inputs of a `linalg.generic` its
//! payload does not read or that repeat another input, and that fold the uses of duplicate
//! input block arguments

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::linalg_hand::Generic;
use mlirformat::{AffineExpr, AffineMap, Attribute};

use crate::{Body, Mapping, OpId, PatternSet, Rewriter, ValueId};

pub struct EraseUnused;

#[crate::patterns]
impl EraseUnused {
    /// `DeduplicateAndRemoveDeadOperandsAndResults` with `removeOutputs` unset: the outputs stay
    #[rewrite(Generic)]
    fn deduplicate_and_remove_dead_operands_and_results<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, g: Generic<'a>) -> bool {
        EraseUnused::dedup_inputs(rw, op, g)
    }

    /// `FoldDuplicateInputBbArgs`: the uses of an input block argument whose operand and map an
    /// operand after it repeats go to that later operand's block argument
    #[rewrite(Generic)]
    fn fold_duplicate_input_bb_args<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, g: Generic<'a>) -> bool {
        let Some(maps) = maps(&g.indexing_maps) else { return false };
        let operands = rw.body[op].operands().to_vec();
        let Some(&blk) = rw.body[g.region].blocks.first() else { return false };
        let args = rw.body[blk].args.to_vec();
        let mut replacements = Vec::new();
        for i in 0..g.inputs.len() {
            if rw.body[args[i]].uses.is_empty() {
                continue;
            }
            if let Some(j) = (i + 1..operands.len()).rev().find(|j| operands[i] == operands[*j] && maps.get(i) == maps.get(*j)) {
                replacements.push((i, j));
            }
        }
        if replacements.is_empty() {
            return false;
        }
        for (i, j) in replacements {
            rw.replace_all_uses(args[i], args[j]);
        }
        true
    }
}

/// The affine maps of an `indexing_maps` array
fn maps(a: &Attribute<'_>) -> Option<Vec<AffineMap>> {
    let Attribute::Array(xs) = a else { return None };
    xs.iter()
        .map(|a| match a {
            Attribute::Builtin { name, body, .. } if name == "affine_map" => AffineMap::parse(body),
            _ => None,
        })
        .collect()
}

/// `canOpOperandsBeDropped`: whether the maps left still give every loop a bound, their
/// concatenation having an inverse permutation (with no maps, whether there are no loops)
fn invertible(kept: &[&AffineMap], loops: u32) -> bool {
    if kept.is_empty() {
        return loops == 0;
    }
    let mut seen = vec![false; loops as usize];
    for e in kept.iter().flat_map(|m| m.results.iter()) {
        if let AffineExpr::Dim(d) = e
            && let Some(s) = seen.get_mut(*d as usize)
        {
            *s = true;
        }
    }
    seen.into_iter().all(|s| s)
}

impl EraseUnused {
    /// The patterns of `populateEraseUnnecessaryInputsPatterns`
    pub fn unnecessary_inputs(set: &mut PatternSet) {
        set.add(DeduplicateAndRemoveDeadOperandsAndResults).add(FoldDuplicateInputBbArgs);
    }

    fn dedup_inputs<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, g: Generic<'a>) -> bool {
        let Some(maps) = maps(&g.indexing_maps) else { return false };
        let Some(&blk) = rw.body[g.region].blocks.first() else { return false };
        let args = rw.body[blk].args.to_vec();
        let n_in = g.inputs.len();
        if maps.len() != n_in + g.outputs.len() {
            return false;
        }
        let loops = maps.first().map_or(0, |m| m.dims);
        let mut dropped: Vec<usize> = Vec::new();
        let mut new_pos: Vec<Option<usize>> = vec![None; n_in];
        let mut kept: Vec<(ValueId, AffineMap)> = Vec::new();
        for i in 0..n_in {
            if rw.body[args[i]].uses.is_empty() {
                dropped.push(i);
                let left: Vec<&AffineMap> = maps.iter().enumerate().filter(|(k, _)| !dropped.contains(k)).map(|(_, m)| m).collect();
                if invertible(&left, loops) {
                    continue;
                }
                dropped.pop();
            }
            let key = (g.inputs[i], maps[i].clone());
            if let Some(p) = kept.iter().position(|k| *k == key) {
                new_pos[i] = Some(p);
                dropped.push(i);
                continue;
            }
            new_pos[i] = Some(kept.len());
            kept.push(key);
        }
        if kept.len() == n_in {
            return false;
        }
        let ins: Vec<ValueId> = kept.iter().map(|(v, _)| *v).collect();
        let mut new_maps: Vec<AffineMap> = kept.iter().map(|(_, m)| m.clone()).collect();
        new_maps.extend(maps[n_in..].iter().cloned());
        let outs = g.outputs.clone();
        rw.set_before(op);
        let rts: Vec<_> = rw.body[op].results.iter().map(|r| rw.body[*r].ty.clone()).collect();
        let discardable = rw.body.discardable(op);
        let (it, ot) = (rw.body.types(&ins), rw.body.types(&outs));
        let region = rw.new_region();
        let d = Generic {
            inputs: ins.clone(),
            outputs: outs,
            indexing_maps: Attribute::Array(new_maps.iter().map(Attribute::from).collect()),
            iterator_types: g.iterator_types.clone(),
            doc: g.doc.clone(),
            library_call: g.library_call.clone(),
            region,
            inputs_ty: it,
            outputs_ty: ot,
            result_tensors: rts,
            ..Default::default()
        };
        let loc = rw.body[op].loc();
        let body_ops = rw.body.block_ops(blk);
        let new = rw.emit_with(alloc::boxed::Box::new(d), |b, o| {
            for a in discardable {
                b[o].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
            let r = b.add_region(o);
            let mut types: Vec<_> = (0..n_in).filter(|i| new_pos[*i].is_some() && !dropped.contains(i)).map(|i| (b[args[i]].ty.clone(), loc.clone())).collect();
            types.extend(args[n_in..].iter().map(|a| (b[*a].ty.clone(), loc.clone())));
            let nb = b.add_block(r, &types);
            let nargs = b[nb].args.to_vec();
            let mut map = Mapping::default();
            for (i, a) in args[..n_in].iter().enumerate() {
                if let Some(p) = new_pos[i] {
                    map.map(*a, nargs[p]);
                }
            }
            for (j, a) in args[n_in..].iter().enumerate() {
                map.map(*a, nargs[ins.len() + j]);
            }
            for bo in body_ops {
                let c = b.clone_op(bo, &mut map);
                b.insert(c, nb, None);
            }
        });
        let results = rw.body[new].results.to_vec();
        rw.replace_op(op, &results);
        true
    }
}

impl Body<'_> {
    /// Whether the payload of the structured op `op` reads the block argument of operand `k`
    pub(crate) fn payload_uses_operand(&self, op: OpId, k: usize) -> bool {
        let Some(region) = self[op].regions().first().copied() else { return false };
        let Some(&blk) = self[region].blocks.first() else { return false };
        self[blk].args.get(k).is_some_and(|a| !self[*a].uses.is_empty())
    }
}
