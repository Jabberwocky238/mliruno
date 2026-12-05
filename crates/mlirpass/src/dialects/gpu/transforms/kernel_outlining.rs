//! `gpu-kernel-outlining` (upstream `GpuKernelOutliningPass`, GPU/Transforms/KernelOutlining.cpp):
//! each `gpu.launch` of a symbol's body becomes a `gpu.func` kernel in a `gpu.module` (the
//! launch's `module` / `function` names, else `<symbol>_kernel`), the symbols it references
//! cloned along, and a `gpu.launch_func` of it in the launch's place; the module is marked
//! `gpu.container_module`
//!
//! Option `data-layout-str`: a `#dlti.dl_spec` the kernel modules get.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, Contains, Def, FunctionType, IntoStatic, Mapping, NamedAttr, OpId, RegionId, Str, Type, ValueId, SSA};
use mlirformat::{arith, gpu, Read};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::symbols::{find_symbol, is_symbol, sym_name, symbol_uses};

/// The ops the pass looks at or makes
pub(crate) trait OutliningRegistry<'a>:
    mlirformat::Registry<'a> + Contains<gpu::LaunchOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::GPUModuleOp<'a>> + Contains<gpu::ReturnOp<'a>> + Contains<gpu::TerminatorOp<'a>> + Contains<gpu::LaunchFunc<'a>> + Contains<gpu::BlockIdOp<'a>> + Contains<gpu::ThreadIdOp<'a>> + Contains<gpu::GridDimOp<'a>> + Contains<gpu::BlockDimOp<'a>> + Contains<gpu::ClusterIdOp<'a>> + Contains<gpu::ClusterDimOp<'a>> + Contains<arith::Constant<'a>>
{
}

impl<'a, O> OutliningRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<gpu::LaunchOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::GPUModuleOp<'a>> + Contains<gpu::ReturnOp<'a>> + Contains<gpu::TerminatorOp<'a>> + Contains<gpu::LaunchFunc<'a>> + Contains<gpu::BlockIdOp<'a>> + Contains<gpu::ThreadIdOp<'a>> + Contains<gpu::GridDimOp<'a>> + Contains<gpu::BlockDimOp<'a>> + Contains<gpu::ClusterIdOp<'a>> + Contains<gpu::ClusterDimOp<'a>> + Contains<arith::Constant<'a>>
{
}

/// `#dlti.dl_spec<#dlti.dl_entry<k, v>, ..>` written `#dlti.dl_spec<k = v, ..>` (the form it
/// reads in), the text as it was where it is not of that form
fn canonical_dl_spec(text: &str) -> String {
    let Some(inner) = text.trim().strip_prefix("#dlti.dl_spec<").and_then(|t| t.strip_suffix('>')) else { return String::from(text) };
    let mut entries = Vec::new();
    let mut rest = inner.trim();
    while let Some(e) = rest.strip_prefix("#dlti.dl_entry<") {
        let (mut depth, mut end) = (1, e.len());
        for (i, c) in e.char_indices() {
            depth += match c {
                '<' | '(' | '[' => 1,
                '>' | ')' | ']' => -1,
                _ => 0,
            };
            if depth == 0 {
                end = i;
                break;
            }
        }
        let Some((k, v)) = e[..end].split_once(',') else { return String::from(text) };
        let value = <Attribute<'_> as Read<'_>>::from_text(v.trim()).map(|a| format!("{a}")).unwrap_or_else(|_| String::from(v.trim()));
        entries.push(format!("{} = {value}", k.trim()));
        rest = e[(end + 1).min(e.len())..].trim_start_matches([',', ' ']);
    }
    if !rest.is_empty() || entries.is_empty() {
        return String::from(text);
    }
    format!("#dlti.dl_spec<{}>", entries.join(", "))
}

fn region_within<'a, O: OutliningRegistry<'a>>(ssa: &SSA<'a, O>, mut r: RegionId, of: RegionId) -> bool {
    loop {
        if r == of {
            return true;
        }
        match ssa.region_parent(r).and_then(|o| ssa.parent_block(o)).and_then(|b| ssa.block_parent(b)) {
            Some(up) => r = up,
            None => return false,
        }
    }
}

