//! LLVM IR as the llvm dialect (MLIR's `ModuleImport`), written as MLIR text: phis become block
//! arguments, constants are materialized where they are used (`llvm.mlir.constant`, `addressof`,
//! `zero`, `undef`, `poison`, aggregates through `insertvalue`), intrinsics are
//! `llvm.call_intrinsic`; `llvm.dbg.*` calls and metadata are dropped.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

use mlirformat::Error;

use super::parse::{CExpr, Function, Global, Kind, Module, ParamAttrs, TVal, Ty, Val};
use super::{mlir_str, mlir_symbol};

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm ir import: {}", msg.into())))
}

pub fn import(m: &Module) -> Result<String, Error> {
    let types: BTreeMap<String, Option<Ty>> = m.types.iter().cloned().collect();
    let cx = Cx { types: &types };
    let mut out = String::from("module");
    let mut attrs = Vec::new();
    if let Some(dl) = &m.datalayout {
        attrs.push(format!("llvm.data_layout = {}", mlir_str(dl.as_bytes())));
    }
    if let Some(t) = &m.triple {
        attrs.push(format!("llvm.target_triple = {}", mlir_str(t.as_bytes())));
    }
    if !attrs.is_empty() {
        let _ = write!(out, " attributes {{{}}}", attrs.join(", "));
    }
    out.push_str(" {\n");
    for g in &m.globals {
        cx.global(g, &mut out)?;
    }
    for f in &m.functions {
        cx.function(f, &mut out).map_err(|e| Error(format!("{} (in @{})", e.0, f.name)))?;
    }
    out.push_str("}\n");
    Ok(out)
}

struct Cx<'t> {
    types: &'t BTreeMap<String, Option<Ty>>,
}

/// A function's (or a global initializer's) values: LLVM names to MLIR ones, and fresh names.
struct Names {
    values: BTreeMap<String, String>,
    blocks: BTreeMap<String, String>,
    next: usize,
}

impl Names {
    fn fresh(&mut self) -> String {
        self.next += 1;
        format!("%v{}", self.next)
    }
}

