//! `spirv-lower-abi-attrs` (upstream `LowerABIAttributesPass`): an entry point function's
//! arguments with a `spirv.interface_var_abi` made module variables (bound to its descriptor set
//! and binding, a scalar or vector wrapped in a struct, laid out as Vulkan's) its body reads
//! through `spirv.mlir.addressof`; a graph entry point's arguments and results made variables of
//! a `spirv.ARM.GraphEntryPoint`; `spirv.entry_point_abi` made a `spirv.EntryPoint` and the
//! execution modes the target allows

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, BlockId, Contains, Error, FunctionType, NamedAttr, OpId, Type, ValueId, SSA};
use mlirformat::spirv::{self, availability, SpirvMember, SpirvType};
use moremath::Executor;

use super::_layout::decorate;
use super::_target::TargetEnv;
use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;
use crate::symbols::sym_name;

/// The ops the pass looks at or makes
pub(crate) trait AbiRegistry<'a>:
    mlirformat::Registry<'a> + Contains<spirv::FuncOp<'a>> + Contains<spirv::GraphARMOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::EntryPointOp<'a>> + Contains<spirv::ExecutionModeOp<'a>> + Contains<spirv::GraphEntryPointARMOp<'a>>
{
}

impl<'a, O> AbiRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<spirv::FuncOp<'a>> + Contains<spirv::GraphARMOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::EntryPointOp<'a>> + Contains<spirv::ExecutionModeOp<'a>> + Contains<spirv::GraphEntryPointARMOp<'a>>
{
}

/// A `#spirv.interface_var_abi<(set, binding)[, storage class]>`
struct InterfaceVarAbi {
    set: i64,
    binding: i64,
    storage: Option<String>,
}

impl InterfaceVarAbi {
    fn of(a: &Attribute<'_>) -> Option<Self> {
        let Attribute::Extended { ext, .. } = a else { return None };
        if ext.name != "spirv.interface_var_abi" {
            return None;
        }
        let body = ext.inner()?;
        let (pair, rest) = body.trim().strip_prefix('(')?.split_once(')')?;
        let (set, binding) = pair.split_once(',')?;
        let storage = rest.trim().strip_prefix(',').map(|s| String::from(s.trim())).filter(|s| !s.is_empty());
        Some(Self { set: set.trim().parse().ok()?, binding: binding.trim().parse().ok()?, storage })
    }
}

/// The fields of a `#spirv.entry_point_abi<..>`
#[derive(Default)]
struct EntryPointAbi {
    workgroup_size: Option<String>,
    subgroup_size: Option<String>,
    target_width: Option<String>,
}

impl EntryPointAbi {
    fn of(a: &Attribute<'_>) -> Option<Self> {
        let Attribute::Extended { ext, .. } = a else { return None };
        if ext.name != "spirv.entry_point_abi" {
            return None;
        }
        let body = ext.inner().unwrap_or("");
        let mut out = Self::default();
        let mut depth = 0;
        let mut start = 0;
        let mut fields = Vec::new();
        for (i, c) in body.char_indices() {
            match c {
                '[' | '(' | '<' => depth += 1,
                ']' | ')' | '>' => depth -= 1,
                ',' if depth == 0 => {
                    fields.push(&body[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        fields.push(&body[start..]);
        for f in fields {
            let Some((k, v)) = f.split_once('=') else { continue };
            let v = Some(String::from(v.trim()));
            match k.trim() {
                "workgroup_size" => out.workgroup_size = v,
                "subgroup_size" => out.subgroup_size = v,
                "target_width" => out.target_width = v,
                _ => {}
            }
        }
        Some(out)
    }

    fn attr(&self) -> Option<Attribute<'static>> {
        let fields: Vec<String> = [("workgroup_size", &self.workgroup_size), ("subgroup_size", &self.subgroup_size), ("target_width", &self.target_width)].iter().filter_map(|(k, v)| v.as_ref().map(|v| format!("{k} = {v}"))).collect();
        (!fields.is_empty()).then(|| Attribute::dialect("spirv.entry_point_abi", &format!("<{}>", fields.join(", "))))
    }
}

/// A discardable attribute of `op`
fn discardable<'a, O: AbiRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    ssa.attrs(op).iter().find(|a| &*a.name == name).and_then(|a| a.value.clone())
}

/// Attribute `name` of dictionary `i` of an `arg_attrs` / `res_attrs` array
fn dict_attr<'a>(dicts: Option<&Attribute<'a>>, i: usize, name: &str) -> Option<Attribute<'a>> {
    let Some(Attribute::Array(ds)) = dicts else { return None };
    let Some(Attribute::Dict(d)) = ds.get(i) else { return None };
    d.iter().find(|a| &*a.name == name).and_then(|a| a.value.clone())
}

/// `dicts` without attribute `name` (none at all where every dictionary is then empty)
fn without<'a>(dicts: Option<&Attribute<'a>>, name: &str) -> Option<Attribute<'a>> {
    let Some(Attribute::Array(ds)) = dicts else { return dicts.cloned() };
    let out: Vec<Attribute<'a>> = ds
        .iter()
        .map(|d| match d {
            Attribute::Dict(xs) => Attribute::Dict(xs.iter().filter(|a| &*a.name != name).cloned().collect()),
            x => x.clone(),
        })
        .collect();
    (!out.iter().all(|d| matches!(d, Attribute::Dict(xs) if xs.is_empty()))).then_some(Attribute::Array(out))
}

