use alloc::vec;
use alloc::vec::Vec;

use mlirformat::emitc::CastOp;
use mlirformat::interfaces::side_effect_interfaces::{ConditionallySpeculatable, MemoryEffectOpInterface};
use mlirformat::interfaces::types::{EffectInstance, Speculatability};
use mlirformat::interfaces::Implementations;
use mlirformat::EffectKind;

use crate::{Body, BodyCx, Dialect, OpId};

pub struct EmitcDialect;

impl Dialect for EmitcDialect {
    fn namespace(&self) -> &str {
        "emitc"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        Some(alloc::boxed::Box::new(mlirformat::emitc::ConstantOp { value: value.clone(), result: ty.clone(), ..Default::default() }))
    }

    fn implement(&self, i: &mut Implementations) {
        crate::casts::implement_emitc(i);
        mlirformat::implement!(i, BodyCx, CastOp: MemoryEffectOpInterface, ConditionallySpeculatable);
    }
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for CastOp<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        if self.pure { Vec::new() } else { vec![EffectInstance::on(EffectKind::Read, None), EffectInstance::on(EffectKind::Write, None)] }
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for CastOp<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        if self.pure { Speculatability::Speculatable } else { Speculatability::NotSpeculatable }
    }
}
