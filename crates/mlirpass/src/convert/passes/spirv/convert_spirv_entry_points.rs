use alloc::boxed::Box;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use mlirformat::cf;

use mlirformat::spirv_types::SpirvType;
use mlirformat::{Attribute, Error, Extended, FunctionType, NamedAttr, Type};

use crate::{Attrs, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mapping, Mode, OpId, Quiet, Rewriter, SpirvToArith, ValueId, pass};
use mlirformat::{func, spirv};
use mlirformat::gpu;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Input,
    Output,
    Resource,
}

#[derive(Clone)]
struct Var<'a> {
    ty: Type<'a>,
    ptr: Type<'a>,
    class: Class,
    storage: String,
    location: Option<i64>,
    position: bool,
    set: i64,
    binding: i64,
}

impl<'a> Var<'a> {
    fn of(body: &Body<'a>, g: OpId) -> Result<(String, Var<'a>), Error> {
        let name = body[g].get_str("sym_name").ok_or_else(|| Error("spirv.GlobalVariable without a name".into()))?.to_owned();
        let Some(Attribute::Type(t)) = body[g].get("type") else { return Err(Error(format!("@{name}: no type"))) };
        let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(&t) else { return Err(Error(format!("@{name}: not a pointer"))) };
        let a = body[g].all_attrs();
        let a = Attrs(&a);
        let class = match &*storage {
            "Input" => Class::Input,
            "Output" => Class::Output,
            _ => Class::Resource,
        };
        let position = matches!(a.get("built_in"), Some(Attribute::Str { lit, .. }) if lit == "Position");
        let var = Var { ty: (*pointee).clone(), ptr: t.clone(), class, storage: storage.to_string(), location: a.int("location")?, position, set: a.int("descriptor_set")?.unwrap_or(0), binding: a.int("binding")?.unwrap_or(0) };
        Ok((name, var))
    }

    fn abi(&self) -> Attribute<'a> {
        Attribute::Extended { ext: Box::new(Extended { name: String::from("spirv.interface_var_abi").into(), body: Some(format!("<({}, {}), {}>", self.set, self.binding, self.storage).into()), params: Vec::new() }), ty: None }
    }
}

struct Entry<'r, 'b, 'a> {
    rw: &'b mut Rewriter<'r, 'a>,
    vars: &'b BTreeMap<String, Var<'a>>,
}