fn function_type<'a>(a: &Attribute<'a>) -> Option<FunctionType<'a>> {
    match a {
        Attribute::Type(Type::Function(f)) => Some((**f).clone()),
        _ => None,
    }
}

fn scalar_or_vector(t: &Type<'_>) -> bool {
    TargetEnv::is_scalar(t) || TargetEnv::is_valid_vector(t)
}

/// A `spirv.GlobalVariable` `name` of `ty` bound to `abi`'s set and binding, before the
/// insertion point
fn global<'a, O: AbiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, name: &str, ty: Type<'a>, abi: &InterfaceVarAbi) {
    let var = spirv::GlobalVariableOp {
        type_: Attribute::Type(ty),
        sym_name: Attribute::str(name),
        descriptor_set: Some(Attribute::integer(i128::from(abi.set), Type::int(32))),
        binding: Some(Attribute::integer(i128::from(abi.binding), Type::int(32))),
        ..Default::default()
    };
    rw.create(var, spirv::GlobalVariableOp::state(spirv::GlobalVariableOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
}

/// upstream's `createGlobalVarForEntryPointArgument`: the variable's type
fn entry_arg_var_type<'a>(arg: &Type<'a>, abi: &InterfaceVarAbi) -> Option<Type<'a>> {
    let ptr = if scalar_or_vector(arg) {
        let st = SpirvType::Struct { name: None, members: Some(vec![SpirvMember { ty: arg.clone(), offset: None, decorations: Vec::new() }]), decorations: Vec::new() };
        SpirvType::ptr(st.into(), abi.storage.as_deref()?)
    } else {
        arg.clone()
    };
    let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(&ptr) else { return None };
    if matches!(SpirvType::try_from(&*pointee), Ok(SpirvType::SampledImage(_))) {
        return Some(ptr);
    }
    if !matches!(SpirvType::try_from(&*pointee), Ok(SpirvType::Struct { .. })) {
        return None;
    }
    let (decorated, _, _) = decorate(&pointee)?;
    Some(SpirvType::ptr(decorated, &storage))
}

