//! `convert-cf-to-spirv` (upstream `ControlFlowToSPIRV.cpp`): `cf.br` / `cf.cond_br` as
//! `spirv.Branch` / `spirv.BranchConditional` of the converted operands, their destinations'
//! arguments given the converted types (upstream's `legalizeBlockArguments`); options
//! `emulate-lt-32-bit-scalar-types`, `emulate-unsupported-float-types`

use alloc::vec::Vec;
use mlircontext::{BlockId, Contains, Error, OpId, Type, ValueId, SSA};
use mlirformat::{builtin, cf, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvEmulation, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait CfSpirvRegistry<'a>: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<spirv::BranchOp<'a>> + Contains<spirv::BranchConditionalOp<'a>> {}

impl<'a, O> CfSpirvRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<spirv::BranchOp<'a>> + Contains<spirv::BranchConditionalOp<'a>> {}

/// Operand group `g` of `op`, each value of the type `tc` makes of it
fn converted_group<'a, O: CfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId, g: usize) -> Option<Vec<ValueId>> {
    let vs = rw.ssa().operand_group(op, g).to_vec();
    vs.into_iter()
        .map(|v| {
            let to = tc.convert(rw.ssa().value_type(v))?;
            Some(rw.materialize(v, to))
        })
        .collect()
}

fn types<'a, O: CfSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| rw.ssa().value_type(*v).clone()).collect()
}

/// The arguments of `block` given their converted types
fn legalize_args<'a, O: CfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, block: BlockId) -> Option<()> {
    rw.convert_block_args_by(block, |t| tc.convert(t))
}

/// `cf.br` as `spirv.Branch`
pub struct BranchToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: CfSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for BranchToSpirv<C> {
    const NAME: &'static str = "BranchOpPattern";

    fn matches(op: &O) -> bool {
        Contains::<cf::Br<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        rw.set_before(op);
        let Some(target_operands) = converted_group(rw, &tc, op, 0) else { return false };
        let target = rw.ssa().successors(op)[0];
        if legalize_args(rw, &tc, target).is_none() {
            return false;
        }
        let target_operands_ty = types(rw, &target_operands);
        rw.replace_with(op, spirv::BranchOp::default(), spirv::BranchOp::state(spirv::BranchOpParts { target_operands, target, target_operands_ty }, Vec::new(), None));
        true
    }
}

/// `cf.cond_br` as `spirv.BranchConditional`
pub struct CondBranchToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: CfSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for CondBranchToSpirv<C> {
    const NAME: &'static str = "CondBranchOpPattern";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        rw.set_before(op);
        let condition = rw.ssa().operand(op, 0);
        let (Some(true_target_operands), Some(false_target_operands)) = (converted_group(rw, &tc, op, 1), converted_group(rw, &tc, op, 2)) else { return false };
        let &[true_target, false_target] = rw.ssa().successors(op) else { return false };
        if legalize_args(rw, &tc, true_target).is_none() || legalize_args(rw, &tc, false_target).is_none() {
            return false;
        }
        let parts = spirv::BranchConditionalOpParts {
            condition,
            condition_ty: rw.ssa().value_type(condition).clone(),
            true_target_operands_ty: types(rw, &true_target_operands),
            false_target_operands_ty: types(rw, &false_target_operands),
            true_target_operands,
            false_target_operands,
            true_target,
            false_target,
        };
        rw.replace_with(op, spirv::BranchConditionalOp::default(), spirv::BranchConditionalOp::state(parts, Vec::new(), None));
        true
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (BranchToSpirv<C>, (CondBranchToSpirv<C>, ()));

fn run<'a, O: CfSpirvRegistry<'a>, C: SpirvConfig>(ssa: &mut SSA<'a, O>, op: OpId) -> Result<(), Error> {
    let patterns: Selection<'a, O, PatternsOf<C>> = Selection::all();
    apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
}

/// `convert-cf-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertCfToSpirv;

impl<'a, O: CfSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertCfToSpirv {
    const NAME: &'static str = "convert-cf-to-spirv";
    const OPTIONS: &'static [&'static str] = &["emulate-lt-32-bit-scalar-types", "emulate-unsupported-float-types"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        match (options.flag("emulate-lt-32-bit-scalar-types", true)?, options.flag("emulate-unsupported-float-types", true)?) {
            (true, true) => run::<O, SpirvEmulation<true, true>>(ssa, op),
            (true, false) => run::<O, SpirvEmulation<true, false>>(ssa, op),
            (false, true) => run::<O, SpirvEmulation<false, true>>(ssa, op),
            (false, false) => run::<O, SpirvEmulation<false, false>>(ssa, op),
        }
    }
}
