use alloc::vec::Vec;

use mlirformat::acc::{
    AttachOp, CacheOp, CopyinOp, CopyoutOp, CreateOp, DeclareDeviceResidentOp, DeclareLinkOp, DeleteOp, DetachOp, DevicePtrOp, FirstprivateOp, GetDevicePtrOp, KernelsOp, NoCreateOp,
    ParallelOp, PresentOp, PrivateOp, ReductionOp, SerialOp, UpdateDeviceOp, UpdateHostOp, UseDeviceOp,
};
use mlirformat::EffectKind;

use mlirformat::interfaces::side_effect_interfaces::MemoryEffectOpInterface;
use mlirformat::interfaces::Implementations;
use crate::BodyCx;
use crate::{Body, Dialect, OpId};
use mlirformat::interfaces::types::{EffectInstance, Resource};

pub struct AccDialect;

#[derive(Clone, Copy)]
enum Fx {
    ReadCounters,
    WriteCounters,
    ReadDevice,
    ReadDeviceOutside,
    ReadOperand(usize),
    WriteOperand(usize),
    WriteResult,
}

const ENTRY_VAR: usize = 0;
const EXIT_ACC_VAR: usize = 0;
const EXIT_VAR: usize = 1;

use Fx::{ReadCounters as RC, ReadDevice as RD, ReadDeviceOutside as RDO, ReadOperand as RO, WriteCounters as WC, WriteOperand as WO, WriteResult as WR};

/// Whether `op` is inside a compute construct (`acc.parallel`, `acc.kernels`, `acc.serial`)
fn in_compute(b: &Body<'_>, op: OpId) -> bool {
    let mut at = b.parent_op(op);
    while let Some(p) = at {
        let n = &b[p];
        if n.typed::<ParallelOp>().is_some() || n.typed::<KernelsOp>().is_some() || n.typed::<SerialOp>().is_some() {
            return true;
        }
        at = b.parent_op(p);
    }
    false
}

/// The effects `fx` name, of data clause op `op`
fn effects(fx: &[Fx], b: &Body<'_>, op: OpId) -> Vec<EffectInstance> {
    let on = |kind, resource| EffectInstance { kind, value: None, resource };
    let mut out = Vec::new();
    for f in fx {
        match *f {
            Fx::ReadCounters => out.push(on(EffectKind::Read, Resource::AccRuntimeCounters)),
            Fx::WriteCounters => out.push(on(EffectKind::Write, Resource::AccRuntimeCounters)),
            Fx::ReadDevice => out.push(on(EffectKind::Read, Resource::AccCurrentDeviceId)),
            Fx::ReadDeviceOutside if !in_compute(b, op) => out.push(on(EffectKind::Read, Resource::AccCurrentDeviceId)),
            Fx::ReadDeviceOutside => {}
            Fx::ReadOperand(g) => out.extend(b[op].op.parts().operands.get(g).copied().unwrap_or_default().iter().map(|v| EffectInstance::on(EffectKind::Read, Some(*v)))),
            Fx::WriteOperand(g) => out.extend(b[op].op.parts().operands.get(g).copied().unwrap_or_default().iter().map(|v| EffectInstance::on(EffectKind::Write, Some(*v)))),
            Fx::WriteResult => out.extend(b[op].results.first().map(|r| EffectInstance::on(EffectKind::Write, Some(*r)))),
        }
    }
    out
}

/// `MemoryEffectOpInterface` for each data clause op, with its effects
macro_rules! data_clauses {
    ($($op:ident => [$($fx:expr),* $(,)?]),* $(,)?) => {
        $(
            impl<'a> MemoryEffectOpInterface<'a, BodyCx> for $op<'a> {
                fn get_effects(&self, b: &Body<'a>, op: OpId) -> Vec<EffectInstance> {
                    effects(&[$($fx),*], b, op)
                }
            }
        )*

        fn implement_data_clauses(i: &mut Implementations) {
            $(mlirformat::implement!(i, BodyCx, $op: MemoryEffectOpInterface);)*
        }
    };
}

data_clauses! {
    AttachOp => [RC, WC, RD, RO(ENTRY_VAR)],
    CacheOp => [],
    CopyinOp => [RC, WC, RD, RO(ENTRY_VAR), WR],
    CopyoutOp => [RC, WC, RD, RO(EXIT_ACC_VAR), WO(EXIT_VAR)],
    CreateOp => [RC, WC, RD, WR],
    DeclareDeviceResidentOp => [WC, RD, RO(ENTRY_VAR)],
    DeclareLinkOp => [WC, RD, RO(ENTRY_VAR)],
    DeleteOp => [RC, WC, RD, RO(EXIT_ACC_VAR)],
    DetachOp => [RC, WC, RD, RO(EXIT_ACC_VAR)],
    DevicePtrOp => [RC, RD],
    FirstprivateOp => [RDO, RO(ENTRY_VAR), WR],
    GetDevicePtrOp => [RC, RD],
    NoCreateOp => [RC, WC, RD],
    PresentOp => [RC, WC, RD],
    PrivateOp => [RDO, WR],
    ReductionOp => [RDO, RO(ENTRY_VAR), WR],
    UpdateDeviceOp => [RD, RO(ENTRY_VAR), WR],
    UpdateHostOp => [RC, WC, RD, RO(EXIT_ACC_VAR), WO(EXIT_VAR)],
    UseDeviceOp => [RC, RD],
}

impl Dialect for AccDialect {
    fn namespace(&self) -> &str {
        "acc"
    }

    fn implement(&self, i: &mut Implementations) {
        implement_data_clauses(i);
    }
}
