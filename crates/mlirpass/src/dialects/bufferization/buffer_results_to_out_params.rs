//! `buffer-results-to-out-params` (upstream `BufferResultsToOutParams.cpp`): a function's memref
//! results become arguments its callers allocate; the returned buffer is copied into the argument
//! (or, with `hoist-static-allocs` / `hoist-dynamic-allocs`, its allocation replaced by it)
//!
//! Options: `add-result-attr` (the new arguments marked `bufferize.result`), the two hoists,
//! `modify-public-functions`.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, Contains, Def, Dim, Error, FunctionType, NamedAttr, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::{func, memref, Visibility};
use moremath::Executor;

use crate::analysis::MemrefLayout;
use crate::pass::{Options, Pass};
use crate::symbols::{find_symbol, visibility};

/// The ops the pass looks at or makes
pub(crate) trait OutParamsRegistry<'a>: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::ReallocOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::CastOp<'a>> {}

impl<'a, O> OutParamsRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::ReallocOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::CastOp<'a>> {}

struct Opts {
    add_result_attr: bool,
    hoist_static: bool,
    hoist_dynamic: bool,
    modify_public: bool,
}

fn shaped<'x, 'a>(t: &'x Type<'a>) -> Option<&'x Shaped<'a>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(s),
        _ => None,
    }
}

fn fully_dynamic(s: &Shaped<'_>) -> bool {
    s.strides_and_offset().is_some_and(|(st, off)| st.iter().all(|x| *x == Dim::DYNAMIC) && off == Dim::DYNAMIC)
}

fn static_shape(s: &Shaped<'_>) -> bool {
    s.shape.as_ref().is_some_and(|d| d.iter().all(|x| matches!(x, Dim::Static(_))))
}

fn without_layout<'a>(s: &Shaped<'a>) -> Type<'a> {
    let extras = s.extras.iter().filter(|a| !a.is_layout()).cloned().collect();
    Type::Shaped(Box::new(Shaped { extras, ..s.clone() }))
}

fn skip<'a, O: OutParamsRegistry<'a>>(ssa: &SSA<'a, O>, f: OpId, o: &Opts) -> bool {
    (visibility(ssa, f) == Visibility::Public && !o.modify_public) || ssa.blocks(ssa.regions(f)[0]).is_empty()
}

fn dicts<'a>(a: &Option<Attribute<'a>>, n: usize) -> Vec<Attribute<'a>> {
    match a {
        Some(Attribute::Array(xs)) => xs.clone(),
        _ => vec![Attribute::Dict(Vec::new()); n],
    }
}

fn packed<'a>(xs: Vec<Attribute<'a>>) -> Option<Attribute<'a>> {
    (!xs.iter().all(|x| matches!(x, Attribute::Dict(d) if d.is_empty()))).then_some(Attribute::Array(xs))
}

/// `f`'s memref results made arguments: the new arguments
fn update_func<'a, O: OutParamsRegistry<'a>>(ssa: &mut SSA<'a, O>, f: OpId, o: &Opts) -> Result<Vec<ValueId>, Error> {
    let Some(old) = ssa.get::<func::FuncOp<'a>>(f).cloned() else { return Ok(Vec::new()) };
    let Type::Function(ft) = &old.function_type else { return Ok(Vec::new()) };
    let mut erased = Vec::new();
    for (i, t) in ft.results.iter().enumerate() {
        if let Some(s) = shaped(t) {
            if !s.identity_layout() && !fully_dynamic(s) {
                return Err(Error(String::from("cannot create out param for result with unsupported layout")));
            }
            erased.push(i);
        }
    }
    let types: Vec<Type<'a>> = erased.iter().map(|i| ft.results[*i].clone()).collect();
    let mut inputs = ft.inputs.clone();
    inputs.extend(types.iter().cloned());
    let results: Vec<Type<'a>> = ft.results.iter().enumerate().filter(|(i, _)| !erased.contains(i)).map(|(_, t)| t.clone()).collect();
    let res = dicts(&old.res_attrs, ft.results.len());
    let mut args = dicts(&old.arg_attrs, ft.inputs.len());
    for i in &erased {
        let mut d = match &res[*i] {
            Attribute::Dict(d) => d.clone(),
            _ => Vec::new(),
        };
        if o.add_result_attr {
            d.push(NamedAttr { name: "bufferize.result".into(), value: None });
        }
        args.push(Attribute::Dict(d));
    }
    if let Some(x) = ssa.get_mut::<func::FuncOp<'a>>(f) {
        x.function_type = Type::Function(Box::new(FunctionType { inputs, results }));
        x.arg_attrs = packed(args);
        if old.res_attrs.is_some() {
            x.res_attrs = packed(res.into_iter().enumerate().filter(|(i, _)| !erased.contains(i)).map(|(_, x)| x).collect());
        }
    }
    let entry = ssa.blocks(ssa.regions(f)[0])[0];
    Ok(types.into_iter().map(|t| ssa.add_arg(entry, t, None)).collect())
}

