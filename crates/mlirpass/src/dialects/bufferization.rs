use alloc::vec::Vec;

use mlirformat::bufferization_hand::MaterializeInDestination;
use mlirformat::interfaces::side_effect_interfaces::MemoryEffectOpInterface;
use mlirformat::interfaces::types::EffectInstance;
use mlirformat::interfaces::Implementations;
use mlirformat::{EffectKind, ShapedKind, Type};

use crate::{Body, BodyCx, Dialect, OpId};
use mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface;

super::dps_one! {
    MaterializeInDestination<'a> => 1,
}

pub struct BufferizationDialect;

impl Dialect for BufferizationDialect {
    fn namespace(&self) -> &str {
        "bufferization"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, MaterializeInDestination: MemoryEffectOpInterface, DestinationStyleOpInterface);
        #[cfg(feature = "dialect.bufferization")]
        crate::subsets::implement_materialize_subsets(i);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }
}

/// Whether `t` is a memref
fn is_memref(t: &Type<'_>) -> bool {
    t.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef)
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for MaterializeInDestination<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        let mut out = Vec::new();
        if is_memref(&self.source_ty) {
            out.push(EffectInstance::on(EffectKind::Read, Some(self.source)));
        }
        if is_memref(&self.dest_ty) {
            out.push(EffectInstance::on(EffectKind::Write, Some(self.dest)));
        }
        out
    }
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::memref;
    use alloc::vec::Vec;

    use mlirformat::{Error, Type};

    use super::BufferizationDialect;
    use crate::{buffer_of, buffer_type, replace_with_buffers, AliasingValue, AnalysisState, Body, Bufferizable, BufferizationOptions, OpId, Rewriter, ValueId};
    use mlirformat::bufferization::AllocTensorOp;
    use mlirformat::interfaces::types::Operand;

    struct AllocTensor;
    struct ToTensor;
    struct ToBuffer;
    struct Materialize;
    struct DeallocTensor;

    impl BufferizationDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "bufferization.alloc_tensor" => &AllocTensor,
                "bufferization.to_tensor" => &ToTensor,
                "bufferization.to_buffer" => &ToBuffer,
                "bufferization.materialize_in_destination" => &Materialize,
                "bufferization.dealloc_tensor" => &DeallocTensor,
                _ => return None,
            })
        }
    }

    impl Rewriter<'_, '_> {
        pub(crate) fn dynamic_dims(&mut self, v: ValueId) -> Vec<ValueId> {
            let dims = self.body[v].ty.dims().unwrap_or_default();
            dims.iter().enumerate().filter(|(_, d)| **d == mlirformat::Dim::DYNAMIC).map(|(i, _)| self.emit_dim(v, i)).collect()
        }

        pub(crate) fn mem_cpy(&mut self, from: ValueId, to: ValueId) {
            let (ft, tt) = (self.body[from].ty.clone(), self.body[to].ty.clone());
            self.emit(memref::CopyOp { source: from, target: to, source_ty: ft, target_ty: tt, ..Default::default() });
        }
    }

    impl Bufferizable for AllocTensor {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn result_writes(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> bool {
            Self::copy(b, b.owner_of(v)).is_some()
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let r = rw.body[op].results[0];
            if rw.body[r].uses.is_empty() {
                rw.erase_op(op);
                return Ok(());
            }
            let copy = match Self::copy(rw.body, op) {
                Some(c) => Some(buffer_of(rw, o, c)?),
                None => None,
            };
            let ty = buffer_type(o, rw.body, r)?;
            let mut dynamic = rw.body[op].typed::<AllocTensorOp>().map(|a| a.dynamic_sizes.clone()).unwrap_or_default();
            if let Some(c) = copy {
                dynamic = rw.dynamic_dims(c);
            }
            let alloc = o.create_alloc(rw, &ty, &dynamic);
            if let Some(c) = copy {
                rw.mem_cpy(c, alloc);
            }
            replace_with_buffers(rw, op, &[alloc]);
            Ok(())
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let Type::Shaped(t) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
            let space = if let Some(s) = b[op].get("memory_space") {
                Some(s.clone())
            } else if let Some(c) = Self::copy(b, op) {
                match crate::buffer_type_in(o, b, c, stack)? {
                    Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
                    _ => None,
                }
            } else {
                match o.default_memory_space(t) {
                    Some(s) => s,
                    None => return Err(Error(alloc::format!("'{}' op could not infer memory space", b[op].name()))),
                }
            };
            Ok(BufferizationOptions::identity(t, space))
        }
    }

    impl AllocTensor {
        fn copy(b: &Body<'_>, op: OpId) -> Option<ValueId> {
            b[op].typed::<AllocTensorOp>()?.copy.first().copied()
        }
    }

    impl Bufferizable for ToTensor {
        fn bufferize(&self, _: &mut Rewriter<'_, '_>, _: &BufferizationOptions, _: OpId) -> Result<(), Error> {
            Ok(())
        }

        fn writable(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> bool {
            b[b.owner_of(v)].get("writable").is_some()
        }

        fn buffer_type<'a>(&self, _: &BufferizationOptions, b: &Body<'a>, v: ValueId, _: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            Ok(b[b[b.owner_of(v)].operands()[0]].ty.clone())
        }
    }

    impl Bufferizable for ToBuffer {
        fn writes(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, _): Operand) -> bool {
            b[op].get("read_only").is_none()
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let _ = crate::fold_to_buffer_to_tensor(rw, o, op);
            Ok(())
        }
    }

    impl Bufferizable for Materialize {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 0
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn must_in_place(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            true
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 1 { alloc::vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn elementwise(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: &[Operand]) -> bool {
            true
        }

        fn writable(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> bool {
            let op = b.owner_of(v);
            crate::is_tensor(&b[b[op].operands()[1]].ty) || b[op].get("writable").is_some()
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let dest = rw.body[op].operands()[1];
            let tensor = crate::is_tensor(&rw.body[dest].ty);
            let buffer = if tensor { buffer_of(rw, o, dest)? } else { dest };
            let src = rw.body[op].operands()[0];
            let src = buffer_of(rw, o, src)?;
            rw.mem_cpy(src, buffer);
            replace_with_buffers(rw, op, if tensor { core::slice::from_ref(&buffer) } else { &[] });
            Ok(())
        }
    }

    impl Bufferizable for DeallocTensor {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let t = rw.body[op].operands()[0];
            let buffer = buffer_of(rw, o, t)?;
            rw.emit(memref::DeallocOp { memref: buffer, memref_ty: rw.body[buffer].ty.clone(), ..Default::default() });
            rw.erase_op(op);
            Ok(())
        }
    }
}