impl<'a> Entry<'_, '_, 'a> {
    fn func(&mut self, f: OpId, model: Attribute<'a>, interface: &[String], before: OpId) -> Result<OpId, Error> {
        let var = |n: &String| self.vars.get(n).cloned().map(|v| (n.clone(), v)).ok_or_else(|| Error(format!("no variable @{n}")));
        let vars = interface.iter().map(var).collect::<Result<Vec<_>, _>>()?;
        let (mut inputs, mut outputs): (Vec<_>, Vec<_>) = vars.into_iter().filter(|(_, v)| v.class != Class::Resource).partition(|(_, v)| v.class == Class::Input);
        inputs.sort_by_key(|(_, v)| v.location);
        outputs.sort_by_key(|(_, v)| (!v.position, v.location));
        let from = self.rw.body.top_block(f);
        let mut all = Vec::new();
        self.rw.body.walk(f, &mut |o| all.push(o));
        all.retain(|&o| o != f);
        let mut used: Vec<(String, Var<'a>)> = Vec::new();
        let mut named: BTreeMap<ValueId, String> = BTreeMap::new();
        for &op in &all {
            if self.rw.body[op].is::<spirv::AddressOfOp>() {
                let a = self.rw.body[op].all_attrs();
                let n = Attrs(&a).symbol("variable")?.to_owned();
                let (n, v) = var(&n)?;
                named.insert(self.rw.body[op].results[0], n.clone());
                if v.class == Class::Resource && used.iter().all(|(u, _)| *u != n) {
                    used.push((n, v));
                }
            }
        }
        let output = |n: &str| outputs.iter().any(|(o, _)| o == n);
        let mut local: BTreeSet<String> = BTreeSet::new();
        for &op in &all {
            let o = &self.rw.body[op];
            let Some(n) = o.operands().first().and_then(|p| named.get(p)) else { continue };
            let nested = o.parent != Some(from);
            if output(n) && ((o.is::<spirv::StoreOp>() && nested) || o.is::<spirv::LoadOp>()) {
                local.insert(n.clone());
            }
        }
        used.sort_by_key(|(_, v)| (v.storage == "PushConstant", v.set, v.binding));
        let mut args: Vec<Type<'a>> = inputs.iter().map(|(_, v)| v.ty.clone()).collect();
        args.extend(used.iter().map(|(_, v)| v.ptr.clone()));
        let fty = FunctionType { inputs: args.clone(), results: outputs.iter().map(|(_, v)| v.ty.clone()).collect() };
        let name = self.rw.body[f].get("sym_name").ok_or_else(|| Error("spirv.func without a name".into()))?;
        let Attribute::Str { lit: name, .. } = name else { return Err(Error("spirv.func name is not a string".into())) };
        let arg_attrs = (!used.is_empty()).then(|| {
            let dict = |a: Option<Attribute<'a>>| Attribute::Dict(a.into_iter().map(|v| NamedAttr { name: String::from("spirv.interface_var_abi").into(), value: Some(v) }).collect());
            Attribute::Array(inputs.iter().map(|_| dict(None)).chain(used.iter().map(|(_, v)| dict(Some(v.abi())))).collect())
        });
        self.rw.set_before(before);
        let body = self.rw.new_region();
        let func = func::FuncOp { sym_name: String::from(&*name), function_type: Type::Function(Box::new(fty)), arg_attrs, body, ..Default::default() };
        let new = self.rw.emit_with(Box::new(func), |b, new| {
            b[new].set("spirv.execution_model", model);
            let region = b.add_region(new);
            b.add_block(region, &args.iter().map(|t| (t.clone(), None)).collect::<Vec<_>>());
        });
        let block = self.rw.body.top_block(new);
        let region = self.rw.body[f].regions()[0];
        let into = self.rw.body[new].regions()[0];
        self.rw.inline_block_before(from, block, None, &[]);
        self.rw.inline_region_before(region, into, None);

        let first = self.rw.body.block_ops(block).first().copied();
        let mut locals: BTreeMap<String, ValueId> = BTreeMap::new();
        for n in &local {
            let (_, v) = var(n)?;
            match first {
                Some(at) => self.rw.set_before(at),
                None => self.rw.set_end(block),
            }
            let p = self.rw.emit(spirv::VariableOp::new(alloc::vec![], Attribute::dialect("spirv.storage_class", "<Function>"), alloc::vec![], SpirvType::ptr(v.ty.clone(), "Function")));
            locals.insert(n.clone(), self.rw.body[p].results[0]);
        }
        let mut ptrs: BTreeMap<ValueId, String> = BTreeMap::new();
        let mut stored: BTreeMap<String, ValueId> = BTreeMap::new();
        for op in all {
            if self.rw.body[op].is::<spirv::AddressOfOp>() {
                    let a = self.rw.body[op].all_attrs();
                    let v = Attrs(&a).symbol("variable")?.to_owned();
                    let r = self.rw.body[op].results[0];
                    if let Some(k) = used.iter().position(|(n, _)| *n == v) {
                        let arg = self.rw.body[block].args[inputs.len() + k];
                        self.rw.replace_all_uses(r, arg);
                    } else if let Some(&p) = locals.get(&v) {
                        self.rw.replace_all_uses(r, p);
                    } else {
                        ptrs.insert(r, v);
                    }
                    self.rw.erase_op(op);
                } else if self.rw.body[op].is::<spirv::LoadOp>() {
                    let Some(v) = ptrs.get(&self.rw.body[op].operands()[0]) else { continue };
                    let i = inputs.iter().position(|(n, _)| n == v).ok_or_else(|| Error(format!("spirv.Load of @{v}: not an input")))?;
                    let (arg, r) = (self.rw.body[block].args[i], self.rw.body[op].results[0]);
                    self.rw.replace_all_uses(r, arg);
                    self.rw.erase_op(op);
                } else if self.rw.body[op].is::<spirv::StoreOp>() {
                    let Some(v) = ptrs.get(&self.rw.body[op].operands()[0]) else { continue };
                    stored.insert(v.clone(), self.rw.body[op].operands()[1]);
                    self.rw.erase_op(op);
                } else if self.rw.body[op].is::<spirv::ReturnOp>() {
                    self.rw.set_before(op);
                    let mut values = Vec::new();
                    for (n, v) in &outputs {
                        values.push(match (locals.get(n), stored.get(n)) {
                            (Some(&p), _) => {
                                let l = self.rw.emit(spirv::LoadOp::new(p, None, None, self.rw.body[p].ty.clone(), v.ty.clone()));
                                self.rw.body[l].results[0]
                            }
                            (None, Some(&s)) => s,
                            (None, None) => return Err(Error(format!("output @{n} never stored"))),
                        });
                    }
                    { let o_: &[ValueId] = &values; self.rw.emit(func::Return { operands: o_[0..].to_vec(), types: self.rw.body.types(&o_[0..]), ..Default::default() }) };
                    self.rw.erase_op(op);
                } else {}
        }
        Ok(new)
    }
}

/// A module's function calls, inlined before its entry points are taken apart (a callee may read or write the
/// entry point's variables). The module's control flow is plain blocks by then (convert-spirv-cf-to-cf), so a callee
/// is its blocks: the caller's block splits at the call, the callee's blocks go in between, each return branches to
/// the rest of the caller with the returned value.
struct Calls;

impl Calls {
    /// More rounds than this is a recursive call (GLSL has none)
    const DEPTH: usize = 64;

    fn inline(rw: &mut Rewriter<'_, '_>, module: OpId) -> Result<(), Error> {
        for _ in 0..Calls::DEPTH {
            let mut calls = Vec::new();
            rw.body.walk(module, &mut |o| {
                if rw.body[o].is::<spirv::FunctionCallOp>() {
                    calls.push(o);
                }
            });
            if calls.is_empty() {
                return Ok(());
            }
            for call in calls {
                Calls::one(rw, module, call)?;
            }
        }
        Err(Error("inlining the shader's calls does not end (a recursive call?)".into()))
    }