fn op_within<'a, O: OutliningRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, region: RegionId) -> bool {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b)).is_some_and(|r| region_within(ssa, r, region))
}

/// The values the ops in `region` use from above it (upstream `getUsedValuesDefinedAbove`)
fn used_values_defined_above<'a, O: OutliningRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId) -> Vec<ValueId> {
    let within = |v: ValueId| match ssa.def(v) {
        Def::Result(o, _) => op_within(ssa, o, region),
        Def::Arg(b, _) => ssa.block_parent(b).is_some_and(|r| region_within(ssa, r, region)),
        Def::Forward => false,
    };
    let mut out = Vec::new();
    for b in ssa.blocks(region) {
        for o in ssa.block_ops(*b) {
            for op in ssa.preorder(o) {
                for v in ssa.operands(op) {
                    if !within(*v) && !out.contains(v) {
                        out.push(*v);
                    }
                }
            }
        }
    }
    out
}

/// A name for a new symbol of `table`: `name`, else `name_<i>` (`taken`: an op that may have it)
fn unique_symbol<'a, O: OutliningRegistry<'a>>(ssa: &SSA<'a, O>, table: OpId, name: &str, taken: Option<OpId>) -> String {
    if find_symbol(ssa, table, name).is_none_or(|o| Some(o) == taken) {
        return String::from(name);
    }
    (0..).map(|i| format!("{name}_{i}")).find(|n| find_symbol(ssa, table, n).is_none()).unwrap_or_default()
}

fn symbol_ref_leaf(a: Option<Attribute<'_>>) -> Option<String> {
    match a {
        Some(Attribute::SymbolRef(p)) => p.last().map(|s| String::from(&**s)),
        _ => None,
    }
}

fn int_constant<'a, O: OutliningRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i128> {
    let c = ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?;
    mlircontext::Const::try_from(&c.value).ok()?.as_int().map(|i| i.signed())
}

