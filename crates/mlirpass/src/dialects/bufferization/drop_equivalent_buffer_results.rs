//! `drop-equivalent-buffer-results` (upstream `DropEquivalentBufferResults.cpp`): a function
//! result every `func.return` gives as one of its arguments (through `memref.cast`s) is dropped,
//! its calls taking the argument instead (cast to the result's type where it differs)
//!
//! Option `modify-public-functions`: public functions too.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FunctionType, OpId, Type, ValueId, SSA};
use mlirformat::{func, memref, Visibility};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::symbols::{find_symbol, visibility};

/// The ops the pass looks at or makes
pub(crate) trait DropResultsRegistry<'a>: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<memref::CastOp<'a>> {}

impl<'a, O> DropResultsRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<memref::CastOp<'a>> {}

fn is_argument<'a, O: DropResultsRegistry<'a>>(ssa: &SSA<'a, O>, mut v: ValueId, arg: ValueId) -> bool {
    while let Some(c) = ssa.defining_op(v).filter(|d| ssa.get::<memref::CastOp<'a>>(*d).is_some()) {
        v = ssa.operand(c, 0);
    }
    v == arg
}

fn kept<T>(xs: Vec<T>, dropped: &BTreeMap<usize, usize>) -> Vec<T> {
    xs.into_iter().enumerate().filter(|(i, _)| !dropped.contains_key(i)).map(|(_, x)| x).collect()
}

/// The results of `f` its returns give as arguments, dropped from it: each one's argument
fn drop_results<'a, O: DropResultsRegistry<'a>>(ssa: &mut SSA<'a, O>, f: OpId) -> BTreeMap<usize, usize> {
    let region = ssa.regions(f)[0];
    let returns: Vec<OpId> = ssa.blocks(region).iter().filter_map(|k| ssa.last_op(*k)).filter(|t| ssa.get::<func::Return<'a>>(*t).is_some()).collect();
    let mut to_arg = BTreeMap::new();
    if returns.is_empty() {
        return to_arg;
    }
    let Some(Type::Function(ft)) = ssa.get::<func::FuncOp<'a>>(f).map(|x| x.function_type.clone()) else { return to_arg };
    let args: Vec<ValueId> = ssa.args(ssa.blocks(region)[0]).to_vec();
    for i in 0..ft.results.len() {
        let ops: Vec<ValueId> = returns.iter().map(|r| ssa.operand(*r, i)).collect();
        if let Some(a) = args.iter().position(|a| ops.iter().all(|o| is_argument(ssa, *o, *a))) {
            to_arg.insert(i, a);
        }
    }
    if to_arg.is_empty() {
        return to_arg;
    }
    if let Some(x) = ssa.get_mut::<func::FuncOp<'a>>(f) {
        x.function_type = Type::Function(Box::new(FunctionType { inputs: ft.inputs.clone(), results: kept(ft.results.clone(), &to_arg) }));
        if let Some(Attribute::Array(xs)) = x.res_attrs.take() {
            x.res_attrs = Some(Attribute::Array(kept(xs, &to_arg)));
        }
    }
    for r in returns {
        let operands = kept(ssa.operands(r).to_vec(), &to_arg);
        let types = operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
        let loc = ssa.loc(r).cloned();
        let n = ssa.create(func::Return::default(), func::Return::state(func::ReturnParts { operands, types }, Vec::new(), loc));
        ssa.insert(n, mlircontext::At::Before(r));
        ssa.erase(r);
    }
    to_arg
}

/// `drop-equivalent-buffer-results`, on a `builtin.module`
pub struct DropEquivalentBufferResults;

impl<'a, O: DropResultsRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for DropEquivalentBufferResults {
    const NAME: &'static str = "drop-equivalent-buffer-results";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["modify-public-functions"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let modify_public = options.flag("modify-public-functions", false)?;
        let skip = |ssa: &SSA<'a, O>, f: OpId| (visibility(ssa, f) == Visibility::Public && !modify_public) || ssa.blocks(ssa.regions(f)[0]).is_empty();
        let mut calls: BTreeMap<OpId, Vec<OpId>> = BTreeMap::new();
        let all: Vec<OpId> = ssa.postorder(op).into_iter().filter(|o| ssa.get::<func::Call<'a>>(*o).is_some()).collect();
        for call in all {
            let Some(Attribute::SymbolRef(p)) = ssa.get::<func::Call<'a>>(call).map(|c| c.callee.clone()) else { continue };
            let [name] = &p[..] else { continue };
            let Some(callee) = find_symbol(ssa, op, name.trim_matches('"')).filter(|c| ssa.get::<func::FuncOp<'a>>(*c).is_some()) else { continue };
            if skip(ssa, callee) {
                continue;
            }
            calls.entry(callee).or_default().push(call);
        }
        let Some(&top) = ssa.regions(op).first().and_then(|r| ssa.blocks(*r).first()) else { return Ok(()) };
        let funcs: Vec<OpId> = ssa.block_ops(top).filter(|f| ssa.get::<func::FuncOp<'a>>(*f).is_some()).collect();
        for f in funcs {
            if skip(ssa, f) {
                continue;
            }
            let to_arg = drop_results(ssa, f);
            if to_arg.is_empty() {
                continue;
            }
            for call in calls.remove(&f).unwrap_or_default() {
                let results: Vec<ValueId> = ssa.results(call).to_vec();
                let keep: Vec<ValueId> = results.iter().enumerate().filter(|(i, _)| !to_arg.contains_key(i)).map(|(_, r)| *r).collect();
                let types: Vec<Type<'a>> = keep.iter().map(|v| ssa.value_type(*v).clone()).collect();
                let Some(old) = ssa.get::<func::Call<'a>>(call).cloned() else { continue };
                let p = func::Call::parts(ssa, call);
                let loc = ssa.loc(call).cloned();
                let n = ssa.create(old, func::Call::state(func::CallParts { operands: p.operands.clone(), arg_types: p.arg_types, results: types }, Vec::new(), loc));
                ssa.insert(n, mlircontext::At::Before(call));
                let new_results: Vec<ValueId> = ssa.results(n).to_vec();
                for (r, nr) in keep.iter().zip(new_results) {
                    ssa.replace_all_uses(*r, nr);
                }
                for (i, a) in &to_arg {
                    let mut v = p.operands[*a];
                    let want = ssa.value_type(results[*i]).clone();
                    if *ssa.value_type(v) != want {
                        let source_ty = ssa.value_type(v).clone();
                        let c = ssa.create(memref::CastOp::default(), memref::CastOp::state(memref::CastOpParts { source: v, source_ty, dest: want }, Vec::new(), None));
                        ssa.insert(c, mlircontext::At::Before(call));
                        v = ssa.result(c, 0);
                    }
                    ssa.replace_all_uses(results[*i], v);
                }
                ssa.erase(call);
            }
        }
        Ok(())
    }
}
