//! `bufferization.clone`: its fold and canonicalization pattern (upstream `CloneOp::fold`,
//! `CloneOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Contains, EffectKind, EffectOn, Effects, OpId, ValueId, SSA};
use mlirformat::{bufferization, memref};

use super::_canonicalize::{def_of, BufferizationRegistry};
use crate::analysis::memref_cast_foldable;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

/// Its operand a foldable `memref.cast`: the cast's source (upstream `memref::foldMemRefCast`)
impl<'a, O: BufferizationRegistry<'a>> Fold<'a, O> for bufferization::CloneOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        let mut changes = Vec::new();
        for (i, v) in ssa.operands(op).iter().enumerate() {
            if let Some(c) = def_of::<O, memref::CastOp<'a>>(ssa, *v) {
                let src = ssa.operand(c, 0);
                if memref_cast_foldable(ssa.value_type(src), ssa.value_type(*v)) {
                    changes.push((i, src));
                }
            }
        }
        if changes.is_empty() {
            return FoldResult::Failed;
        }
        for (i, v) in changes {
            ssa.set_operand(op, i, v);
        }
        FoldResult::InPlace
    }
}

impl<'a, O: BufferizationRegistry<'a>> Canonicalize<'a, O> for bufferization::CloneOp<'a> {
    type Patterns = (SimplifyClones, ());
}

/// A clone of no use goes; a clone whose copy or (canonical) source is freed in its block, with
/// no other free between, is its source (cast where the types differ) and that dealloc goes
/// (upstream `SimplifyClones`, the view source by mlirformat's `ViewLikeOpInterface`)
pub struct SimplifyClones;

/// The view destination of a view-like op
struct ViewDest<'s, 'a, O>(&'s SSA<'a, O>, OpId);

impl<'a, O: mlirformat::Registry<'a>> mlirformat::ViewLikeOpInterfaceVisitor<'a> for ViewDest<'_, 'a, O> {
    type Out = ValueId;

    fn visit<T: mlirformat::ViewLikeOpInterface<'a>>(self, x: &T) -> ValueId {
        x.get_view_dest(self.0, self.1)
    }
}

/// Whether `op` frees `v` (an effect of kind free on it)
fn frees<'a, O: BufferizationRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, v: Option<ValueId>) -> bool {
    let Effects::Known(es) = ssa.spec(op).traits.effects else { return false };
    es.iter().any(|e| {
        e.kind == EffectKind::Free
            && match (v, e.on) {
                (None, _) => true,
                (Some(v), EffectOn::Operand(i)) => ssa.operands(op).get(i as usize) == Some(&v),
                (Some(v), EffectOn::Result(i)) => ssa.results(op).get(i as usize) == Some(&v),
                (Some(_), EffectOn::Op) => true,
            }
    })
}

/// The one op freeing `v` (`Some(None)`: none; `None`: several, or a realloc) (upstream
/// `memref::findDealloc`)
fn find_dealloc<'a, O: BufferizationRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Option<OpId>> {
    let mut dealloc = None;
    for u in ssa.uses(v) {
        if !frees(ssa, u.op, Some(v)) {
            continue;
        }
        if ssa.get::<memref::ReallocOp<'a>>(u.op).is_some() || dealloc.is_some() {
            return None;
        }
        dealloc = Some(u.op);
    }
    Some(dealloc)
}

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for SimplifyClones {
    const NAME: &'static str = "SimplifyClones";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::CloneOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let output = b.result(op, 0);
        if b.uses(output).is_empty() {
            rw.erase_op(op);
            return true;
        }
        let source = b.operand(op, 0);
        let (st, ct) = (b.value_type(source).clone(), b.value_type(output).clone());
        if st != ct && !mlirformat::cast_shaped(core::slice::from_ref(&st), core::slice::from_ref(&ct), mlircontext::ShapedKind::MemRef, true) {
            return false;
        }
        let mut canonical = source;
        while let Some(d) = b.defining_op(canonical) {
            let Some(dest) = b.op(d).visit_view_like_op_interface(ViewDest(b, d)) else { break };
            if canonical != dest {
                break;
            }
            match mlirformat::view_source(b, d) {
                Some(s) => canonical = s,
                None => break,
            }
        }
        let (Some(clone_dealloc), Some(source_dealloc)) = (find_dealloc(b, output), find_dealloc(b, canonical)) else { return false };
        if let (Some(c), Some(s)) = (clone_dealloc, source_dealloc)
            && b.parent_block(c) == b.parent_block(s)
        {
            return false;
        }
        let here = b.parent_block(op);
        let redundant = match (clone_dealloc, source_dealloc) {
            (Some(c), _) if b.parent_block(c) == here => c,
            (_, Some(s)) if b.parent_block(s) == here => s,
            _ => return false,
        };
        let mut pos = b.next_op(op);
        loop {
            match pos {
                None => return false,
                Some(p) if p == redundant => break,
                Some(p) => {
                    if frees(b, p, None) {
                        return false;
                    }
                    pos = b.next_op(p);
                }
            }
        }
        rw.set_before(op);
        let value = if st != ct {
            rw.put(memref::CastOp::default(), memref::CastOp::state(memref::CastOpParts { source, source_ty: st, dest: ct }, Vec::new(), None))
        } else {
            source
        };
        rw.replace_op(op, &[value]);
        rw.erase_op(redundant);
        true
    }
}