/// upstream's `ProcessInterfaceVarABI`: the arguments of entry point function `func` made module
/// variables; whether it did
fn process_func<'a, O: AbiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, func: OpId, index_ty: &Type<'a>) -> bool {
    let ssa = rw.ssa();
    if discardable(ssa, func, "spirv.entry_point_abi").is_none() {
        return false;
    }
    let Some(f) = ssa.get::<spirv::FuncOp<'a>>(func).cloned() else { return false };
    let Some(fty) = function_type(&f.function_type) else { return false };
    let Some(name) = sym_name(ssa, func) else { return false };
    let mut abis = Vec::new();
    for i in 0..fty.inputs.len() {
        let Some(abi) = dict_attr(f.arg_attrs.as_ref(), i, "spirv.interface_var_abi").as_ref().and_then(InterfaceVarAbi::of) else { return false };
        abis.push(abi);
    }
    let Some(&region) = ssa.regions(func).first() else { return false };
    let Some(&entry) = ssa.blocks(region).first() else { return false };
    let mut vars = Vec::new();
    for (i, (t, abi)) in fty.inputs.iter().zip(&abis).enumerate() {
        let Some(vt) = entry_arg_var_type(t, abi) else { return false };
        vars.push((format!("{name}_arg_{i}"), vt));
    }
    rw.set_before(func);
    for ((n, vt), abi) in vars.iter().zip(&abis) {
        global(rw, n, vt.clone(), abi);
    }
    rw.set_start(entry);
    let args: Vec<ValueId> = rw.ssa().args(entry).to_vec();
    let mut replacements = Vec::new();
    for ((n, vt), t) in vars.iter().zip(&fty.inputs) {
        let addr = spirv::AddressOfOp { variable: Attribute::SymbolRef(vec![n.clone().into()]) };
        let mut v = rw.put(addr, spirv::AddressOfOp::state(spirv::AddressOfOpParts { pointer: vt.clone() }, Vec::new(), None));
        if scalar_or_vector(t) {
            let zero = rw.put(spirv::ConstantOp { value: Attribute::integer(0, index_ty.clone()) }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: index_ty.clone() }, Vec::new(), None));
            let Ok(SpirvType::Ptr { storage, .. }) = SpirvType::try_from(vt) else { return false };
            let component_ptr = SpirvType::ptr(t.clone(), &storage);
            let parts = spirv::AccessChainOpParts { base_ptr: v, indices: vec![zero], base_ptr_ty: vt.clone(), indices_ty: vec![index_ty.clone()], component_ptr: component_ptr.clone() };
            let ptr = rw.put(spirv::AccessChainOp::default(), spirv::AccessChainOp::state(parts, Vec::new(), None));
            v = rw.put(spirv::LoadOp::default(), spirv::LoadOp::state(spirv::LoadOpParts { ptr, ptr_ty: component_ptr, value: t.clone() }, Vec::new(), None));
        } else if vt != t {
            // the source materialization: a bitcast of the pointer
            v = rw.put(spirv::BitcastOp::default(), spirv::BitcastOp::state(spirv::BitcastOpParts { operand: v, operand_ty: vt.clone(), result: t.clone() }, Vec::new(), None));
        }
        replacements.push(v);
    }
    for (a, v) in args.iter().zip(&replacements) {
        rw.replace_all_uses(*a, *v);
    }
    remove_args(rw, entry, args.len());
    let ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs: Vec::new(), results: Vec::new() }));
    rw.modify(func, |s| {
        if let Some(op) = s.get_mut::<spirv::FuncOp<'a>>(func) {
            op.function_type = Attribute::Type(ty);
            op.arg_attrs = None;
        }
    });
    true
}

fn remove_args<'a, O: AbiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, block: BlockId, n: usize) {
    for i in (0..n).rev() {
        rw.erase_arg(block, i);
    }
}

