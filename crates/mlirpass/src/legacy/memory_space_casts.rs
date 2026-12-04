//! `MemorySpaceCastOpInterface` and `MemorySpaceCastConsumerOpInterface` (MemOpInterfaces.td)
//! of the memref and vector ops: a cast to the generic memory space bubbled down past the ops
//! using what it casts, memref views made again in the cast's source memory space and cast
//! after, memory accesses reading through the source in place

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlirformat::interfaces::mem_op_interfaces::{MemorySpaceCastConsumerOpInterface, MemorySpaceCastOpInterface};
use mlirformat::{Attribute, Error, Shaped, ShapedKind, Type, ValueId};

use crate::{Body, BodyCx, OpId, Rewriter};

/// `MemorySpaceCastOpInterface::getIfPromotableCast`: the cast making `v`, if it is one that
/// may be bubbled down
fn promotable_cast(body: &Body<'_>, v: ValueId) -> Option<OpId> {
    let d = body.def_op(v)?;
    let i = body.iface::<dyn MemorySpaceCastOpInterface<'static, BodyCx>>(d)?;
    i.is_source_promotable(body, d).then_some(d)
}

/// `PtrLikeTypeInterface::clonePtrWith` of a memref: `t` in the memory space `space`
fn with_space<'a>(t: &Type<'a>, space: Option<&Attribute<'a>>) -> Option<Type<'a>> {
    let Type::Shaped(s) = t else { return None };
    if s.kind != ShapedKind::MemRef {
        return None;
    }
    let mut extras: Vec<Attribute<'a>> = s.extras.iter().filter(|a| a.is_layout()).cloned().collect();
    extras.extend(space.cloned());
    Some(Type::Shaped(Box::new(Shaped { extras, ..(**s).clone() })))
}

fn space_of<'r, 'a>(t: &'r Type<'a>) -> Option<&'r Attribute<'a>> {
    match t {
        Type::Shaped(s) => s.memory_space(),
        _ => None,
    }
}

/// `getMemorySpaceCastInfo`: the promotable cast making `src`, and `result` in the memory
/// spaces of its target and of its source
fn cast_info<'a>(body: &Body<'a>, result: &Type<'a>, src: ValueId) -> Option<(OpId, Type<'a>, Type<'a>)> {
    let cast = promotable_cast(body, src)?;
    let i = body.iface::<dyn MemorySpaceCastOpInterface<'static, BodyCx>>(cast)?;
    let (s, t) = (i.get_source_ptr(body, cast), i.get_target_ptr(body, cast));
    let src_ty = with_space(result, space_of(&body[s].ty))?;
    let tgt_ty = with_space(result, space_of(&body[t].ty))?;
    i.is_valid_memory_space_cast(body, cast, tgt_ty.clone(), src_ty.clone()).then_some((cast, tgt_ty, src_ty))
}

/// `bubbleDownInPlaceMemorySpaceCastImpl`: of a promotable cast making `v`, the source it casts
fn in_place_source(body: &Body<'_>, v: ValueId) -> Result<ValueId, Error> {
    let cast = promotable_cast(body, v).ok_or_else(|| Error("no promotable memory space cast".into()))?;
    let i = body.iface::<dyn MemorySpaceCastOpInterface<'static, BodyCx>>(cast).expect("a memory space cast");
    Ok(i.get_source_ptr(body, cast))
}

/// `bubbleDownCastsPassthroughOpImpl` given the cast and types `cast_info` found: `made`, the op
/// made again of the cast's source, cast back to the target memory space
fn passthrough<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, cast: OpId, tgt: Type<'a>, made: Box<dyn mlirformat::Op<'a> + 'a>) -> Result<Option<Vec<ValueId>>, Error> {
    rw.set_before(op);
    let attrs = rw.body[op].attributes();
    let new = rw.emit_box(made);
    rw.body[new].set_attributes(attrs);
    let result = rw.body[new].results[0];
    let c = rw.with_iface::<dyn MemorySpaceCastOpInterface<'static, BodyCx>, _>(cast, |i, rw| i.clone_memory_space_cast_op(rw, cast, tgt, result)).expect("a memory space cast");
    let target = rw.with_iface::<dyn MemorySpaceCastOpInterface<'static, BodyCx>, _>(c, |i, rw| i.get_target_ptr(rw.body, c)).expect("a memory space cast");
    Ok(Some(alloc::vec![target]))
}

#[cfg(feature = "dialect.memref")]
mod memref {
    use mlirformat::memref::{AssumeAlignmentOp, AtomicRMWOp, CastOp, CollapseShapeOp, ExpandShapeOp, LoadOp, MemorySpaceCastOp, ReinterpretCastOp, ReshapeOp, StoreOp, SubViewOp, TransposeOp, ViewOp};

    use super::*;

    impl<'a> MemorySpaceCastOpInterface<'a, BodyCx> for MemorySpaceCastOp<'a> {
        fn get_source_ptr(&self, _: &Body<'a>, _: OpId) -> ValueId {
            self.source
        }

        fn get_target_ptr(&self, b: &Body<'a>, op: OpId) -> ValueId {
            b[op].results[0]
        }

        /// A memref target that is `src` but for its memory space
        fn is_valid_memory_space_cast(&self, _: &Body<'a>, _: OpId, tgt: Type<'a>, src: Type<'a>) -> bool {
            with_space(&tgt, space_of(&src)).is_some_and(|t| t == src)
        }

        fn clone_memory_space_cast_op(&self, rw: &mut Rewriter<'_, 'a>, _: OpId, tgt: Type<'a>, src: ValueId) -> OpId {
            let source_ty = rw.body[src].ty.clone();
            rw.emit(MemorySpaceCastOp { source: src, source_ty, dest: tgt, ..Default::default() })
        }