/// The sizes as a `known_*_size` attribute, where all three are constants
fn constant_dims<'a, O: OutliningRegistry<'a>>(ssa: &SSA<'a, O>, vals: &[ValueId]) -> Option<Attribute<'a>> {
    let ints = vals.iter().map(|v| int_constant(ssa, *v).filter(|i| (0..=i128::from(u32::MAX)).contains(i)).map(|i| i as u32 as i32)).collect::<Option<Vec<_>>>()?;
    (ints.len() == 3).then(|| Attribute::dense_i32(&ints))
}

/// The `k`th of the kernel's index ops (block id, thread id, grid dim, block dim, cluster id,
/// cluster dim; x, y, z each), at the end of the entry block
fn index_op<'a, O: OutliningRegistry<'a>>(ssa: &mut SSA<'a, O>, k: usize, block: mlircontext::BlockId) -> ValueId {
    let dimension = Attribute::dialect_with("gpu", format_args!("dim {}", ["x", "y", "z"][k % 3]));
    let op = match k / 3 {
        0 => ssa.create(gpu::BlockIdOp { dimension, ..Default::default() }, gpu::BlockIdOp::state(gpu::BlockIdOpParts { result: Type::Index }, Vec::new(), None)),
        1 => ssa.create(gpu::ThreadIdOp { dimension, ..Default::default() }, gpu::ThreadIdOp::state(gpu::ThreadIdOpParts { result: Type::Index }, Vec::new(), None)),
        2 => ssa.create(gpu::GridDimOp { dimension, ..Default::default() }, gpu::GridDimOp::state(gpu::GridDimOpParts { result: Type::Index }, Vec::new(), None)),
        3 => ssa.create(gpu::BlockDimOp { dimension, ..Default::default() }, gpu::BlockDimOp::state(gpu::BlockDimOpParts { result: Type::Index }, Vec::new(), None)),
        4 => ssa.create(gpu::ClusterIdOp { dimension, ..Default::default() }, gpu::ClusterIdOp::state(gpu::ClusterIdOpParts { result: Type::Index }, Vec::new(), None)),
        _ => ssa.create(gpu::ClusterDimOp { dimension, ..Default::default() }, gpu::ClusterDimOp::state(gpu::ClusterDimOpParts { result: Type::Index }, Vec::new(), None)),
    };
    ssa.insert(op, At::End(block));
    ssa.result(op, 0)
}

/// `launch`'s body as `gpu.func` `name` at the end of `block` (a kernel module's): the func and
/// the values it takes from above
fn outline_kernel<'a, O: OutliningRegistry<'a>>(ssa: &mut SSA<'a, O>, launch: OpId, name: &str, block: mlircontext::BlockId) -> (OpId, Vec<ValueId>) {
    let p = gpu::LaunchOp::parts(ssa, launch);
    let region = p.body;
    let operands = used_values_defined_above(ssa, region);
    let cluster = !p.cluster_size_x.is_empty();
    let entry = ssa.blocks(region)[0];
    let args: Vec<ValueId> = ssa.args(entry).to_vec();
    let fixed = if cluster { 18 } else { 12 };
    let workgroup = mlirformat::Registry::prop(ssa.op(launch), "workgroup_attributions").and_then(|a| mlircontext::Const::try_from(&a).ok()?.as_int()).map_or(0, |i| i.signed() as i64);
    let attributions: Vec<ValueId> = args[fixed.min(args.len())..].to_vec();
    let inputs: Vec<Type> = operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
    let function_type = Type::Function(Box::new(FunctionType { inputs: inputs.clone(), results: Vec::new() }));
    let block_sizes = [p.block_size_x, p.block_size_y, p.block_size_z];
    let grid_sizes = [p.grid_size_x, p.grid_size_y, p.grid_size_z];
    let cluster_sizes: Vec<ValueId> = [&p.cluster_size_x[..], &p.cluster_size_y, &p.cluster_size_z].concat();
    let func_op = gpu::Func {
        function_type,
        known_block_size: constant_dims(ssa, &block_sizes),
        known_grid_size: constant_dims(ssa, &grid_sizes),
        known_cluster_size: if cluster { constant_dims(ssa, &cluster_sizes) } else { None },
        workgroup_attributions: Some(Attribute::i64(workgroup)),
        kernel: true,
        ..Default::default()
    };
    let body = ssa.create_region();
    let loc = ssa.loc(launch).cloned();
    let attrs = vec![NamedAttr { name: "sym_name".into(), value: Some(Attribute::str(name)) }];
    let func = ssa.create(func_op, gpu::Func::state(gpu::FuncParts { body, __lifetime: core::marker::PhantomData }, attrs, loc));
    ssa.insert(func, At::End(block));
    let body = ssa.regions(func)[0];
    let fentry = ssa.add_block(body);
    let arg_types: Vec<Type> = inputs.iter().cloned().chain(attributions.iter().map(|a| ssa.value_type(*a).clone())).collect();
    for t in arg_types {
        ssa.add_arg(fentry, t, None);
    }
    let index: Vec<ValueId> = (0..fixed).map(|k| index_op(ssa, k, fentry)).collect();
    let fargs: Vec<ValueId> = ssa.args(fentry).to_vec();
    // the launch's body cloned, its block arguments and the values from above then replaced
    let copy = ssa.clone_op(launch, &mut Mapping::default());
    let cregion = ssa.regions(copy)[0];
    let cblocks: Vec<_> = ssa.blocks(cregion).to_vec();
    let cargs: Vec<ValueId> = ssa.args(cblocks[0]).to_vec();
    for (a, v) in cargs.iter().zip(&index) {
        ssa.replace_all_uses(*a, *v);
    }
    for (a, f) in cargs[fixed.min(cargs.len())..].iter().zip(&fargs[operands.len()..]) {
        ssa.replace_all_uses(*a, *f);
    }
    // the copy's own operands (the launch's sizes) stay: only its body's uses move
    let inside: Vec<OpId> = ssa.preorder(copy).into_iter().filter(|o| *o != copy).collect();
    for (v, f) in operands.iter().zip(&fargs) {
        ssa.replace_uses_if(*v, *f, |u| inside.contains(&u.op));
    }
    ssa.splice(cblocks[0], At::End(fentry));
    for (k, b) in cblocks[1..].iter().enumerate() {
        ssa.move_block(*b, body, k + 1);
    }
    ssa.erase(copy);
    let blocks: Vec<_> = ssa.blocks(body).to_vec();
    for b in blocks {
        let Some(t) = ssa.last_op(b) else { continue };
        if ssa.get::<gpu::TerminatorOp<'a>>(t).is_some() {
            let loc = ssa.loc(t).cloned();
            let r = ssa.create(gpu::ReturnOp::default(), gpu::ReturnOp::state(gpu::ReturnOpParts { operands: Vec::new(), operands_ty: Vec::new() }, Vec::new(), loc));
            ssa.insert(r, At::Before(t));
            ssa.erase(t);
        }
    }
    (func, operands)
}