/// upstream's `ProcessGraphInterfaceVarABI`: a graph entry point's arguments and results made
/// variables of a `spirv.ARM.GraphEntryPoint`; whether it did
fn process_graph<'a, O: AbiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, graph: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(g) = ssa.get::<spirv::GraphARMOp<'a>>(graph).cloned() else { return false };
    if !matches!(g.entry_point, Some(Attribute::Bool(true) | Attribute::Unit)) {
        return false;
    }
    let Some(fty) = function_type(&g.function_type) else { return false };
    let Some(name) = sym_name(ssa, graph) else { return false };
    let mut vars = Vec::new();
    for (i, t) in fty.inputs.iter().enumerate() {
        let Some(abi) = dict_attr(g.arg_attrs.as_ref(), i, "spirv.interface_var_abi").as_ref().and_then(InterfaceVarAbi::of) else { return false };
        vars.push((format!("{name}_arg_{i}"), t.clone(), abi));
    }
    for (i, t) in fty.results.iter().enumerate() {
        let Some(abi) = dict_attr(g.res_attrs.as_ref(), i, "spirv.interface_var_abi").as_ref().and_then(InterfaceVarAbi::of) else { return false };
        vars.push((format!("{name}_res_{i}"), t.clone(), abi));
    }
    rw.set_before(graph);
    let mut interface = Vec::new();
    for (n, t, abi) in &vars {
        let ptr = SpirvType::ptr(t.clone(), abi.storage.as_deref().unwrap_or("UniformConstant"));
        global(rw, n, ptr, abi);
        interface.push(Attribute::SymbolRef(vec![n.clone().into()]));
    }
    rw.modify(graph, |s| {
        if let Some(op) = s.get_mut::<spirv::GraphARMOp<'a>>(graph) {
            op.arg_attrs = without(op.arg_attrs.as_ref(), "spirv.interface_var_abi");
            op.res_attrs = without(op.res_attrs.as_ref(), "spirv.interface_var_abi");
        }
    });
    let ep = spirv::GraphEntryPointARMOp { fn_: Attribute::SymbolRef(vec![name.into()]), interface: Attribute::Array(interface) };
    rw.create(ep, spirv::GraphEntryPointARMOp::state(spirv::GraphEntryPointARMOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
    true
}

/// Whether the target allows execution mode `mode` (the capabilities it needs)
fn allows_mode(env: &TargetEnv, mode: &str) -> bool {
    let Some(a) = availability("ExecutionMode", mode) else { return true };
    a.capabilities.iter().all(|ors| ors.iter().any(|c| env.allows_cap(c)))
}

/// upstream's `lowerEntryPointABIAttr`
fn lower_entry_point<'a, O: AbiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, body: BlockId, func: OpId, env: &TargetEnv) -> Result<(), Error> {
    let ssa = rw.ssa();
    let Some(abi) = discardable(ssa, func, "spirv.entry_point_abi").as_ref().and_then(EntryPointAbi::of) else { return Ok(()) };
    let Some(name) = sym_name(ssa, func) else { return Ok(()) };
    // the module variables it addresses: those of Input / Output, all of them from SPIR-V 1.4
    let mut interface: Vec<String> = Vec::new();
    for o in ssa.preorder(func) {
        let Some(a) = ssa.get::<spirv::AddressOfOp<'a>>(o) else { continue };
        let Attribute::SymbolRef(path) = &a.variable else { continue };
        let Some(var_name) = path.last().map(|s| String::from(&**s)) else { continue };
        let var = ssa.block_ops(body).find(|v| ssa.get::<spirv::GlobalVariableOp<'a>>(*v).is_some() && sym_name(ssa, *v).as_deref() == Some(&*var_name));
        let Some(var) = var else { continue };
        let storage = match ssa.get::<spirv::GlobalVariableOp<'a>>(var).map(|g| g.type_.clone()) {
            Some(Attribute::Type(t)) => match SpirvType::try_from(&t) {
                Ok(SpirvType::Ptr { storage, .. }) => storage,
                _ => String::new(),
            },
            _ => String::new(),
        };
        if (env.version >= 4 || storage == "Input" || storage == "Output") && !interface.contains(&var_name) {
            interface.push(var_name);
        }
    }
    let model = env.given_caps.iter().find_map(|c| match &**c {
        "Kernel" => Some("Kernel"),
        "Shader" => Some("GLCompute"),
        _ => None,
    });
    let Some(model) = model else {
        return Err(Error(String::from("lower entry point failure: could not select execution model based on 'spirv.target_env'")));
    };
    rw.set_end(body);
    let fn_ = || Attribute::SymbolRef(vec![name.clone().into()]);
    let ep = spirv::EntryPointOp { execution_model: Attribute::dialect("spirv.execution_model", &format!("<{model}>")), fn_: fn_(), interface: Attribute::Array(interface.into_iter().map(|n| Attribute::SymbolRef(vec![n.into()])).collect()) };
    rw.create(ep, spirv::EntryPointOp::state(spirv::EntryPointOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
    let mut left = EntryPointAbi { ..Default::default() };
    let mode = |rw: &mut Rewriter<'_, 'a, O>, m: &str, values: Vec<i64>| {
        let values = Attribute::Array(values.into_iter().map(|v| Attribute::integer(i128::from(v), Type::int(32))).collect());
        let op = spirv::ExecutionModeOp { fn_: fn_(), execution_mode: Attribute::dialect("spirv.execution_mode", &format!("<{m}>")), values };
        rw.create(op, spirv::ExecutionModeOp::state(spirv::ExecutionModeOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
    };
    let ints = |s: &str| -> Vec<i64> { s.trim_matches(|c| c == '[' || c == ']').split(',').filter_map(|x| x.trim().parse().ok()).collect() };
    if let Some(w) = &abi.workgroup_size {
        if allows_mode(env, "LocalSize") {
            mode(rw, "LocalSize", ints(w));
        } else {
            left.workgroup_size = Some(w.clone());
        }
    }
    if let Some(s) = &abi.subgroup_size {
        if allows_mode(env, "SubgroupSize") {
            mode(rw, "SubgroupSize", ints(s));
        } else {
            left.subgroup_size = Some(s.clone());
        }
    }
    if let Some(t) = &abi.target_width {
        if allows_mode(env, "SignedZeroInfNanPreserve") {
            mode(rw, "SignedZeroInfNanPreserve", ints(t));
        } else {
            left.target_width = Some(t.clone());
        }
    }
    let rest = left.attr();
    rw.modify(func, |s| {
        let mut attrs: Vec<NamedAttr<'a>> = s.attrs(func).iter().filter(|a| &*a.name != "spirv.entry_point_abi").cloned().collect();
        if let Some(r) = rest {
            attrs.push(NamedAttr { name: "spirv.entry_point_abi".into(), value: Some(r) });
        }
        *s.attrs_mut(func) = attrs;
    });
    Ok(())
}

/// `spirv-lower-abi-attrs`, on a `spirv.module`
pub struct SpirvLowerAbiAttrs;

impl<'a, O: AbiRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for SpirvLowerAbiAttrs {
    const NAME: &'static str = "spirv-lower-abi-attrs";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let Some(env) = TargetEnv::find(ssa, op) else {
            return Err(Error(String::from("'spirv.module' op missing SPIR-V target env attribute")));
        };
        let index_ty = Type::int(32);
        let Some(&region) = ssa.regions(op).first() else { return Ok(()) };
        let Some(&body) = ssa.blocks(region).first() else { return Ok(()) };
        let funcs: Vec<OpId> = ssa.preorder(op).filter(|o| ssa.is::<spirv::FuncOp<'a>>(*o)).collect();
        let graphs: Vec<OpId> = ssa.preorder(op).filter(|o| ssa.is::<spirv::GraphARMOp<'a>>(*o)).collect();
        let mut rw = Rewriter::new(ssa);
        for f in &funcs {
            // a function whose arguments keep an interface_var_abi stays illegal
            let ssa = rw.ssa();
            let has_abi = ssa.get::<spirv::FuncOp<'a>>(*f).is_some_and(|x| matches!(&x.arg_attrs, Some(Attribute::Array(ds)) if ds.iter().any(|d| matches!(d, Attribute::Dict(xs) if xs.iter().any(|a| &*a.name == "spirv.interface_var_abi")))));
            if has_abi && !process_func(&mut rw, *f, &index_ty) {
                return Err(Error(String::from("failed to legalize operation 'spirv.func'")));
            }
        }
        for g in &graphs {
            process_graph(&mut rw, *g);
        }
        let entries: Vec<OpId> = funcs.iter().copied().filter(|f| discardable(rw.ssa(), *f, "spirv.entry_point_abi").is_some()).collect();
        for f in entries {
            lower_entry_point(&mut rw, body, f, &env)?;
        }
        Ok(())
    }
}