/// The dynamic sizes of the allocation of `v`, where all are arguments of `f`'s entry
fn dynamic_size<'a, O: OutParamsRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId, f: OpId) -> Vec<ValueId> {
    let Some(def) = ssa.defining_op(v) else { return Vec::new() };
    let entry = ssa.blocks(ssa.regions(f)[0])[0];
    let mut out = Vec::new();
    for s in ssa.operands(def) {
        if *ssa.value_type(*s) != Type::Index {
            continue;
        }
        match ssa.def(*s) {
            Def::Arg(blk, _) if blk == entry => out.push(*s),
            _ => return Vec::new(),
        }
    }
    out
}

/// `f`'s returns giving its memrefs through the arguments `out`: the dynamic sizes of the first
fn update_returns<'a, O: OutParamsRegistry<'a>>(ssa: &mut SSA<'a, O>, f: OpId, out: &[ValueId], o: &Opts) -> Vec<Vec<ValueId>> {
    let rets: Vec<OpId> = ssa.preorder(f).filter(|x| ssa.get::<func::Return<'a>>(*x).is_some()).collect();
    let mut first = None;
    for r in rets {
        let ops: Vec<ValueId> = ssa.operands(r).to_vec();
        let (copy, keep): (Vec<ValueId>, Vec<ValueId>) = ops.iter().partition(|v| shaped(ssa.value_type(**v)).is_some());
        let mut sizes = Vec::new();
        for (orig, arg) in copy.iter().zip(out) {
            let Some(s) = shaped(ssa.value_type(*orig)).cloned() else { continue };
            let st = static_shape(&s);
            let hoist = (o.hoist_static && st) || (o.hoist_dynamic && !st);
            let alloc = ssa.defining_op(*orig).filter(|d| ssa.get::<memref::AllocOp<'a>>(*d).is_some() || ssa.get::<memref::AllocaOp<'a>>(*d).is_some() || ssa.get::<memref::ReallocOp<'a>>(*d).is_some());
            match alloc {
                Some(d) if hoist => {
                    let ds = if st { Vec::new() } else { dynamic_size(ssa, *orig, f) };
                    ssa.replace_all_uses(*orig, *arg);
                    if !st {
                        sizes.push(ds);
                    }
                    ssa.erase(d);
                }
                _ => {
                    let (source_ty, target_ty) = (ssa.value_type(*orig).clone(), ssa.value_type(*arg).clone());
                    let c = ssa.create(memref::CopyOp::default(), memref::CopyOp::state(memref::CopyOpParts { source: *orig, target: *arg, source_ty, target_ty }, Vec::new(), None));
                    ssa.insert(c, At::Before(r));
                }
            }
        }
        let types = keep.iter().map(|v| ssa.value_type(*v).clone()).collect();
        let loc = ssa.loc(r).cloned();
        let n = ssa.create(func::Return::default(), func::Return::state(func::ReturnParts { operands: keep, types }, Vec::new(), loc));
        ssa.insert(n, At::Before(r));
        ssa.erase(r);
        first.get_or_insert(sizes);
    }
    first.unwrap_or_default()
}

/// The calls of the changed functions: their memref results allocated by them and passed
fn update_calls<'a, O: OutParamsRegistry<'a>>(ssa: &mut SSA<'a, O>, module: OpId, sizes: &BTreeMap<OpId, Vec<Vec<ValueId>>>, o: &Opts) -> Result<(), Error> {
    let calls: Vec<OpId> = ssa.postorder(module).into_iter().filter(|x| ssa.get::<func::Call<'a>>(*x).is_some()).collect();
    for call in calls {
        let Some(c) = ssa.get::<func::Call<'a>>(call).cloned() else { continue };
        let name = match &c.callee {
            Attribute::SymbolRef(p) if p.len() == 1 => String::from(p[0].trim_matches('"')),
            _ => continue,
        };
        let Some(callee) = find_symbol(ssa, module, &name).filter(|x| ssa.get::<func::FuncOp<'a>>(*x).is_some()) else {
            return Err(Error(format!("cannot find callee '@{name}' in symbol table")));
        };
        if skip(ssa, callee, o) {
            continue;
        }
        let results: Vec<ValueId> = ssa.results(call).to_vec();
        let (outs, keep): (Vec<ValueId>, Vec<ValueId>) = results.iter().partition(|v| shaped(ssa.value_type(**v)).is_some());
        let ds = sizes.get(&callee).cloned().unwrap_or_default();
        let mut k = 0;
        let mut params = Vec::new();
        let operands: Vec<ValueId> = ssa.operands(call).to_vec();
        for m in outs {
            let Some(s) = shaped(ssa.value_type(m)).cloned() else { continue };
            let st = static_shape(&s);
            let mut d = ds.get(k).cloned().unwrap_or_default();
            if !st && d.is_empty() {
                return Err(Error(String::from("cannot create out param for dynamically shaped result")));
            }
            if st {
                d.clear();
            } else {
                k += 1;
                let entry = ssa.blocks(ssa.regions(callee)[0])[0];
                let cargs: Vec<ValueId> = ssa.args(entry).to_vec();
                d = d.iter().flat_map(|v| operands.iter().zip(&cargs).filter(|(_, a)| *a == v).map(|(x, _)| *x).collect::<Vec<_>>()).collect();
            }
            let at = without_layout(&s);
            let parts = memref::AllocOpParts { dynamic_sizes: d, symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: at.clone() };
            let a = ssa.create(memref::AllocOp::default(), memref::AllocOp::state(parts, Vec::new(), None));
            ssa.insert(a, At::Before(call));
            let mut p = ssa.result(a, 0);
            if !s.identity_layout() {
                let dest = ssa.value_type(m).clone();
                let cast = ssa.create(memref::CastOp::default(), memref::CastOp::state(memref::CastOpParts { source: p, source_ty: at, dest }, Vec::new(), None));
                ssa.insert(cast, At::Before(call));
                p = ssa.result(cast, 0);
            }
            ssa.replace_all_uses(m, p);
            params.push(p);
        }
        let mut ops = operands;
        ops.extend(params);
        let arg_types = ops.iter().map(|v| ssa.value_type(*v).clone()).collect();
        let types: Vec<Type<'a>> = keep.iter().map(|v| ssa.value_type(*v).clone()).collect();
        let loc = ssa.loc(call).cloned();
        let n = ssa.create(func::Call { callee: c.callee.clone(), ..Default::default() }, func::Call::state(func::CallParts { operands: ops, arg_types, results: types }, Vec::new(), loc));
        ssa.insert(n, At::Before(call));
        let new_results: Vec<ValueId> = ssa.results(n).to_vec();
        for (x, r) in keep.iter().zip(new_results) {
            ssa.replace_all_uses(*x, r);
        }
        ssa.erase(call);
    }
    Ok(())
}

/// `buffer-results-to-out-params`, on a `builtin.module`
pub struct BufferResultsToOutParams;

impl<'a, O: OutParamsRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for BufferResultsToOutParams {
    const NAME: &'static str = "buffer-results-to-out-params";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["add-result-attr", "hoist-static-allocs", "hoist-dynamic-allocs", "modify-public-functions"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let o = Opts { add_result_attr: options.flag("add-result-attr", false)?, hoist_static: options.flag("hoist-static-allocs", false)?, hoist_dynamic: options.flag("hoist-dynamic-allocs", false)?, modify_public: options.flag("modify-public-functions", false)? };
        let mut sizes = BTreeMap::new();
        let Some(&top) = ssa.regions(op).first().and_then(|r| ssa.blocks(*r).first()) else { return Ok(()) };
        let funcs: Vec<OpId> = ssa.block_ops(top).filter(|f| ssa.get::<func::FuncOp<'a>>(*f).is_some()).collect();
        for f in funcs {
            if skip(ssa, f, &o) {
                continue;
            }
            let out = update_func(ssa, f, &o)?;
            let s = update_returns(ssa, f, &out, &o);
            sizes.entry(f).or_insert(s);
        }
        update_calls(ssa, op, &sizes, &o)
    }
}