impl Cx<'_> {
    /// A type in the llvm dialect's syntax.
    fn ty(&self, t: &Ty) -> Result<String, Error> {
        self.ty_in(t, &mut Vec::new())
    }

    fn ty_in(&self, t: &Ty, open: &mut Vec<String>) -> Result<String, Error> {
        Ok(match t {
            Ty::Void => "!llvm.void".into(),
            Ty::Int(n) => format!("i{n}"),
            Ty::Half => "f16".into(),
            Ty::BFloat => "bf16".into(),
            Ty::Float => "f32".into(),
            Ty::Double => "f64".into(),
            Ty::Fp80 => "f80".into(),
            Ty::Fp128 => "f128".into(),
            Ty::Ptr(0) => "!llvm.ptr".into(),
            Ty::Ptr(n) => format!("!llvm.ptr<{n}>"),
            Ty::Token => "!llvm.token".into(),
            Ty::Metadata => "!llvm.metadata".into(),
            Ty::Label => "!llvm.label".into(),
            Ty::Array(n, e) => format!("!llvm.array<{n} x {}>", self.ty_in(e, open)?),
            Ty::Vector { n, scalable, elem } => {
                let e = self.ty_in(elem, open)?;
                let builtin = matches!(**elem, Ty::Int(_) | Ty::Half | Ty::BFloat | Ty::Float | Ty::Double | Ty::Fp80 | Ty::Fp128);
                match (builtin, scalable) {
                    (true, false) => format!("vector<{n}x{e}>"),
                    (true, true) => format!("vector<[{n}]x{e}>"),
                    (false, false) => format!("!llvm.vec<{n} x {e}>"),
                    (false, true) => format!("!llvm.vec<? x {n} x {e}>"),
                }
            }
            Ty::Struct { packed, fields } => {
                let f: Result<Vec<String>, Error> = fields.iter().map(|t| self.ty_in(t, open)).collect();
                format!("!llvm.struct<{}({})>", if *packed { "packed " } else { "" }, f?.join(", "))
            }
            Ty::Named(n) => {
                let q = mlir_str(n.as_bytes());
                if open.contains(n) {
                    return Ok(format!("!llvm.struct<{q}>"));
                }
                match self.types.get(n) {
                    None => return err(format!("no type %{n}")),
                    Some(None) => format!("!llvm.struct<{q}, opaque>"),
                    Some(Some(Ty::Struct { packed, fields })) => {
                        open.push(n.clone());
                        let f: Result<Vec<String>, Error> = fields.iter().map(|t| self.ty_in(t, open)).collect();
                        open.pop();
                        format!("!llvm.struct<{q}, {}({})>", if *packed { "packed " } else { "" }, f?.join(", "))
                    }
                    Some(Some(other)) => self.ty_in(&other.clone(), open)?,
                }
            }
            Ty::Func { ret, params, vararg } => {
                let mut p: Vec<String> = Vec::new();
                for t in params {
                    p.push(self.ty_in(t, open)?);
                }
                if *vararg {
                    p.push("...".into());
                }
                let r = if **ret == Ty::Void { "void".to_string() } else { self.ty_in(ret, open)? };
                format!("!llvm.func<{r} ({})>", p.join(", "))
            }
        })
    }

    /// The fields of a (named) struct type, the element of an array or vector.
    fn resolve<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        match t {
            Ty::Named(n) => match self.types.get(n) {
                Some(Some(inner)) => self.resolve(inner),
                _ => t,
            },
            _ => t,
        }
    }

    fn param_attrs(&self, a: &ParamAttrs) -> Result<String, Error> {
        let mut v = Vec::new();
        if a.signext {
            v.push("llvm.signext".to_string());
        }
        if a.zeroext {
            v.push("llvm.zeroext".to_string());
        }
        if a.inreg {
            v.push("llvm.inreg".to_string());
        }
        if let Some(t) = &a.sret {
            v.push(format!("llvm.sret = {}", self.ty(t)?));
        }
        if let Some(t) = &a.byval {
            v.push(format!("llvm.byval = {}", self.ty(t)?));
        }
        if let Some(n) = a.align
            && (a.sret.is_some() || a.byval.is_some())
        {
            v.push(format!("llvm.align = {n} : i64"));
        }
        Ok(if v.is_empty() { String::new() } else { format!(" {{{}}}", v.join(", ")) })
    }

    fn global(&self, g: &Global, out: &mut String) -> Result<(), Error> {
        if g.name == "llvm.global_ctors" || g.name == "llvm.global_dtors" {
            return self.structors(g, out);
        }
        let t = self.ty(&g.ty)?;
        let mut props = Vec::new();
        props.push("addr_space = 0 : i32".to_string());
        if let Some(a) = g.align {
            props.push(format!("alignment = {a} : i64"));
        }
        if g.constant {
            props.push("constant".into());
        }
        if g.dso_local {
            props.push("dso_local".into());
        }
        props.push(format!("global_type = {t}"));
        props.push(format!("linkage = #llvm.linkage<{}>", g.linkage.as_deref().unwrap_or("external")));
        if let Some(s) = &g.section {
            props.push(format!("section = {}", mlir_str(s.as_bytes())));
        }
        props.push(format!("sym_name = {}", mlir_str(g.name.as_bytes())));
        if g.thread_local {
            props.push("thread_local_".into());
        }
        match g.unnamed_addr.as_deref() {
            Some("local_unnamed_addr") => props.push("unnamed_addr = 1 : i64".into()),
            Some("unnamed_addr") => props.push("unnamed_addr = 2 : i64".into()),
            _ => {}
        }
        let mut region = String::new();
        match &g.init {
            Some(Val::Str(bytes)) if matches!(self.resolve(&g.ty), Ty::Array(_, e) if **e == Ty::Int(8)) => {
                props.push(format!("value = {}", mlir_str(bytes)));
            }
            Some(v) => {
                let mut names = Names { values: BTreeMap::new(), blocks: BTreeMap::new(), next: 0 };
                let mut pre = String::new();
                let r = self.mat(&TVal { ty: g.ty.clone(), v: v.clone() }, &mut names, &mut pre, "    ")?;
                region.push_str(&pre);
                let _ = writeln!(region, "    llvm.return {r} : {t}");
            }
            None => {}
        }
        props.push("visibility_ = 0 : i64".into());
        let _ = writeln!(out, "  \"llvm.mlir.global\"() <{{{}}}> ({{\n{region}  }}) : () -> ()", props.join(", "));
        Ok(())
    }

    /// `@llvm.global_ctors` / `dtors` as `llvm.mlir.global_ctors` / `dtors`.
    fn structors(&self, g: &Global, out: &mut String) -> Result<(), Error> {
        let (mut fns, mut prios, mut data) = (Vec::new(), Vec::new(), Vec::new());
        if let Some(Val::Array(items)) = &g.init {
            for it in items {
                let Val::Struct(f) = &it.v else { return err("a global_ctors entry is a struct") };
                let (Some(p), Some(func)) = (f.first(), f.get(1)) else { return err("a global_ctors entry has a priority and a function") };
                let Val::Int(p) = &p.v else { return err("a global_ctors priority is an integer") };
                let Val::Global(func) = &func.v else { return err("a global_ctors function is a symbol") };
                prios.push(format!("{p} : i32"));
                fns.push(mlir_symbol(func));
                data.push(match f.get(2).map(|d| &d.v) {
                    Some(Val::Global(d)) => mlir_symbol(d),
                    _ => "#llvm.zero".into(),
                });
            }
        }
        let which = if g.name.ends_with("ctors") { "ctors" } else { "dtors" };
        let _ = writeln!(out, "  llvm.mlir.global_{which} {which} = [{}], priorities = [{}], data = [{}]", fns.join(", "), prios.join(", "), data.join(", "));
        Ok(())
    }

    fn function(&self, f: &Function, out: &mut String) -> Result<(), Error> {
        let linkage = match f.linkage.as_deref() {
            None | Some("external") => String::new(),
            Some(l) => format!("{l} "),
        };
        let mut params = Vec::new();
        for (i, p) in f.params.iter().enumerate() {
            let attrs = self.param_attrs(&p.attrs)?;
            if f.blocks.is_empty() {
                params.push(format!("{}{attrs}", self.ty(&p.ty)?));
            } else {
                params.push(format!("%arg{i}: {}{attrs}", self.ty(&p.ty)?));
            }
        }
        if f.vararg {
            params.push("...".into());
        }
        let ret = if f.ret == Ty::Void {
            String::new()
        } else {
            let attrs = self.param_attrs(&f.ret_attrs)?;
            if attrs.is_empty() { format!(" -> {}", self.ty(&f.ret)?) } else { format!(" -> ({}{attrs})", self.ty(&f.ret)?) }
        };
        let mut fattrs = Vec::new();
        if let Some(p) = &f.personality {
            fattrs.push(format!("personality = {}", mlir_symbol(p)));
        }
        let fattrs = if fattrs.is_empty() { String::new() } else { format!(" attributes {{{}}}", fattrs.join(", ")) };
        let _ = write!(out, "  llvm.func {linkage}{}({}){ret}{fattrs}", mlir_symbol(&f.name), params.join(", "));
        if f.blocks.is_empty() {
            out.push('\n');
            return Ok(());
        }
        out.push_str(" {\n");
        let mut names = Names { values: BTreeMap::new(), blocks: BTreeMap::new(), next: 0 };
        for (i, p) in f.params.iter().enumerate() {
            if let Some(n) = &p.name {
                names.values.insert(n.clone(), format!("%arg{i}"));
            } else {
                names.values.insert(i.to_string(), format!("%arg{i}"));
            }
        }
        for (i, b) in f.blocks.iter().enumerate() {
            names.blocks.insert(b.name.clone(), format!("^bb{i}"));
        }
        // Every result named before its uses (forward references across blocks).
        for b in &f.blocks {
            for inst in &b.insts {
                if let Some(r) = &inst.result {
                    let n = names.fresh();
                    names.values.insert(r.clone(), n);
                }
            }
        }
        // Each block's phis: its arguments.
        let phis: BTreeMap<&str, Vec<(&String, &Ty, &Vec<(Val, String)>)>> = f
            .blocks
            .iter()
            .map(|b| {
                let v = b.insts.iter().filter_map(|i| if let Kind::Phi { ty, incoming } = &i.kind { Some((i.result.as_ref().expect("a phi's result"), ty, incoming)) } else { None }).collect();
                (b.name.as_str(), v)
            })
            .collect();
        for (bi, b) in f.blocks.iter().enumerate() {
            if bi > 0 {
                let args: Result<Vec<String>, Error> = phis[b.name.as_str()].iter().map(|(r, t, _)| Ok(format!("{}: {}", names.values[*r], self.ty(t)?))).collect();
                let args = args?;
                if args.is_empty() {
                    let _ = writeln!(out, "  ^bb{bi}:");
                } else {
                    let _ = writeln!(out, "  ^bb{bi}({}):", args.join(", "));
                }
            } else if !phis[b.name.as_str()].is_empty() {
                return err("phis in the entry block");
            }
            for inst in &b.insts {
                if matches!(inst.kind, Kind::Phi { .. }) {
                    continue;
                }
                let mut pre = String::new();
                let text = self.inst(inst, &b.name, &phis, &mut names, &mut pre)?;
                out.push_str(&pre);
                if let Some(t) = text {
                    let _ = writeln!(out, "    {t}");
                }
            }
        }
        out.push_str("  }\n");
        Ok(())
    }

    /// A value as an SSA name, its materialization (if a constant) written to `pre`.
    fn val(&self, tv: &TVal, names: &mut Names, pre: &mut String) -> Result<String, Error> {
        self.mat(tv, names, pre, "    ")
    }

    fn mat(&self, tv: &TVal, names: &mut Names, pre: &mut String, ind: &str) -> Result<String, Error> {
        let t = self.ty(&tv.ty)?;
        Ok(match &tv.v {
            Val::Local(n) => return names.values.get(n).cloned().ok_or_else(|| Error(format!("llvm ir import: no value %{n}"))),
            Val::Global(g) => emit(names, pre, ind, format!("llvm.mlir.addressof {} : {t}", mlir_symbol(g))),
            Val::Bool(b) => match tv.ty {
                Ty::Int(1) => emit(names, pre, ind, format!("llvm.mlir.constant({b}) : i1")),
                _ => emit(names, pre, ind, format!("llvm.mlir.constant({} : {t}) : {t}", u8::from(*b))),
            },
            Val::Int(s) => match &tv.ty {
                Ty::Int(1) => emit(names, pre, ind, format!("llvm.mlir.constant({}) : i1", if s == "0" { "false" } else { "true" })),
                Ty::Int(_) => emit(names, pre, ind, format!("llvm.mlir.constant({s} : {t}) : {t}")),
                Ty::Half | Ty::BFloat | Ty::Float | Ty::Double | Ty::Fp80 | Ty::Fp128 => {
                    return self.mat(&TVal { ty: tv.ty.clone(), v: Val::Float(s.clone()) }, names, pre, ind);
                }
                other => return err(format!("an integer constant of type {other}")),
            },
            Val::Float(s) => {
                let h = float_hex(s, &tv.ty)?;
                emit(names, pre, ind, format!("llvm.mlir.constant({h} : {t}) : {t}"))
            }
            Val::Null | Val::Zero => emit(names, pre, ind, format!("llvm.mlir.zero : {t}")),
            Val::Undef => emit(names, pre, ind, format!("llvm.mlir.undef : {t}")),
            Val::Poison => emit(names, pre, ind, format!("llvm.mlir.poison : {t}")),
            Val::None => emit(names, pre, ind, format!("llvm.mlir.none : {t}")),
            Val::Str(bytes) => emit(names, pre, ind, format!("llvm.mlir.constant({}) : {t}", mlir_str(bytes))),
            Val::Array(items) | Val::Struct(items) => {
                let ints = matches!(self.resolve(&tv.ty), Ty::Array(_, e) if matches!(**e, Ty::Int(n) if n > 1)) && items.iter().all(|i| matches!(i.v, Val::Int(_)));
                if ints && !items.is_empty() {
                    let Ty::Array(n, e) = self.resolve(&tv.ty) else { unreachable!() };
                    let vals: Vec<&str> = items.iter().map(|i| if let Val::Int(s) = &i.v { s.as_str() } else { "0" }).collect();
                    emit(names, pre, ind, format!("llvm.mlir.constant(dense<[{}]> : tensor<{n}x{}>) : {t}", vals.join(", "), self.ty(e)?))
                } else {
                    let mut acc = emit(names, pre, ind, format!("llvm.mlir.undef : {t}"));
                    for (i, it) in items.iter().enumerate() {
                        let v = self.mat(it, names, pre, ind)?;
                        let n = names.fresh();
                        let _ = writeln!(pre, "{ind}{n} = llvm.insertvalue {v}, {acc}[{i}] : {t}");
                        acc = n;
                    }
                    acc
                }
            }
            Val::Vector(items) => {
                let ints = items.iter().all(|i| matches!(i.v, Val::Int(_) | Val::Bool(_))) && matches!(&tv.ty, Ty::Vector { elem, .. } if matches!(**elem, Ty::Int(_)));
                if ints {
                    let vals: Vec<String> = items
                        .iter()
                        .map(|i| match &i.v {
                            Val::Int(s) => s.clone(),
                            Val::Bool(b) => b.to_string(),
                            _ => "0".into(),
                        })
                        .collect();
                    emit(names, pre, ind, format!("llvm.mlir.constant(dense<[{}]> : {t}) : {t}", vals.join(", ")))
                } else {
                    let mut acc = emit(names, pre, ind, format!("llvm.mlir.poison : {t}"));
                    for (i, it) in items.iter().enumerate() {
                        if matches!(it.v, Val::Poison) {
                            continue;
                        }
                        let v = self.mat(it, names, pre, ind)?;
                        let k = emit(names, pre, ind, format!("llvm.mlir.constant({i} : i32) : i32"));
                        let n = names.fresh();
                        let _ = writeln!(pre, "{ind}{n} = llvm.insertelement {v}, {acc}[{k} : i32] : {t}");
                        acc = n;
                    }
                    acc
                }
            }
            Val::Expr(e) => match &**e {
                CExpr::Gep { inbounds, elem, base, idx } => {
                    let b = self.mat(base, names, pre, ind)?;
                    let (list, tys) = self.gep_indices(idx, names, pre, ind)?;
                    let e = self.ty(elem)?;
                    let bt = self.ty(&base.ty)?;
                    let mut all = alloc::vec![bt];
                    all.extend(tys);
                    emit(names, pre, ind, format!("llvm.getelementptr {}{b}[{list}] : ({}) -> {t}, {e}", if *inbounds { "inbounds " } else { "" }, all.join(", ")))
                }
                CExpr::Cast { op, v, to } => {
                    let x = self.mat(v, names, pre, ind)?;
                    emit(names, pre, ind, format!("llvm.{op} {x} : {} to {}", self.ty(&v.ty)?, self.ty(to)?))
                }
                CExpr::Bin { op, a, b } => {
                    let x = self.mat(a, names, pre, ind)?;
                    let y = self.mat(b, names, pre, ind)?;
                    emit(names, pre, ind, format!("llvm.{op} {x}, {y} : {}", self.ty(&a.ty)?))
                }
                CExpr::Cmp { op, pred, a, b } => {
                    let x = self.mat(a, names, pre, ind)?;
                    let y = self.mat(b, names, pre, ind)?;
                    emit(names, pre, ind, format!("llvm.{op} \"{}\" {x}, {y} : {}", fcmp_pred(pred), self.ty(&a.ty)?))
                }
            },
            Val::Asm { .. } => return err("inline asm as a value"),
            Val::Metadata => return err("metadata as a value"),
        })
    }

    /// A GEP's indices: constants written in place (those that fit in i32), the others as values.
    fn gep_indices(&self, idx: &[TVal], names: &mut Names, pre: &mut String, ind: &str) -> Result<(String, Vec<String>), Error> {
        let mut list = Vec::new();
        let mut tys = Vec::new();
        for i in idx {
            match &i.v {
                Val::Int(s) if s.parse::<i32>().is_ok() && matches!(i.ty, Ty::Int(_)) => list.push(s.clone()),
                Val::Zero if matches!(i.ty, Ty::Int(_)) => list.push("0".into()),
                _ => {
                    list.push(self.mat(i, names, pre, ind)?);
                    tys.push(self.ty(&i.ty)?);
                }
            }
        }
        Ok((list.join(", "), tys))
    }

    /// The arguments a jump from `from` passes to `to`'s phis: `^bbN(%a, %b : T, U)`.
    fn dest(&self, from: &str, to: &str, phis: &BTreeMap<&str, Vec<(&String, &Ty, &Vec<(Val, String)>)>>, names: &mut Names, pre: &mut String) -> Result<(String, Vec<String>, Vec<String>), Error> {
        let label = names.blocks.get(to).cloned().ok_or_else(|| Error(format!("llvm ir import: no block %{to}")))?;
        let mut vals = Vec::new();
        let mut tys = Vec::new();
        for (r, t, incoming) in phis.get(to).map(|v| v.as_slice()).unwrap_or(&[]) {
            let Some((v, _)) = incoming.iter().find(|(_, b)| b == from) else { return err(format!("phi %{r} has no value from %{from}")) };
            vals.push(self.val(&TVal { ty: (*t).clone(), v: v.clone() }, names, pre)?);
            tys.push(self.ty(t)?);
        }
        Ok((label, vals, tys))
    }

    fn dest_text(d: &(String, Vec<String>, Vec<String>)) -> String {
        if d.1.is_empty() { d.0.clone() } else { format!("{}({} : {})", d.0, d.1.join(", "), d.2.join(", ")) }
    }

    fn ret_ty(&self, t: &Ty) -> Result<String, Error> {
        Ok(if *t == Ty::Void { "()".into() } else { self.ty(t)? })
    }

    #[allow(clippy::too_many_lines)]
    fn inst(&self, inst: &super::parse::Inst, block: &str, phis: &BTreeMap<&str, Vec<(&String, &Ty, &Vec<(Val, String)>)>>, names: &mut Names, pre: &mut String) -> Result<Option<String>, Error> {
        // a call whose value is not used still has its result in MLIR
        let unused = match &inst.kind {
            Kind::Call { ret, callee, .. } | Kind::Invoke { ret, callee, .. } if inst.result.is_none() && *ret != Ty::Void && !matches!(callee, Val::Global(g) if g.starts_with("llvm.dbg.")) => Some(names.fresh()),
            _ => None,
        };
        let res = |names: &Names| inst.result.as_ref().map(|r| format!("{} = ", names.values[r])).or_else(|| unused.as_ref().map(|u| format!("{u} = "))).unwrap_or_default();
        let align = |a: &Option<u64>| a.map(|a| format!(" {{alignment = {a} : i64}}")).unwrap_or_default();
        let text = match &inst.kind {
            Kind::Phi { .. } => return Ok(None),
            Kind::Ret(None) => "llvm.return".to_string(),
            Kind::Ret(Some(v)) => format!("llvm.return {} : {}", self.val(v, names, pre)?, self.ty(&v.ty)?),
            Kind::Br(to) => {
                let d = self.dest(block, to, phis, names, pre)?;
                format!("llvm.br {}", Self::dest_text(&d))
            }
            Kind::CondBr(c, t, f) => {
                let cv = self.val(c, names, pre)?;
                let dt = self.dest(block, t, phis, names, pre)?;
                let df = self.dest(block, f, phis, names, pre)?;
                format!("llvm.cond_br {cv}, {}, {}", Self::dest_text(&dt), Self::dest_text(&df))
            }
            Kind::Switch(v, d, cases) => {
                let x = self.val(v, names, pre)?;
                let vt = self.ty(&v.ty)?;
                let dd = self.dest(block, d, phis, names, pre)?;
                let mut operands = alloc::vec![x];
                let mut tys = alloc::vec![vt.clone()];
                operands.extend(dd.1.iter().cloned());
                tys.extend(dd.2.iter().cloned());
                let mut succs = alloc::vec![dd.0.clone()];
                let mut segs = Vec::new();
                let mut values = Vec::new();
                let mut ncase = 0;
                for (c, b) in cases {
                    let cd = self.dest(block, b, phis, names, pre)?;
                    values.push(match &c.v {
                        Val::Int(s) => s.clone(),
                        Val::Bool(b) => u8::from(*b).to_string(),
                        _ => return err("a switch case is an integer"),
                    });
                    segs.push(cd.1.len().to_string());
                    ncase += cd.1.len();
                    operands.extend(cd.1);
                    tys.extend(cd.2);
                    succs.push(cd.0);
                }
                let mut props = Vec::new();
                props.push(format!("case_operand_segments = array<i32{}>", if segs.is_empty() { String::new() } else { format!(": {}", segs.join(", ")) }));
                if !values.is_empty() {
                    props.push(format!("case_values = dense<[{}]> : tensor<{}x{vt}>", values.join(", "), values.len()));
                }
                props.push(format!("operandSegmentSizes = array<i32: 1, {}, {ncase}>", dd.1.len()));
                format!("\"llvm.switch\"({})[{}] <{{{}}}> : ({}) -> ()", operands.join(", "), succs.join(", "), props.join(", "), tys.join(", "))
            }
            Kind::Unreachable => "llvm.unreachable".to_string(),
            Kind::Resume(v) => format!("llvm.resume {} : {}", self.val(v, names, pre)?, self.ty(&v.ty)?),
            Kind::Bin { op, a, b } => {
                let x = self.val(a, names, pre)?;
                let y = self.val(&TVal { ty: a.ty.clone(), v: b.clone() }, names, pre)?;
                format!("{}llvm.{op} {x}, {y} : {}", res(names), self.ty(&a.ty)?)
            }
            Kind::FNeg(a) => format!("{}llvm.fneg {} : {}", res(names), self.val(a, names, pre)?, self.ty(&a.ty)?),
            Kind::ICmp { pred, a, b } | Kind::FCmp { pred, a, b } => {
                let op = if matches!(inst.kind, Kind::ICmp { .. }) { "icmp" } else { "fcmp" };
                let x = self.val(a, names, pre)?;
                let y = self.val(&TVal { ty: a.ty.clone(), v: b.clone() }, names, pre)?;
                format!("{}llvm.{op} \"{}\" {x}, {y} : {}", res(names), fcmp_pred(pred), self.ty(&a.ty)?)
            }
            Kind::Cast { op, v, to } => format!("{}llvm.{op} {} : {} to {}", res(names), self.val(v, names, pre)?, self.ty(&v.ty)?, self.ty(to)?),
            Kind::Select(c, a, b) => {
                let (cv, av, bv) = (self.val(c, names, pre)?, self.val(a, names, pre)?, self.val(b, names, pre)?);
                format!("{}llvm.select {cv}, {av}, {bv} : {}, {}", res(names), self.ty(&c.ty)?, self.ty(&a.ty)?)
            }
            Kind::Alloca { ty, count, align: a } => {
                let one = TVal { ty: Ty::Int(32), v: Val::Int("1".into()) };
                let c = count.as_ref().unwrap_or(&one);
                let n = self.val(c, names, pre)?;
                format!("{}llvm.alloca {n} x {}{} : ({}) -> !llvm.ptr", res(names), self.ty(ty)?, align(a), self.ty(&c.ty)?)
            }
            Kind::Load { ty, ptr, align: a, volatile, atomic } => {
                let p = self.val(ptr, names, pre)?;
                let at = atomic.as_ref().map(|o| format!(" atomic {o}")).unwrap_or_default();
                format!("{}llvm.load {}{p}{at}{} : {} -> {}", res(names), if *volatile { "volatile " } else { "" }, align(a), self.ty(&ptr.ty)?, self.ty(ty)?)
            }
            Kind::Store { v, ptr, align: a, volatile, atomic } => {
                let x = self.val(v, names, pre)?;
                let p = self.val(ptr, names, pre)?;
                let at = atomic.as_ref().map(|o| format!(" atomic {o}")).unwrap_or_default();
                format!("llvm.store {}{x}, {p}{at}{} : {}, {}", if *volatile { "volatile " } else { "" }, align(a), self.ty(&v.ty)?, self.ty(&ptr.ty)?)
            }
            Kind::Gep { inbounds, elem, base, idx } => {
                let b = self.val(base, names, pre)?;
                let (list, tys) = self.gep_indices(idx, names, pre, "    ")?;
                let mut all = alloc::vec![self.ty(&base.ty)?];
                all.extend(tys);
                let rt = match &base.ty {
                    Ty::Vector { .. } => self.ty(&base.ty)?,
                    _ => match idx.iter().find(|i| matches!(i.ty, Ty::Vector { .. })) {
                        Some(TVal { ty: Ty::Vector { n, .. }, .. }) => format!("!llvm.vec<{n} x ptr>"),
                        _ => self.ty(&base.ty)?,
                    },
                };
                format!("{}llvm.getelementptr {}{b}[{list}] : ({}) -> {rt}, {}", res(names), if *inbounds { "inbounds " } else { "" }, all.join(", "), self.ty(elem)?)
            }
            Kind::Call { ret, fty, callee, args, attrs, .. } => {
                if let Val::Global(g) = callee
                    && (g.starts_with("llvm.dbg.") || args.iter().any(|a| matches!(a.v, Val::Metadata)))
                {
                    if inst.result.is_some() {
                        return err(format!("a call of @{g} with metadata arguments and a result"));
                    }
                    return Ok(None);
                }
                let mut vals = Vec::new();
                let mut tys = Vec::new();
                for a in args {
                    vals.push(self.val(a, names, pre)?);
                    tys.push(self.ty(&a.ty)?);
                }
                let r = self.ret_ty(ret)?;
                // the attributes of the arguments and the result, as `(i16 {llvm.signext}) -> (i8 {llvm.zeroext})`
                let mut atys = tys.clone();
                for (t, a) in atys.iter_mut().zip(&attrs.args) {
                    t.push_str(&self.param_attrs(a)?);
                }
                let ra = self.param_attrs(&attrs.ret)?;
                let ar = if ra.is_empty() || *ret == Ty::Void { r.clone() } else { format!("({r}{ra})") };
                match callee {
                    Val::Global(g) if g.starts_with("llvm.") => format!(
                        "{}\"llvm.call_intrinsic\"({}) <{{intrin = {}, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: {}, 0>}}> : ({}) -> {r}",
                        res(names),
                        vals.join(", "),
                        mlir_str(g.as_bytes()),
                        vals.len(),
                        tys.join(", ")
                    ),
                    Val::Asm { asm, constraints, side_effects, align_stack, intel } => format!(
                        "{}llvm.inline_asm {}{}asm_dialect = {} {}, {} {} : ({}) -> {r}",
                        res(names),
                        if *side_effects { "has_side_effects " } else { "" },
                        if *align_stack { "is_align_stack " } else { "" },
                        if *intel { "intel" } else { "att" },
                        mlir_str(asm),
                        mlir_str(constraints),
                        vals.join(", "),
                        tys.join(", ")
                    ),
                    _ => {
                        let vararg = match fty {
                            Some(t @ Ty::Func { vararg: true, .. }) => format!(" vararg({})", self.ty(t)?),
                            _ => String::new(),
                        };
                        match callee {
                            Val::Global(g) => format!("{}llvm.call {}({}){vararg} : ({}) -> {ar}", res(names), mlir_symbol(g), vals.join(", "), atys.join(", ")),
                            _ => {
                                let f = self.val(&TVal { ty: Ty::Ptr(0), v: callee.clone() }, names, pre)?;
                                format!("{}llvm.call {f}({}){vararg} : !llvm.ptr, ({}) -> {ar}", res(names), vals.join(", "), atys.join(", "))
                            }
                        }
                    }
                }
            }
            Kind::Invoke { ret, fty, callee, args, normal, unwind, attrs } => {
                let mut vals = Vec::new();
                let mut tys = Vec::new();
                let mut props = Vec::new();
                match callee {
                    Val::Global(g) => props.push(format!("callee = {}", mlir_symbol(g))),
                    Val::Asm { .. } => return err("an invoke of inline asm"),
                    _ => {
                        vals.push(self.val(&TVal { ty: Ty::Ptr(0), v: callee.clone() }, names, pre)?);
                        tys.push("!llvm.ptr".to_string());
                    }
                }
                for a in args {
                    vals.push(self.val(a, names, pre)?);
                    tys.push(self.ty(&a.ty)?);
                }
                let nargs = vals.len();
                let dn = self.dest(block, normal, phis, names, pre)?;
                let du = self.dest(block, unwind, phis, names, pre)?;
                vals.extend(dn.1.iter().cloned());
                tys.extend(dn.2.iter().cloned());
                vals.extend(du.1.iter().cloned());
                tys.extend(du.2.iter().cloned());
                props.push("op_bundle_sizes = array<i32>".into());
                props.push(format!("operandSegmentSizes = array<i32: {nargs}, {}, {}, 0>", dn.1.len(), du.1.len()));
                if let Some(t @ Ty::Func { vararg: true, .. }) = fty {
                    props.push(format!("var_callee_type = {}", self.ty(t)?));
                }
                let dicts = |s: String| if s.is_empty() { "{}".to_string() } else { s.trim_start().to_string() };
                if attrs.args.iter().any(|a| *a != ParamAttrs::default()) {
                    let ds: Vec<String> = attrs.args.iter().map(|a| self.param_attrs(a).map(dicts)).collect::<Result<_, _>>()?;
                    props.push(format!("arg_attrs = [{}]", ds.join(", ")));
                }
                if attrs.ret != ParamAttrs::default() && *ret != Ty::Void {
                    props.push(format!("res_attrs = [{}]", dicts(self.param_attrs(&attrs.ret)?)));
                }
                format!("{}\"llvm.invoke\"({})[{}, {}] <{{{}}}> : ({}) -> {}", res(names), vals.join(", "), dn.0, du.0, props.join(", "), tys.join(", "), self.ret_ty(ret)?)
            }
            Kind::LandingPad { ty, cleanup, clauses } => {
                let mut vals = Vec::new();
                let mut tys = Vec::new();
                for (_, c) in clauses {
                    vals.push(self.val(c, names, pre)?);
                    tys.push(self.ty(&c.ty)?);
                }
                let props = if *cleanup { " <{cleanup}>" } else { "" };
                format!("{}\"llvm.landingpad\"({}){props} : ({}) -> {}", res(names), vals.join(", "), tys.join(", "), self.ty(ty)?)
            }
            Kind::ExtractValue(a, idx) => {
                let x = self.val(a, names, pre)?;
                let i: Vec<String> = idx.iter().map(|i| i.to_string()).collect();
                format!("{}llvm.extractvalue {x}[{}] : {}", res(names), i.join(", "), self.ty(&a.ty)?)
            }
            Kind::InsertValue(a, e, idx) => {
                let x = self.val(a, names, pre)?;
                let y = self.val(e, names, pre)?;
                let i: Vec<String> = idx.iter().map(|i| i.to_string()).collect();
                format!("{}llvm.insertvalue {y}, {x}[{}] : {}", res(names), i.join(", "), self.ty(&a.ty)?)
            }
            Kind::ExtractElement(v, i) => {
                let x = self.val(v, names, pre)?;
                let k = self.val(i, names, pre)?;
                format!("{}llvm.extractelement {x}[{k} : {}] : {}", res(names), self.ty(&i.ty)?, self.ty(&v.ty)?)
            }
            Kind::InsertElement(v, e, i) => {
                let x = self.val(v, names, pre)?;
                let y = self.val(e, names, pre)?;
                let k = self.val(i, names, pre)?;
                format!("{}llvm.insertelement {y}, {x}[{k} : {}] : {}", res(names), self.ty(&i.ty)?, self.ty(&v.ty)?)
            }
            Kind::ShuffleVector(a, b, mask) => {
                let x = self.val(a, names, pre)?;
                let y = self.val(b, names, pre)?;
                let Ty::Vector { elem, scalable, .. } = &a.ty else { return err("shufflevector of a non-vector") };
                let rt = Ty::Vector { n: mask.len() as u32, scalable: *scalable, elem: elem.clone() };
                let m: Vec<String> = mask.iter().map(|i| i.to_string()).collect();
                let at = self.ty(&a.ty)?;
                format!("{}\"llvm.shufflevector\"({x}, {y}) <{{mask = array<i32{}>}}> : ({at}, {at}) -> {}", res(names), if m.is_empty() { String::new() } else { format!(": {}", m.join(", ")) }, self.ty(&rt)?)
            }
            Kind::Freeze(a) => format!("{}llvm.freeze {} : {}", res(names), self.val(a, names, pre)?, self.ty(&a.ty)?),
            Kind::VaArg(a, t) => format!("{}llvm.va_arg {} : ({}) -> {}", res(names), self.val(a, names, pre)?, self.ty(&a.ty)?, self.ty(t)?),
            Kind::AtomicRmw { op, ptr, v, ordering, align: a, volatile } => {
                let p = self.val(ptr, names, pre)?;
                let x = self.val(v, names, pre)?;
                let op = match op.as_str() {
                    "and" => "_and",
                    "or" => "_or",
                    "xor" => "_xor",
                    o => o,
                };
                format!("{}llvm.atomicrmw {}{op} {p}, {x} {ordering}{} : {}, {}", res(names), if *volatile { "volatile " } else { "" }, align(a), self.ty(&ptr.ty)?, self.ty(&v.ty)?)
            }
            Kind::CmpXchg { ptr, cmp, new, success, failure, weak, align: a, volatile } => {
                let p = self.val(ptr, names, pre)?;
                let c = self.val(cmp, names, pre)?;
                let n = self.val(new, names, pre)?;
                format!(
                    "{}llvm.cmpxchg {}{}{p}, {c}, {n} {success} {failure}{} : {}, {}",
                    res(names),
                    if *weak { "weak " } else { "" },
                    if *volatile { "volatile " } else { "" },
                    align(a),
                    self.ty(&ptr.ty)?,
                    self.ty(&cmp.ty)?
                )
            }
            Kind::Fence(o) => format!("llvm.fence {o}"),
        };
        Ok(Some(text))
    }
}