/// `launch` replaced by a `gpu.launch_func` of `@module::@func` with `operands`
fn launch_func<'a, O: OutliningRegistry<'a>>(ssa: &mut SSA<'a, O>, launch: OpId, module: &str, func: &str, operands: &[ValueId]) {
    let p = gpu::LaunchOp::parts(ssa, launch);
    let cooperative = ssa.get::<gpu::LaunchOp<'a>>(launch).is_some_and(|l| l.cooperative);
    let kernel = Attribute::SymbolRef(vec![Str::from(String::from(module)), Str::from(String::from(func))]);
    let tys = |v: &[ValueId]| vec![p.index_ty.clone(); v.len()];
    let parts = gpu::LaunchFuncParts {
        async_dependencies: p.async_dependencies.clone(),
        grid_size_x: p.grid_size_x,
        grid_size_y: p.grid_size_y,
        grid_size_z: p.grid_size_z,
        block_size_x: p.block_size_x,
        block_size_y: p.block_size_y,
        block_size_z: p.block_size_z,
        cluster_size_x: p.cluster_size_x.clone(),
        cluster_size_y: p.cluster_size_y.clone(),
        cluster_size_z: p.cluster_size_z.clone(),
        dynamic_shared_memory_size: p.dynamic_shared_memory_size.clone(),
        kernel_operands: operands.to_vec(),
        async_object: Vec::new(),
        async_dependencies_ty: p.async_dependencies_ty.clone(),
        grid_size_x_ty: p.index_ty.clone(),
        cluster_size_x_ty: tys(&p.cluster_size_x),
        cluster_size_y_ty: tys(&p.cluster_size_y),
        cluster_size_z_ty: tys(&p.cluster_size_z),
        dynamic_shared_memory_size_ty: p.i32_ty.clone(),
        kernel_operands_ty: operands.iter().map(|v| ssa.value_type(*v).clone()).collect(),
        async_object_ty: Vec::new(),
        async_token: p.async_token.clone(),
    };
    let loc = ssa.loc(launch).cloned();
    let lf = ssa.create(gpu::LaunchFunc { kernel, cooperative }, gpu::LaunchFunc::state(parts, Vec::new(), loc));
    ssa.insert(lf, At::Before(launch));
    let pairs: Vec<(ValueId, ValueId)> = ssa.results(launch).iter().copied().zip(ssa.results(lf).iter().copied()).collect();
    for (a, b) in pairs {
        ssa.replace_all_uses(a, b);
    }
    ssa.erase(launch);
}

/// `gpu-kernel-outlining`, on a `builtin.module`: option `data-layout-str`
pub struct GpuKernelOutlining;