    fn one(rw: &mut Rewriter<'_, '_>, module: OpId, call: OpId) -> Result<(), Error> {
        let name = match rw.body[call].typed::<spirv::FunctionCallOp>().map(|c| &c.callee) {
            Some(Attribute::SymbolRef(p)) if p.len() == 1 => p[0].trim_matches('"').to_owned(),
            _ => return Err(Error("spirv.FunctionCall without a callee".into())),
        };
        let top = rw.body.top_block(module);
        let callee = rw.body.ops(top).find(|f| rw.body[*f].is::<spirv::FuncOp>() && rw.body[*f].get_str("sym_name").as_ref() == Some(&name)).ok_or_else(|| Error(format!("no spirv.func @{name}")))?;
        let from = rw.body[callee].regions().first().copied().ok_or_else(|| Error(format!("@{name}: no body")))?;
        let entry = *rw.body[from].blocks.first().ok_or_else(|| Error(format!("@{name}: no block")))?;
        let block = rw.body[call].parent.ok_or_else(|| Error("a detached call".into()))?;
        let region = rw.body[block].parent.ok_or_else(|| Error("a detached block".into()))?;
        let mut map = Mapping::default();
        for (a, v) in rw.body[entry].args.clone().into_iter().zip(rw.body[call].operands()) {
            map.map(a, v);
        }
        let rest = rw.split_block(block, call);
        for r in rw.body[call].results.clone() {
            let ty = rw.body[r].ty.clone();
            let a = rw.body.add_arg(rest, ty);
            rw.replace_all_uses(r, a);
        }
        let made = rw.body.clone_region_into(from, region, Some(rest), &mut map);
        for &b in &made {
            let Some(t) = rw.body.last_op(b) else { continue };
            let back = if let Some(r) = rw.body[t].typed::<spirv::ReturnValueOp>() {
                alloc::vec![r.value]
            } else if rw.body[t].is::<spirv::ReturnOp>() {
                Vec::new()
            } else {
                continue;
            };
            rw.set_before(t);
            let tys = rw.body.types(&back);
            rw.emit(cf::Br { dest: rest, dest_operands: back, dest_types: tys, ..Default::default() });
            rw.erase_op(t);
        }
        rw.set_end(block);
        rw.emit(cf::Br { dest: made[0], ..Default::default() });
        rw.erase_op(call);
        Ok(())
    }
}

#[pass("convert-spirv-entry-points", on = "builtin.module")]
pub fn convert_spirv_entry_points<'a>(body: &mut Body<'a>, op: OpId, exec: &crate::Exec<'_>) -> Result<(), Error> {
    let mut modules = Vec::new();
    body.walk(op, &mut |m| {
        if body[m].is::<spirv::ModuleOp>() && body.parent_op(m).is_some_and(|p| body[p].is::<gpu::GPUModuleOp>()) {
            modules.push(m);
        }
    });
    let mut funcs = Vec::new();
    let mut quiet = Quiet;
    let mut rw = Rewriter::new(body, &mut quiet);
    for m in modules {
        crate::Run::run(&crate::ConvertSpirvCfToCf, rw.body, m, exec)?;
        Calls::inline(&mut rw, m)?;
        let inner = rw.body.top_block(m);
        let ops = rw.body.block_ops(inner);
        let vars: BTreeMap<String, Var<'a>> = ops.iter().filter(|g| rw.body[**g].is::<spirv::GlobalVariableOp>()).map(|g| Var::of(rw.body, *g)).collect::<Result<_, _>>()?;
        let entries: Vec<OpId> = ops.iter().copied().filter(|e| rw.body[*e].is::<spirv::EntryPointOp>()).collect();
        for e in entries {
            let a = rw.body[e].all_attrs();
            let a = Attrs(&a);
            let model = a.get("execution_model").cloned().ok_or_else(|| Error("entry point without an execution model".into()))?;
            let name = a.symbol("fn")?;
            let f = ops.iter().copied().find(|f| rw.body[*f].is::<spirv::FuncOp>() && rw.body[*f].get_str("sym_name").as_deref() == Some(name));
            let f = f.ok_or_else(|| Error(format!("entry point: no spirv.func @{name}")))?;
            let interface: Vec<String> = a.array("interface")?.iter().map(|i| Attrs::as_symbol(i).map(str::to_owned)).collect::<Result<_, _>>()?;
            funcs.push(Entry { rw: &mut rw, vars: &vars }.func(f, model, &interface, m)?);
        }
        rw.erase_op(m);
    }
    let mut patterns = ConversionPatterns::default();
    SpirvToArith::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.legal_dialect("arith").legal_dialect("math").legal_dialect("vector").legal_dialect("func").legal_dialect("spirv").legal_dialect("cf");
    for o in SpirvToArith::roots() {
        target.illegal_op(o);
    }
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &funcs, Mode::Partial)
}