        /// The only cast recognized as promotable is to the generic space
        fn is_source_promotable(&self, _: &Body<'a>, _: OpId) -> bool {
            space_of(&self.dest).is_none()
        }
    }

    /// `MemorySpaceCastConsumerOpInterface` of memref views returning one memref: made again of
    /// the cast's source, in its memory space
    macro_rules! passthrough {
        ($($op:ident . $src:ident $(: $src_ty:ident)? => $result:ident),+ $(,)?) => {$(
            impl<'a> MemorySpaceCastConsumerOpInterface<'a, BodyCx> for $op<'a> {
                fn bubble_down_casts(&self, rw: &mut Rewriter<'_, 'a>, op: OpId) -> Result<Option<Vec<ValueId>>, Error> {
                    let Some((cast, tgt, res)) = cast_info(rw.body, &self.$result, self.$src) else { return Err(Error("no promotable memory space cast".into())) };
                    let source = rw.with_iface::<dyn MemorySpaceCastOpInterface<'static, BodyCx>, _>(cast, |i, rw| i.get_source_ptr(rw.body, cast)).expect("a memory space cast");
                    let made = $op { $src: source, $($src_ty: rw.body[source].ty.clone(),)? $result: res, ..self.clone() };
                    passthrough(rw, op, cast, tgt, Box::new(made))
                }
            }
        )+};
    }

    passthrough! {
        AssumeAlignmentOp.memref => result,
        CastOp.source: source_ty => dest,
        ReinterpretCastOp.source: source_ty => result,
        ExpandShapeOp.src: src_ty => result,
        CollapseShapeOp.src: src_ty => result,
        ReshapeOp.source: source_ty => result,
        SubViewOp.source: source_ty => result,
        TransposeOp.in_: in_ty => result,
        ViewOp.source: source_ty => result,
    }

    /// `MemorySpaceCastConsumerOpInterface` of memref accesses: reading or writing through the
    /// cast's source in place
    macro_rules! in_place {
        ($($op:ident . $mem:ident : $mem_ty:ident),+ $(,)?) => {$(
            impl<'a> MemorySpaceCastConsumerOpInterface<'a, BodyCx> for $op<'a> {
                fn bubble_down_casts(&self, rw: &mut Rewriter<'_, 'a>, op: OpId) -> Result<Option<Vec<ValueId>>, Error> {
                    let source = in_place_source(rw.body, self.$mem)?;
                    let ty = rw.body[source].ty.clone();
                    rw.update::<$op>(op, |o| {
                        o.$mem = source;
                        o.$mem_ty = ty;
                    });
                    Ok(None)
                }
            }
        )+};
    }

    in_place! {
        LoadOp.memref: memref_ty,
        StoreOp.memref: memref_ty,
        AtomicRMWOp.memref: memref_ty,
    }

    pub fn implement(i: &mut mlirformat::interfaces::Implementations) {
        mlirformat::implement!(i, BodyCx, MemorySpaceCastOp: MemorySpaceCastOpInterface);
        for_each_consumer(i);
    }

    fn for_each_consumer(i: &mut mlirformat::interfaces::Implementations) {
        mlirformat::implement!(i, BodyCx, AssumeAlignmentOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, CastOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, ReinterpretCastOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, ExpandShapeOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, CollapseShapeOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, ReshapeOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, SubViewOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, TransposeOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, ViewOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, LoadOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, StoreOp: MemorySpaceCastConsumerOpInterface);
        mlirformat::implement!(i, BodyCx, AtomicRMWOp: MemorySpaceCastConsumerOpInterface);
    }
}

#[cfg(feature = "dialect.memref")]
pub use memref::implement as implement_memref;

#[cfg(feature = "dialect.vector")]
mod vector {
    use mlirformat::vector::{CompressStoreOp, ExpandLoadOp, GatherOp, LoadOp, MaskedLoadOp, MaskedStoreOp, ScatterOp, StoreOp, TransferReadOp, TransferWriteOp};

    use super::*;

    /// Whether `t` is a memref (`hasPureBufferSemantics` of a transfer)
    fn buffer(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.kind == ShapedKind::MemRef)
    }

    /// `MemorySpaceCastConsumerOpInterface` of vector memory accesses: through the cast's source
    /// in place (of transfers, only on buffers)
    macro_rules! in_place {
        ($($op:ident $(if $pure:ident)?),+ $(,)?) => {$(
            impl<'a> MemorySpaceCastConsumerOpInterface<'a, BodyCx> for $op<'a> {
                fn bubble_down_casts(&self, rw: &mut Rewriter<'_, 'a>, op: OpId) -> Result<Option<Vec<ValueId>>, Error> {
                    $(if !$pure(&self.base_ty) {
                        return Err(Error("not of pure buffer semantics".into()));
                    })?
                    let source = in_place_source(rw.body, self.base)?;
                    let ty = rw.body[source].ty.clone();
                    rw.update::<$op>(op, |o| {
                        o.base = source;
                        o.base_ty = ty;
                    });
                    Ok(None)
                }
            }
        )+

            pub fn implement(i: &mut mlirformat::interfaces::Implementations) {
                $(mlirformat::implement!(i, BodyCx, $op: MemorySpaceCastConsumerOpInterface);)+
            }
        };
    }

    in_place! {
        TransferReadOp if buffer,
        TransferWriteOp if buffer,
        LoadOp,
        StoreOp,
        MaskedLoadOp,
        MaskedStoreOp,
        GatherOp,
        ScatterOp,
        ExpandLoadOp,
        CompressStoreOp,
    }
}

#[cfg(feature = "dialect.vector")]
pub use vector::implement as implement_vector;