impl<'a, O: OutliningRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for GpuKernelOutlining {
    const NAME: &'static str = "gpu-kernel-outlining";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["data-layout-str"];

    fn run(ssa: &mut SSA<'a, O>, module: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let layout = match options.get("data-layout-str").filter(|s| !s.is_empty()) {
            None => None,
            Some(s) => {
                let text = canonical_dl_spec(s);
                Some(<Attribute<'_> as Read<'_>>::from_text(&text).map(IntoStatic::into_static).map_err(|e| mlircontext::Error(format!("{e}")))?)
            }
        };
        let Some(&top) = ssa.regions(module).first().and_then(|r| ssa.blocks(*r).first()) else { return Ok(()) };
        let mut modified = false;
        let funcs: Vec<OpId> = ssa.block_ops(top).collect();
        for f in funcs {
            if !is_symbol(ssa, f) {
                continue;
            }
            let at = ssa.next_op(f);
            let launches: Vec<OpId> = ssa.postorder(f).into_iter().filter(|o| ssa.get::<gpu::LaunchOp<'a>>(*o).is_some()).collect();
            for l in launches {
                let name = symbol_ref_leaf(mlirformat::Registry::prop(ssa.op(l), "function")).unwrap_or_else(|| {
                    let owner = ssa.ancestors(l).find(|o| is_symbol(ssa, *o));
                    format!("{}_kernel", owner.and_then(|o| sym_name(ssa, o)).unwrap_or_default())
                });
                let wanted = symbol_ref_leaf(mlirformat::Registry::prop(ssa.op(l), "module"));
                let existing = wanted.as_deref().and_then(|m| find_symbol(ssa, module, m)).filter(|o| ssa.get::<gpu::GPUModuleOp<'a>>(*o).is_some());
                let kmod = match existing {
                    Some(m) => m,
                    None => {
                        let mname = unique_symbol(ssa, module, wanted.as_deref().unwrap_or(&name), None);
                        let loc = ssa.loc(l).cloned();
                        let body_region = ssa.create_region();
                        let m = ssa.create(gpu::GPUModuleOp { sym_name: Attribute::str(&mname), ..Default::default() }, gpu::GPUModuleOp::state(gpu::GPUModuleOpParts { body_region, __lifetime: core::marker::PhantomData }, Vec::new(), loc));
                        ssa.insert(m, at.map_or(At::End(top), At::Before));
                        let r = ssa.regions(m)[0];
                        ssa.add_block(r);
                        m
                    }
                };
                if let Some(dl) = &layout {
                    let attrs = ssa.attrs_mut(kmod);
                    attrs.retain(|a| &*a.name != "dlti.dl_spec");
                    attrs.push(NamedAttr { name: "dlti.dl_spec".into(), value: Some(dl.clone()) });
                }
                let fname = unique_symbol(ssa, kmod, &name, None);
                let kblock = ssa.blocks(ssa.regions(kmod)[0])[0];
                let (func, operands) = outline_kernel(ssa, l, &fname, kblock);
                let mut work = vec![func];
                while let Some(o) = work.pop() {
                    for u in symbol_uses(ssa, o) {
                        let Some(root) = u.path.first().map(|s| String::from(&**s)) else { continue };
                        if u.path.len() > 1 && find_symbol(ssa, module, &root).is_some() {
                            let path: Vec<String> = u.path.iter().map(|s| format!("@{s}")).collect();
                            return Err(mlircontext::Error(format!("nested symbol reference '{}' cannot be resolved inside the outlined kernel module; gpu-kernel-outlining does not support cross-module symbol references inside gpu.launch bodies", path.join("::"))));
                        }
                        if find_symbol(ssa, kmod, &root).is_some() {
                            continue;
                        }
                        let Some(def) = find_symbol(ssa, module, &root).filter(|d| *d != kmod) else { continue };
                        let c = ssa.clone_op(def, &mut Mapping::default());
                        ssa.insert(c, At::End(kblock));
                        work.push(c);
                    }
                }
                let mname = sym_name(ssa, kmod).unwrap_or_default();
                launch_func(ssa, l, &mname, &fname, &operands);
                modified = true;
            }
        }
        if modified {
            let attrs = ssa.attrs_mut(module);
            attrs.retain(|a| &*a.name != "gpu.container_module");
            let at = attrs.iter().position(|a| &*a.name > "gpu.container_module").unwrap_or(attrs.len());
            attrs.insert(at, NamedAttr { name: "gpu.container_module".into(), value: None });
        }
        Ok(())
    }
}
