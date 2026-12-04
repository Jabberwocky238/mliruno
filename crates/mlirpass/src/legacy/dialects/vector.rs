use alloc::vec::Vec;

use alloc::vec;

use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::{ConditionallySpeculatable, MemoryEffectOpInterface};
use mlirformat::interfaces::types::{EffectInstance, Speculatability};
use mlirformat::interfaces::Implementations;
use mlirformat::vector::{TransferReadOp, TransferWriteOp, VectorScaleOp};
use mlirformat::{EffectKind, ShapedKind, Type};

use crate::{asm_result_names_only, Body, BodyCx, Dialect, DialectInliner, InlineAll, OpId, ValueId};

pub struct VectorDialect;

impl Dialect for VectorDialect {
    fn namespace(&self) -> &str {
        "vector"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::VectorCanon::materialize(value, ty)
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, VectorScaleOp: OpAsmOpInterface);
        crate::subsets::implement_vector_subsets(i);
        crate::memory_space_casts::implement_vector(i);
        mlirformat::implement!(i, BodyCx, TransferReadOp: MemoryEffectOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, TransferWriteOp: MemoryEffectOpInterface, ConditionallySpeculatable);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for VectorScaleOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], "vscale");
    }

    asm_result_names_only!();
}

/// Whether `t` is a memref
fn is_memref(t: &Type<'_>) -> bool {
    t.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef)
}

/// A transfer `kind`s its `base` when that is a memref; on a tensor it has no effect
fn transfer_effects(kind: EffectKind, base: ValueId, base_ty: &Type<'_>) -> Vec<EffectInstance> {
    if is_memref(base_ty) { vec![EffectInstance::on(kind, Some(base))] } else { Vec::new() }
}