/// `fcmp`'s `true` / `false` are `_true` / `_false` in the llvm dialect.
fn fcmp_pred(p: &str) -> &str {
    match p {
        "true" => "_true",
        "false" => "_false",
        p => p,
    }
}

/// An LLVM float literal as MLIR's hex form of `ty`'s bits.
pub(super) fn float_hex(s: &str, ty: &Ty) -> Result<String, Error> {
    let bad = || Error(format!("llvm ir import: bad float literal {s}"));
    if let Some(h) = s.strip_prefix("0x") {
        let (kind, digits) = match h.as_bytes().first() {
            Some(b'K' | b'L' | b'M' | b'H' | b'R') => (h.as_bytes()[0], &h[1..]),
            _ => (b'D', h),
        };
        return Ok(match kind {
            b'D' => {
                let bits = u64::from_str_radix(digits, 16).map_err(|_| bad())?;
                let d = f64::from_bits(bits);
                match ty {
                    Ty::Double => format!("0x{bits:016X}"),
                    Ty::Float => format!("0x{:08X}", (d as f32).to_bits()),
                    Ty::Half => format!("0x{:04X}", f64_to_half(d)),
                    Ty::Fp80 => format!("0x{:020X}", f64_to_x87(d)),
                    Ty::Fp128 => format!("0x{:032X}", f64_to_quad(d)),
                    _ => return Err(bad()),
                }
            }
            b'H' | b'R' => format!("0x{}", digits.to_uppercase()),
            b'K' => format!("0x{}", digits.to_uppercase()),
            b'L' => {
                // LLVM writes fp128's low 64 bits first.
                if digits.len() != 32 {
                    return Err(bad());
                }
                format!("0x{}{}", &digits[16..].to_uppercase(), &digits[..16].to_uppercase())
            }
            _ => return Err(bad()),
        });
    }
    let d: f64 = s.parse().map_err(|_| bad())?;
    Ok(match ty {
        Ty::Double => format!("0x{:016X}", d.to_bits()),
        Ty::Float => format!("0x{:08X}", (d as f32).to_bits()),
        Ty::Half => format!("0x{:04X}", f64_to_half(d)),
        Ty::BFloat => {
            // round to nearest even from f32
            let b = (d as f32).to_bits();
            format!("0x{:04X}", ((b + 0x7FFF + ((b >> 16) & 1)) >> 16) as u16)
        }
        Ty::Fp80 => format!("0x{:020X}", f64_to_x87(d)),
        Ty::Fp128 => format!("0x{:032X}", f64_to_quad(d)),
        _ => return Err(bad()),
    })
}

