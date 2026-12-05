//! `convert-ub-to-spirv` (upstream `UBToSPIRV.cpp`): `ub.poison` of a scalar as `spirv.Undef` of
//! its converted type, `ub.unreachable` as `spirv.Unreachable`; types by the SPIR-V type converter
//! of the op's target environment

use alloc::vec::Vec;
use mlircontext::{Contains, Error, OpId, Type, SSA};
use mlirformat::{builtin, spirv, ub};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvDefaults, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait UbSpirvRegistry<'a>: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<ub::PoisonOp<'a>> + Contains<ub::UnreachableOp<'a>> + Contains<spirv::UndefOp<'a>> + Contains<spirv::UnreachableOp<'a>> {}

impl<'a, O> UbSpirvRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<ub::PoisonOp<'a>> + Contains<ub::UnreachableOp<'a>> + Contains<spirv::UndefOp<'a>> + Contains<spirv::UnreachableOp<'a>> {}

/// `ub.poison` of an integer, index or float as `spirv.Undef`
pub struct PoisonToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: UbSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for PoisonToSpirv<C> {
    const NAME: &'static str = "PoisonOpLowering";

    fn matches(op: &O) -> bool {
        Contains::<ub::PoisonOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ty = rw.ssa().value_type(rw.ssa().result(op, 0)).clone();
        if !matches!(ty, Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return false;
        }
        let Some(result) = SpirvTypes::at::<O, C>(rw.ssa(), op).convert(&ty) else { return false };
        let v = rw.put(spirv::UndefOp::default(), spirv::UndefOp::state(spirv::UndefOpParts { result }, Vec::new(), None));
        rw.replace_converted(op, &[v]);
        true
    }
}

/// `ub.unreachable` as `spirv.Unreachable`
pub struct UnreachableToSpirv;

impl<'a, O: UbSpirvRegistry<'a>> Pattern<'a, O> for UnreachableToSpirv {
    const NAME: &'static str = "UnreachableOpLowering";

    fn matches(op: &O) -> bool {
        Contains::<ub::UnreachableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        rw.replace_with(op, spirv::UnreachableOp::default(), spirv::UnreachableOp::state(spirv::UnreachableOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        true
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (PoisonToSpirv<C>, (UnreachableToSpirv, ()));

/// `convert-ub-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertUbToSpirv;

impl<'a, O: UbSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertUbToSpirv {
    const NAME: &'static str = "convert-ub-to-spirv";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, PatternsOf<SpirvDefaults<false>>> = Selection::all();
        apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
    }
}