/// A transfer on a tensor is speculatable, one on a memref is not
fn transfer_speculatability(base_ty: &Type<'_>) -> Speculatability {
    if is_memref(base_ty) { Speculatability::NotSpeculatable } else { Speculatability::Speculatable }
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for TransferReadOp<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        transfer_effects(EffectKind::Read, self.base, &self.base_ty)
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for TransferReadOp<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        transfer_speculatability(&self.base_ty)
    }
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for TransferWriteOp<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        transfer_effects(EffectKind::Write, self.base, &self.base_ty)
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for TransferWriteOp<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        transfer_speculatability(&self.base_ty)
    }
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::{bufferization, vector};
    use alloc::vec;
    use alloc::vec::Vec;

    use mlirformat::{Dim, Error, Type};

    use mlirformat::vector::TransferWriteOp;
    use super::VectorDialect;
    use crate::{buffer_of, is_tensor, replace_with_buffers, AliasingOperand, AliasingValue, AnalysisState, Body, BufferRelation, Bufferizable, BufferizationOptions, Def, OpId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Operand};

    struct TransferRead;
    struct TransferWrite;
    struct Scatter;
    struct Gather;
    struct Mask;
    struct Yield;

    impl VectorDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "vector.transfer_read" => &TransferRead,
                "vector.transfer_write" => &TransferWrite,
                "vector.scatter" => &Scatter,
                "vector.gather" => &Gather,
                "vector.mask" => &Mask,
                "vector.yield" => &Yield,
                _ => return None,
            })
        }
    }

    fn rebuilt<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, at: usize, buffer: ValueId, types: &[Type<'a>]) -> OpId {
        let mut operands = rw.body[op].operands().to_vec();
        operands[at] = buffer;
        rw.remake(op, &operands, types)
    }

    impl Bufferizable for TransferRead {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let base = rw.body[op].operands()[0];
            let buffer = buffer_of(rw, o, base)?;
            let ty = rw.body[rw.body[op].results[0]].ty.clone();
            let n = rebuilt(rw, op, 0, buffer, &[ty]);
            let v = rw.body[n].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for TransferWrite {
        fn reads(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, _): Operand) -> bool {
            let Some(w) = b[op].typed::<TransferWriteOp>() else { return true };
            let shape = w.base_ty.dims().unwrap_or_default();
            if shape.contains(&Dim::DYNAMIC) || w.base_ty.dims().is_none() {
                return true;
            }
            if w.indices.iter().any(|v| b.const_index(*v) != Some(0)) || !w.mask.is_empty() {
                return true;
            }
            let vshape = b[b[op].operands()[0]].ty.dims().unwrap_or_default();
            shape.iter().zip(&vshape).any(|(d0, d1)| d0 > d1)
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 1 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let base = rw.body[op].operands()[1];
            let buffer = buffer_of(rw, o, base)?;
            rebuilt(rw, op, 1, buffer, &[]);
            replace_with_buffers(rw, op, &[buffer]);
            Ok(())
        }
    }

    impl Bufferizable for Scatter {
        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 0 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let buffer = buffer_of(rw, o, rw.body[op].operands()[0])?;
            rebuilt(rw, op, 0, buffer, &[]);
            replace_with_buffers(rw, op, &[buffer]);
            Ok(())
        }
    }

    impl Bufferizable for Gather {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let buffer = buffer_of(rw, o, rw.body[op].operands()[0])?;
            let ty = rw.body[rw.body[op].results[0]].ty.clone();
            let n = rebuilt(rw, op, 0, buffer, &[ty]);
            let v = rw.body[n].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Mask {
        fn yield_of(b: &Body<'_>, op: OpId) -> OpId {
            b.last_op(b[b[op].regions()[0]].blocks[0]).expect("a terminator")
        }

        fn masked(b: &Body<'_>, op: OpId) -> Option<OpId> {
            let ops = &b.block_ops(b[b[op].regions()[0]].blocks[0]);
            (ops.len() > 1).then(|| ops[0])
        }
    }

    impl Bufferizable for Mask {
        fn aliasing_operands(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
            let Def::Result(op, k) = b[v].def else { return Vec::new() };
            vec![AliasingOperand { operand: (Self::yield_of(b, op), k as usize), relation: BufferRelation::Equivalent, definite: true }]
        }

        fn resolve_conflicts(&self, rw: &mut Rewriter<'_, '_>, s: &AnalysisState<'_>, op: OpId) -> Result<(), Error> {
            s.resolve_tensor_conflicts(rw, op)?;
            let blk = rw.body[rw.body[op].regions()[0]].blocks[0];
            if rw.body.block_ops(blk).iter().any(|o| rw.body[*o].is::<bufferization::AllocTensorOp>()) {
                return Err(Error(alloc::format!("'{}' op body must bufferize in-place", rw.body[op].name())));
            }
            Ok(())
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let Some(masked) = Self::masked(rw.body, op).filter(|m| o.bufferizable(rw.body, *m).is_some()) else { return Ok(()) };
            let y = Self::yield_of(rw.body, op);
            let mut returns: Vec<Option<ValueId>> = vec![None; rw.body[op].results.len()];
            let mut yielded = Vec::new();
            for (k, v) in rw.body[y].operands().to_vec().into_iter().enumerate() {
                if matches!(rw.body[v].def, Def::Result(d, _) if d == masked) {
                    yielded.push(v);
                } else {
                    returns[k] = Some(v);
                }
            }
            rw.modify(y, |b| b.set_operands(y, yielded.clone()));
            let types: Vec<_> = yielded.iter().map(|v| rw.body[*v].ty.clone()).collect();
            let ins = rw.body[op].operands();
            let n = rw.remake(op, &ins, &types);
            let (from, to) = (rw.body[op].regions()[0], rw.body[n].regions()[0]);
            rw.inline_region_before(from, to, None);
            let mut fresh = rw.body[n].results.to_vec().into_iter();
            let values: Vec<ValueId> = returns.into_iter().map(|r| r.unwrap_or_else(|| fresh.next().expect("a result"))).collect();
            replace_with_buffers(rw, op, &values);
            Ok(())
        }
    }

    impl Bufferizable for Yield {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            b.parent_op(op).map_or_else(Vec::new, |p| vec![AliasingValue::equivalent(b[p].results[i])])
        }

        fn must_in_place(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let Some(p) = rw.body.parent_op(op).filter(|p| rw.body[*p].is::<vector::MaskOp>()) else { return Err(Error("unsupported vector::YieldOp parent".into())) };
            if Mask::masked(rw.body, p).filter(|m| o.bufferizable(rw.body, *m).is_some()).is_none() {
                return Ok(());
            }
            let mut new = Vec::new();
            for v in rw.body[op].operands().to_vec() {
                new.push(if is_tensor(&rw.body[v].ty) { buffer_of(rw, o, v)? } else { v });
            }
            rw.modify(op, |b| b.set_operands(op, new));
            Ok(())
        }
    }
}