/// Writes `%vN = <op>` to `pre`: the new value's name.
fn emit(names: &mut Names, pre: &mut String, ind: &str, op: String) -> String {
    let n = names.fresh();
    let _ = writeln!(pre, "{ind}{n} = {op}");
    n
}

/// `d` as IEEE half bits (round to nearest even).
fn f64_to_half(d: f64) -> u16 {
    let b = d.to_bits();
    let sign = ((b >> 48) & 0x8000) as u16;
    let exp = ((b >> 52) & 0x7FF) as i32;
    let man = b & 0x000F_FFFF_FFFF_FFFF;
    if exp == 0x7FF {
        return sign | 0x7C00 | if man != 0 { 0x200 } else { 0 };
    }
    let e = exp - 1023 + 15;
    if e >= 0x1F {
        return sign | 0x7C00;
    }
    let (m, shift) = if e <= 0 {
        if e < -10 {
            return sign;
        }
        (man | (1 << 52), (42 + 1 - e) as u32)
    } else {
        (man, 42)
    };
    let half = 1u64 << (shift - 1);
    let mut r = m >> shift;
    let rest = m & ((1u64 << shift) - 1);
    if rest > half || (rest == half && r & 1 == 1) {
        r += 1;
    }
    let e = if e <= 0 { 0 } else { e as u64 };
    sign | ((e << 10) + r) as u16
}

