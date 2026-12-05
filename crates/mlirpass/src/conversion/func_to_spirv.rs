//! `convert-func-to-spirv` (upstream `FuncToSPIRV.cpp` and `SPIRVConversion.cpp`'s
//! `FuncOpConversion`): `func.func` of at most one result as `spirv.func` of the converted
//! signature (its other attributes kept, `function_control` `None`), `func.call` as
//! `spirv.FunctionCall`, `func.return` as `spirv.Return` / `spirv.ReturnValue`; options
//! `emulate-lt-32-bit-scalar-types`, `emulate-unsupported-float-types`

use alloc::boxed::Box;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FunctionType, NamedAttr, OpId, Type, ValueId, SSA};
use mlirformat::{builtin, func, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvEmulation, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait FuncSpirvRegistry<'a>: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<spirv::FuncOp<'a>> + Contains<spirv::FunctionCallOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ReturnValueOp<'a>> {}

impl<'a, O> FuncSpirvRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<spirv::FuncOp<'a>> + Contains<spirv::FunctionCallOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ReturnValueOp<'a>> {}

/// The operands of `op`, each of the type `tc` makes of it
fn converted_operands<'a, O: FuncSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> Option<Vec<ValueId>> {
    let vs = rw.ssa().operands(op).to_vec();
    vs.into_iter()
        .map(|v| {
            let to = tc.convert(rw.ssa().value_type(v))?;
            Some(rw.materialize(v, to))
        })
        .collect()
}

/// `func.func` as `spirv.func`
pub struct FuncToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: FuncSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for FuncToSpirv<C> {
    const NAME: &'static str = "FuncOpConversion";

    fn matches(op: &O) -> bool {
        Contains::<func::FuncOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        let ssa = rw.ssa();
        let Some(f) = ssa.get::<func::FuncOp<'a>>(op).cloned() else { return false };
        let Type::Function(fty) = &f.function_type else { return false };
        if fty.results.len() > 1 {
            return false;
        }
        let Some(inputs) = fty.inputs.iter().map(|t| tc.convert(t)).collect::<Option<Vec<_>>>() else { return false };
        let Some(results) = fty.results.iter().map(|t| tc.convert(t)).collect::<Option<Vec<_>>>() else { return false };
        let region = ssa.regions(op)[0];
        let declaration = ssa.blocks(region).is_empty();
        // every attribute but the name and the type (upstream copies them over)
        let mut attrs: Vec<NamedAttr<'a>> = ssa.attrs(op).to_vec();
        if let Some(v) = &f.sym_visibility {
            attrs.push(NamedAttr { name: "sym_visibility".into(), value: Some(Attribute::str(v)) });
        }
        if f.no_inline {
            attrs.push(NamedAttr { name: "no_inline".into(), value: None });
        }
        rw.set_before(op);
        let new_ty = Type::Function(Box::new(FunctionType { inputs, results }));
        let body = rw.modify(op, |s| s.create_region());
        let new_op = spirv::FuncOp {
            function_type: Attribute::Type(new_ty),
            arg_attrs: f.arg_attrs.clone(),
            res_attrs: f.res_attrs.clone(),
            sym_name: Attribute::str(&f.sym_name),
            function_control: Attribute::dialect("spirv.function_control", "<None>"),
            ..Default::default()
        };
        let new = rw.create(new_op, spirv::FuncOp::state(spirv::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None));
        if !declaration {
            let into = rw.ssa().regions(new)[0];
            rw.inline_region(region, into, 0);
            let entry = rw.ssa().blocks(into)[0];
            if rw.convert_block_args_by(entry, |t| tc.convert(t)).is_none() {
                return false;
            }
        }
        rw.erase_op(op);
        true
    }
}

/// `func.call` of at most one result as `spirv.FunctionCall`
pub struct CallToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: FuncSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for CallToSpirv<C> {
    const NAME: &'static str = "CallOpPattern";

    fn matches(op: &O) -> bool {
        Contains::<func::Call<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        let ssa = rw.ssa();
        let Some(callee) = ssa.get::<func::Call<'a>>(op).map(|c| c.callee.clone()) else { return false };
        let results: Vec<ValueId> = ssa.results(op).to_vec();
        if results.len() > 1 {
            return false;
        }
        let Some(return_value) = results.iter().map(|r| tc.convert(ssa.value_type(*r))).collect::<Option<Vec<_>>>() else { return false };
        rw.set_before(op);
        let Some(arguments) = converted_operands(rw, &tc, op) else { return false };
        let arguments_ty = arguments.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let call = spirv::FunctionCallOp { callee, ..Default::default() };
        let n = rw.create(call, spirv::FunctionCallOp::state(spirv::FunctionCallOpParts { arguments, arguments_ty, return_value }, Vec::new(), None));
        let vals: Vec<ValueId> = rw.ssa().results(n).to_vec();
        rw.replace_converted(op, &vals);
        true
    }
}

/// `func.return` of at most one value as `spirv.Return` / `spirv.ReturnValue`
pub struct ReturnToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: FuncSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for ReturnToSpirv<C> {
    const NAME: &'static str = "ReturnOpPattern";

    fn matches(op: &O) -> bool {
        Contains::<func::Return<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if rw.ssa().operands(op).len() > 1 {
            return false;
        }
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        rw.set_before(op);
        let Some(ops) = converted_operands(rw, &tc, op) else { return false };
        match ops[..] {
            [] => {
                rw.replace_with(op, spirv::ReturnOp::default(), spirv::ReturnOp::state(spirv::ReturnOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
            }
            [value] => {
                let value_ty = rw.ssa().value_type(value).clone();
                rw.replace_with(op, spirv::ReturnValueOp::default(), spirv::ReturnValueOp::state(spirv::ReturnValueOpParts { value, value_ty }, Vec::new(), None));
            }
            _ => return false,
        }
        true
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (FuncToSpirv<C>, (CallToSpirv<C>, (ReturnToSpirv<C>, ())));

fn run<'a, O: FuncSpirvRegistry<'a>, C: SpirvConfig>(ssa: &mut SSA<'a, O>, op: OpId) -> Result<(), Error> {
    let patterns: Selection<'a, O, PatternsOf<C>> = Selection::all();
    apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
}

/// `convert-func-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertFuncToSpirv;

impl<'a, O: FuncSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertFuncToSpirv {
    const NAME: &'static str = "convert-func-to-spirv";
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