/// `d` as x87 80-bit extended bits (exact).
fn f64_to_x87(d: f64) -> u128 {
    let b = d.to_bits();
    let sign = u128::from(b >> 63) << 79;
    let exp = ((b >> 52) & 0x7FF) as i64;
    let man = b & 0x000F_FFFF_FFFF_FFFF;
    if exp == 0 && man == 0 {
        return sign;
    }
    if exp == 0x7FF {
        return sign | (0x7FFF << 64) | (1u128 << 63) | u128::from(man << 11);
    }
    let (e, m) = if exp == 0 {
        let lz = man.leading_zeros() as i64 - 11;
        (1 - 1023 - lz + 16383, (man << (lz + 11)) as u128)
    } else {
        (exp - 1023 + 16383, ((man | (1 << 52)) << 11) as u128)
    };
    sign | ((e as u128) << 64) | m
}

/// `d` as IEEE quad bits (exact).
fn f64_to_quad(d: f64) -> u128 {
    let b = d.to_bits();
    let sign = u128::from(b >> 63) << 127;
    let exp = ((b >> 52) & 0x7FF) as i64;
    let man = u128::from(b & 0x000F_FFFF_FFFF_FFFF);
    if exp == 0 && man == 0 {
        return sign;
    }
    if exp == 0x7FF {
        return sign | (0x7FFF << 112) | (man << 60);
    }
    if exp == 0 {
        let lz = (man.leading_zeros() as i64) - (128 - 52);
        let m = (man << (lz + 1)) & ((1u128 << 52) - 1);
        return sign | (((1 - 1023 - lz - 1 + 16383) as u128) << 112) | (m << 60);
    }
    sign | (((exp - 1023 + 16383) as u128) << 112) | (man << 60)
}
