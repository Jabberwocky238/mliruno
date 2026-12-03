//! Bitcode as a module: types, attributes, globals, constants and function bodies; metadata,
//! value names, use lists, operand bundles and debug records are skipped.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::Error;

use super::bits::{BitReader, Entry, Record, unsigned_to_signed};
use super::{BINOPS, CASTS, CONSTANTS, FCMP, FUNCTION, ICMP, MODULE, ORDERINGS, PARAMATTR, PARAMATTR_GROUP, RMW, STRTAB, TYPES, chars, is_fp, linkage_name, payload, result_ty};
use crate::types::llvmir::parse::{Block, CExpr, Function, Global, Inst, Kind, Module, Param, ParamAttrs, TVal, Ty, Val};

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm bitcode read: {}", msg.into())))
}

fn op(r: &Record, i: usize) -> Result<u64, Error> {
    r.ops.get(i).copied().ok_or_else(|| Error(format!("llvm bitcode read: record {} is too short", r.code)))
}

/// A value in the module's (or a function's) value list.
#[derive(Clone, Debug)]
enum V {
    Global(String, Ty),
    /// a constant: its type and record, made into a value when used
    Const(Ty, Record),
    Local(String, Ty),
}

struct R {
    types: Vec<Ty>,
    named: BTreeMap<String, Option<Ty>>,
    strtab: Vec<u8>,
    groups: BTreeMap<u64, (u64, ParamAttrs)>,
    lists: Vec<Vec<u64>>,
    values: Vec<V>,
    /// constants made into values, by id
    made: BTreeMap<usize, TVal>,
}

pub fn read(bytes: &[u8]) -> Result<Module, Error> {
    let Some(bc) = payload(bytes) else { return err("not bitcode") };
    // the string table comes after the module: find it first
    let mut strtab = Vec::new();
    {
        let mut br = BitReader::new(bc, 4);
        while !br.at_end() {
            match br.next()? {
                Entry::Block(id) if id == STRTAB => {
                    br.enter(id)?;
                    loop {
                        match br.next()? {
                            Entry::Record(r) if r.code == 1 => strtab = r.blob.unwrap_or_default(),
                            Entry::End => break,
                            Entry::Block(_) => br.skip()?,
                            Entry::Record(_) => {}
                        }
                    }
                }
                Entry::Block(0) => br.enter(0)?,
                Entry::Block(_) => br.skip()?,
                _ => break,
            }
        }
    }
    let mut r = R { types: Vec::new(), named: BTreeMap::new(), strtab, groups: BTreeMap::new(), lists: Vec::new(), values: Vec::new(), made: BTreeMap::new() };
    let mut br = BitReader::new(bc, 4);
    while !br.at_end() {
        match br.next()? {
            Entry::Block(id) if id == MODULE => {
                br.enter(id)?;
                return r.module(&mut br);
            }
            Entry::Block(0) => br.enter(0)?,
            Entry::Block(_) => br.skip()?,
            _ => break,
        }
    }
    err("no module block")
}

/// A function record, until its body is read.
struct FnDecl {
    name: String,
    fty: Ty,
    proto: bool,
    linkage: Option<String>,
    attrs: u64,
    personality: u64,
}

impl R {
    fn ty(&self, id: u64) -> Result<Ty, Error> {
        self.types.get(id as usize).cloned().ok_or_else(|| Error(format!("llvm bitcode read: no type {id}")))
    }

    fn name(&self, r: &Record) -> Result<String, Error> {
        let (off, len) = (op(r, 0)? as usize, op(r, 1)? as usize);
        let b = self.strtab.get(off..off + len).ok_or_else(|| Error(String::from("llvm bitcode read: a name outside the string table")))?;
        Ok(String::from_utf8_lossy(b).into_owned())
    }

    #[allow(clippy::too_many_lines)]
    fn module(&mut self, br: &mut BitReader<'_>) -> Result<Module, Error> {
        let mut m = Module::default();
        let mut decls: Vec<FnDecl> = Vec::new();
        let mut globals: Vec<(Global, u64)> = Vec::new();
        let mut sections: Vec<String> = Vec::new();
        let mut bodies = 0usize;
        loop {
            match br.next()? {
                Entry::End => break,
                Entry::Block(id) => match id {
                    0 => br.enter(0)?,
                    TYPES => {
                        br.enter(id)?;
                        self.type_block(br)?;
                    }
                    PARAMATTR_GROUP => {
                        br.enter(id)?;
                        self.attr_groups(br)?;
                    }
                    PARAMATTR => {
                        br.enter(id)?;
                        while let Entry::Record(rec) = br.next()? {
                            if rec.code == 2 {
                                self.lists.push(rec.ops);
                            }
                        }
                    }
                    CONSTANTS => {
                        br.enter(id)?;
                        self.constants(br)?;
                    }
                    FUNCTION => {
                        // bodies come in the order of the defined functions
                        let defined: Vec<usize> = decls.iter().enumerate().filter(|(_, d)| !d.proto).map(|(i, _)| i).collect();
                        let Some(&k) = defined.get(bodies) else { return err("a function body without a function") };
                        bodies += 1;
                        br.enter(id)?;
                        let f = self.function(br, &decls[k]).map_err(|e| Error(format!("{} (in @{})", e.0, decls[k].name)))?;
                        m.functions.push(f);
                    }
                    _ => br.skip()?,
                },
                Entry::Record(rec) => match rec.code {
                    1 => {
                        if op(&rec, 0)? < 2 {
                            return err("bitcode before version 2 (names outside the string table) is not read");
                        }
                    }
                    2 => m.triple = Some(String::from_utf8_lossy(&chars(&rec.ops)).into_owned()),
                    3 => m.datalayout = Some(String::from_utf8_lossy(&chars(&rec.ops)).into_owned()),
                    5 => sections.push(String::from_utf8_lossy(&chars(&rec.ops)).into_owned()),
                    7 => {
                        let name = self.name(&rec)?;
                        let flags = op(&rec, 3)?;
                        let ty = if flags & 2 != 0 { self.ty(op(&rec, 2)?)? } else { return err("a global without an explicit type") };
                        let addr = (flags >> 2) as u32;
                        let align = rec.ops.get(6).copied().unwrap_or(0);
                        let section = rec.ops.get(7).copied().unwrap_or(0);
                        let g = Global {
                            name: name.clone(),
                            linkage: linkage_name(op(&rec, 5)?),
                            constant: flags & 1 != 0,
                            thread_local: rec.ops.get(9).copied().unwrap_or(0) != 0,
                            unnamed_addr: match rec.ops.get(10).copied().unwrap_or(0) {
                                1 => Some("unnamed_addr".into()),
                                2 => Some("local_unnamed_addr".into()),
                                _ => None,
                            },
                            dso_local: rec.ops.get(15).copied().unwrap_or(0) != 0,
                            ty,
                            init: None,
                            align: if align == 0 { None } else { Some(1u64 << (align - 1)) },
                            section: if section == 0 { None } else { sections.get(section as usize - 1).cloned() },
                        };
                        globals.push((g, op(&rec, 4)?));
                        self.values.push(V::Global(name, Ty::Ptr(addr)));
                    }
                    8 => {
                        let name = self.name(&rec)?;
                        let fty = self.ty(op(&rec, 2)?)?;
                        decls.push(FnDecl {
                            name: name.clone(),
                            fty,
                            proto: op(&rec, 4)? != 0,
                            linkage: linkage_name(op(&rec, 5)?),
                            attrs: op(&rec, 6)?,
                            personality: rec.ops.get(16).copied().unwrap_or(0),
                        });
                        self.values.push(V::Global(name, Ty::Ptr(rec.ops.get(18).copied().unwrap_or(0) as u32)));
                    }
                    9 | 14 => return err("aliases and ifuncs are not read"),
                    _ => {}
                },
            }
        }
        for (mut g, init) in globals {
            if init != 0 {
                g.init = Some(self.value(init as usize - 1)?.v);
            }
            m.globals.push(g);
        }
        // the declarations (and the bodies' functions, already read) in record order
        let mut defined = m.functions.into_iter();
        let mut fns = Vec::new();
        for d in &decls {
            if d.proto {
                fns.push(self.signature(d, Vec::new())?);
            } else if let Some(f) = defined.next() {
                fns.push(f);
            }
        }
        m.functions = fns;
        m.types = self.named.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        Ok(m)
    }

    fn type_block(&mut self, br: &mut BitReader<'_>) -> Result<(), Error> {
        // records first: a struct may name a type defined after it
        let mut recs: Vec<Record> = Vec::new();
        let mut names: Vec<Option<String>> = Vec::new();
        let mut pending: Option<String> = None;
        loop {
            match br.next()? {
                Entry::End => break,
                Entry::Block(_) => br.skip()?,
                Entry::Record(r) => match r.code {
                    1 => {}
                    19 => pending = Some(String::from_utf8_lossy(&chars(&r.ops)).into_owned()),
                    _ => {
                        names.push(if matches!(r.code, 6 | 20) { pending.take() } else { None });
                        recs.push(r);
                    }
                },
            }
        }
        let mut anon = 0;
        let mut out = Vec::new();
        for (r, name) in recs.iter().zip(&names) {
            let t = |i: usize| -> Result<Ty, Error> { type_of(&recs, &names, op(r, i)? as usize) };
            out.push(match r.code {
                6 | 20 => {
                    let n = match name {
                        Some(n) if !n.is_empty() => n.clone(),
                        _ => {
                            anon += 1;
                            format!("anon.{anon}")
                        }
                    };
                    let body = if r.code == 20 {
                        let mut fields = Vec::new();
                        for i in 1..r.ops.len() {
                            fields.push(t(i)?);
                        }
                        Some(Ty::Struct { packed: op(r, 0)? != 0, fields })
                    } else {
                        None
                    };
                    self.named.insert(n.clone(), body);
                    Ty::Named(n)
                }
                _ => type_of(&recs, &names, out.len())?,
            });
        }
        self.types = out;
        Ok(())
    }

    fn attr_groups(&mut self, br: &mut BitReader<'_>) -> Result<(), Error> {
        loop {
            let rec = match br.next()? {
                Entry::End => return Ok(()),
                Entry::Block(_) => {
                    br.skip()?;
                    continue;
                }
                Entry::Record(r) => r,
            };
            if rec.code != 3 {
                continue;
            }
            let (id, idx) = (op(&rec, 0)?, op(&rec, 1)?);
            let mut a = ParamAttrs::default();
            let mut i = 2;
            while i < rec.ops.len() {
                let kind = rec.ops[i];
                match kind {
                    0 => {
                        match rec.ops.get(i + 1) {
                            Some(24) => a.signext = true,
                            Some(34) => a.zeroext = true,
                            Some(5) => a.inreg = true,
                            Some(68) => a.noundef = true,
                            _ => {}
                        }
                        i += 2;
                    }
                    1 => {
                        if rec.ops.get(i + 1) == Some(&1) {
                            a.align = rec.ops.get(i + 2).copied();
                        }
                        i += 3;
                    }
                    3 | 4 => {
                        // a string key (and value), each ending in 0
                        i += 1;
                        while i < rec.ops.len() && rec.ops[i] != 0 {
                            i += 1;
                        }
                        i += 1;
                        if kind == 4 {
                            while i < rec.ops.len() && rec.ops[i] != 0 {
                                i += 1;
                            }
                            i += 1;
                        }
                    }
                    6 => {
                        let t = self.ty(*rec.ops.get(i + 2).unwrap_or(&0))?;
                        match rec.ops.get(i + 1) {
                            Some(29) => a.sret = Some(t),
                            Some(3) => a.byval = Some(t),
                            _ => {}
                        }
                        i += 3;
                    }
                    5 => i += 2,
                    7 => {
                        // a constant range: kind, width, then two values
                        let w = rec.ops.get(i + 2).copied().unwrap_or(0);
                        i += if w > 64 { 4 + 2 * ((w as usize).div_ceil(64)) } else { 5 };
                    }
                    8 => {
                        // a list of ranges
                        let n = rec.ops.get(i + 2).copied().unwrap_or(0) as usize;
                        let w = rec.ops.get(i + 3).copied().unwrap_or(0);
                        i += 4 + n * if w > 64 { 1 + 2 * ((w as usize).div_ceil(64)) } else { 2 };
                    }
                    _ => return err(format!("attribute encoding {kind}")),
                }
            }
            self.groups.insert(id, (idx, a));
        }
    }

    /// The parameter attributes of a function's attribute list `list` (1-based; 0: none).
    fn param_attrs(&self, list: u64, slot: u64) -> ParamAttrs {
        if list == 0 {
            return ParamAttrs::default();
        }
        let Some(gs) = self.lists.get(list as usize - 1) else { return ParamAttrs::default() };
        let mut out = ParamAttrs::default();
        for g in gs {
            if let Some((idx, a)) = self.groups.get(g)
                && *idx == slot
            {
                out = a.clone();
            }
        }
        out
    }

    fn signature(&self, d: &FnDecl, blocks: Vec<Block>) -> Result<Function, Error> {
        let Ty::Func { ret, params, vararg } = &d.fty else { return err(format!("@{}'s type is not a function type", d.name)) };
        let personality = if d.personality == 0 {
            None
        } else {
            match self.values.get(d.personality as usize - 1) {
                Some(V::Global(n, _)) => Some(n.clone()),
                _ => None,
            }
        };
        Ok(Function {
            name: d.name.clone(),
            linkage: d.linkage.clone(),
            ret: (**ret).clone(),
            ret_attrs: self.param_attrs(d.attrs, 0),
            params: params.iter().enumerate().map(|(i, t)| Param { ty: t.clone(), attrs: self.param_attrs(d.attrs, i as u64 + 1), name: None }).collect(),
            vararg: *vararg,
            personality,
            blocks,
        })
    }

    fn constants(&mut self, br: &mut BitReader<'_>) -> Result<(), Error> {
        let mut cur = Ty::Int(32);
        loop {
            match br.next()? {
                Entry::End => return Ok(()),
                Entry::Block(_) => br.skip()?,
                Entry::Record(r) => {
                    if r.code == 1 {
                        cur = self.ty(op(&r, 0)?)?;
                    } else {
                        self.values.push(V::Const(cur.clone(), r));
                    }
                }
            }
        }
    }

    /// Value `id` as a typed operand.
    fn value(&mut self, id: usize) -> Result<TVal, Error> {
        if let Some(v) = self.made.get(&id) {
            return Ok(v.clone());
        }
        let Some(entry) = self.values.get(id).cloned() else { return err(format!("no value {id}")) };
        let tv = match entry {
            V::Global(n, t) => TVal { ty: t, v: Val::Global(n) },
            V::Local(n, t) => TVal { ty: t, v: Val::Local(n) },
            V::Const(t, r) => {
                let v = self.constant(&t, &r)?;
                TVal { ty: t, v }
            }
        };
        self.made.insert(id, tv.clone());
        Ok(tv)
    }

    #[allow(clippy::too_many_lines)]
    fn constant(&mut self, t: &Ty, r: &Record) -> Result<Val, Error> {
        let elems = |me: &R, t: &Ty| -> Vec<Ty> {
            match super::resolve(t, &me.named) {
                Ty::Struct { fields, .. } => fields.clone(),
                Ty::Array(n, e) => vec![(**e).clone(); *n as usize],
                Ty::Vector { n, elem, .. } => vec![(**elem).clone(); *n as usize],
                _ => Vec::new(),
            }
        };
        Ok(match r.code {
            2 => match t {
                Ty::Ptr(_) => Val::Null,
                Ty::Token => Val::None,
                Ty::Int(_) => Val::Int("0".into()),
                _ => Val::Zero,
            },
            3 => Val::Undef,
            26 => Val::Poison,
            4 => {
                let v = unsigned_to_signed(op(r, 0)?);
                match t {
                    Ty::Int(n) if *n < 64 => {
                        // as written by LLVM: sign-extended; print it as the type's signed value
                        let m = 1i128 << n;
                        let u = i128::from(v).rem_euclid(m);
                        Val::Int((if u >= m / 2 { u - m } else { u }).to_string())
                    }
                    _ => Val::Int(v.to_string()),
                }
            }
            5 => {
                let mut acc: i128 = 0;
                for (k, w) in r.ops.iter().enumerate().take(2) {
                    let w = unsigned_to_signed(*w) as u64;
                    acc |= i128::from(w) << (64 * k);
                }
                if r.ops.len() == 1 && (unsigned_to_signed(r.ops[0])) < 0 {
                    acc = i128::from(unsigned_to_signed(r.ops[0]));
                }
                Val::Int(acc.to_string())
            }
            6 => Val::Float(float_text(t, &r.ops)?),
            7 => {
                let tys = elems(self, t);
                let mut items = Vec::new();
                for &id in &r.ops {
                    items.push(self.value(id as usize)?);
                }
                let _ = tys;
                match super::resolve(t, &self.named) {
                    Ty::Struct { .. } => Val::Struct(items),
                    Ty::Vector { .. } => Val::Vector(items),
                    _ => Val::Array(items),
                }
            }
            8 => Val::Str(chars(&r.ops)),
            9 => {
                let mut b = chars(&r.ops);
                b.push(0);
                Val::Str(b)
            }
            22 => {
                let tys = elems(self, t);
                let et = tys.first().cloned().unwrap_or(Ty::Int(8));
                let mut items = Vec::new();
                for &w in &r.ops {
                    let v = match &et {
                        Ty::Int(n) => {
                            let x = if *n < 64 { ((w << (64 - n)) as i64) >> (64 - n) } else { w as i64 };
                            Val::Int(x.to_string())
                        }
                        _ => Val::Float(float_text(&et, &[w])?),
                    };
                    items.push(TVal { ty: et.clone(), v });
                }
                if matches!(t, Ty::Vector { .. }) { Val::Vector(items) } else { Val::Array(items) }
            }
            10 => {
                let a = self.value(op(r, 1)? as usize)?;
                let b = self.value(op(r, 2)? as usize)?;
                let opc = op(r, 0)? as usize;
                let Some(&(i, f)) = BINOPS.get(opc) else { return err(format!("constant binary operator {opc}")) };
                Val::Expr(Box::new(CExpr::Bin { op: String::from(if is_fp(&a.ty) && !f.is_empty() { f } else { i }), a, b }))
            }
            11 => {
                let opc = op(r, 0)? as usize;
                let v = self.value(op(r, 2)? as usize)?;
                let Some(&name) = CASTS.get(opc) else { return err(format!("constant cast {opc}")) };
                Val::Expr(Box::new(CExpr::Cast { op: String::from(name), v, to: t.clone() }))
            }
            12 | 20 | 24 | 31 | 32 => {
                let mut i = 0;
                let explicit = matches!(r.code, 24 | 31 | 32) || r.ops.len() % 2 == 1;
                let elem = if explicit {
                    i += 1;
                    Some(self.ty(op(r, 0)?)?)
                } else {
                    None
                };
                let mut flags = if r.code == 20 { 1 } else { 0 };
                match r.code {
                    24 | 32 => {
                        flags = op(r, i)? & 1;
                        i += 1;
                    }
                    31 => {
                        flags = op(r, i)? & 1;
                        let w = op(r, i + 1)?;
                        i += 2 + if w > 64 { 1 + 2 * (w as usize).div_ceil(64) } else { 2 };
                    }
                    _ => {}
                }
                let mut parts = Vec::new();
                while i + 1 < r.ops.len() {
                    parts.push(self.value(r.ops[i + 1] as usize)?);
                    i += 2;
                }
                if parts.is_empty() {
                    return err("a constant GEP without operands");
                }
                let base = parts.remove(0);
                let Some(elem) = elem else { return err("a constant GEP without its element type") };
                Val::Expr(Box::new(CExpr::Gep { inbounds: flags & 1 != 0, elem, base, idx: parts }))
            }
            17 => {
                let a = self.value(op(r, 1)? as usize)?;
                let b = self.value(op(r, 2)? as usize)?;
                let p = op(r, 3)? as usize;
                let (opn, pred) = if p < 16 { ("fcmp", FCMP[p]) } else { ("icmp", *ICMP.get(p - 32).unwrap_or(&"eq")) };
                Val::Expr(Box::new(CExpr::Cmp { op: opn.into(), pred: pred.into(), a, b }))
            }
            27 | 29 => self.value(op(r, 1)? as usize)?.v,
            30 => {
                let flags = op(r, 1)?;
                let n = op(r, 2)? as usize;
                let asm = chars(&r.ops[3..3 + n]);
                let m = op(r, 3 + n)? as usize;
                let constraints = chars(&r.ops[4 + n..4 + n + m]);
                Val::Asm { asm, constraints, side_effects: flags & 1 != 0, align_stack: flags & 2 != 0, intel: flags & 4 != 0 }
            }
            c => return err(format!("constant record {c}")),
        })
    }

    #[allow(clippy::too_many_lines, unused_assignments)]
    fn function(&mut self, br: &mut BitReader<'_>, d: &FnDecl) -> Result<Function, Error> {
        let module_values = self.values.len();
        let made = self.made.clone();
        let Ty::Func { params, .. } = &d.fty else { return err("a body for a non-function") };
        let mut names = Vec::new();
        for t in params.clone() {
            let n = format!("v{}", self.values.len());
            names.push(n.clone());
            self.values.push(V::Local(n, t));
        }
        let mut nblocks = 0usize;
        let mut blocks: Vec<Block> = Vec::new();
        let mut insts: Vec<Inst> = Vec::new();
        let bb = |b: u64| format!("bb{b}");
        loop {
            let rec = match br.next()? {
                Entry::End => break,
                Entry::Block(id) => {
                    if id == CONSTANTS {
                        br.enter(id)?;
                        self.constants(br)?;
                    } else {
                        br.skip()?;
                    }
                    continue;
                }
                Entry::Record(r) => r,
            };
            let inst = self.values.len() as u64;
            let mut at = 0usize;
            // operand readers: relative ids, a type after a forward reference
            macro_rules! vt {
                () => {{
                    let rel = op(&rec, at)? as u32;
                    at += 1;
                    let id = (inst as u32).wrapping_sub(rel) as u64;
                    if id >= inst {
                        let t = self.ty(op(&rec, at)?)?;
                        at += 1;
                        TVal { ty: t, v: Val::Local(format!("v{id}")) }
                    } else {
                        self.value(id as usize)?
                    }
                }};
            }
            macro_rules! v {
                ($t:expr) => {{
                    let t: Ty = $t;
                    let rel = op(&rec, at)? as u32;
                    at += 1;
                    let id = (inst as u32).wrapping_sub(rel) as u64;
                    if id >= inst { TVal { ty: t, v: Val::Local(format!("v{id}")) } } else { self.value(id as usize)? }
                }};
            }
            let kind = match rec.code {
                1 => {
                    nblocks = op(&rec, 0)? as usize;
                    continue;
                }
                10 => Kind::Ret(if rec.ops.is_empty() { None } else { Some(vt!()) }),
                11 => {
                    if rec.ops.len() == 1 {
                        Kind::Br(bb(op(&rec, 0)?))
                    } else {
                        at = 2;
                        let c = v!(Ty::Int(1));
                        Kind::CondBr(c, bb(op(&rec, 0)?), bb(op(&rec, 1)?))
                    }
                }
                12 => {
                    let t = self.ty(op(&rec, 0)?)?;
                    at = 1;
                    let c = v!(t.clone());
                    let def = bb(op(&rec, 2)?);
                    let mut cases = Vec::new();
                    let mut i = 3;
                    while i + 1 < rec.ops.len() {
                        let cv = self.value(rec.ops[i] as usize)?;
                        cases.push((cv, bb(rec.ops[i + 1])));
                        i += 2;
                    }
                    Kind::Switch(c, def, cases)
                }
                15 => Kind::Unreachable,
                39 => Kind::Resume(vt!()),
                2 => {
                    let a = vt!();
                    let b = v!(a.ty.clone());
                    let opc = op(&rec, at)? as usize;
                    let Some(&(i, f)) = BINOPS.get(opc) else { return err(format!("binary operator {opc}")) };
                    Kind::Bin { op: String::from(if is_fp(&a.ty) && !f.is_empty() { f } else { i }), a, b: b.v }
                }
                56 => Kind::FNeg(vt!()),
                3 => {
                    let v = vt!();
                    let to = self.ty(op(&rec, at)?)?;
                    let opc = op(&rec, at + 1)? as usize;
                    let Some(&name) = CASTS.get(opc) else { return err(format!("cast {opc}")) };
                    Kind::Cast { op: name.into(), v, to }
                }
                9 | 28 => {
                    let a = vt!();
                    let b = v!(a.ty.clone());
                    let p = op(&rec, at)? as usize;
                    if p < 16 { Kind::FCmp { pred: FCMP[p].into(), a, b: b.v } } else { Kind::ICmp { pred: ICMP.get(p - 32).copied().unwrap_or("eq").into(), a, b: b.v } }
                }
                29 => {
                    let a = vt!();
                    let b = v!(a.ty.clone());
                    let c = vt!();
                    Kind::Select(c, a, b)
                }
                19 => {
                    let packed = op(&rec, 3)?;
                    let ty = self.ty(op(&rec, 0)?)?;
                    let count = self.value(op(&rec, 2)? as usize)?;
                    let a = (packed & 31) | ((packed >> 8) & 7) << 5;
                    Kind::Alloca { ty, count: Some(count), align: if a == 0 { None } else { Some(1u64 << (a - 1)) } }
                }
                20 | 41 => {
                    let ptr = vt!();
                    let ty = self.ty(op(&rec, at)?)?;
                    let a = op(&rec, at + 1)?;
                    let volatile = op(&rec, at + 2)? != 0;
                    let atomic = if rec.code == 41 { Some(ordering(op(&rec, at + 3)?)) } else { None };
                    Kind::Load { ty, ptr, align: if a == 0 { None } else { Some(1u64 << (a - 1)) }, volatile, atomic }
                }
                44 | 45 => {
                    let ptr = vt!();
                    let v = vt!();
                    let a = op(&rec, at)?;
                    let volatile = op(&rec, at + 1)? != 0;
                    let atomic = if rec.code == 45 { Some(ordering(op(&rec, at + 2)?)) } else { None };
                    Kind::Store { v, ptr, align: if a == 0 { None } else { Some(1u64 << (a - 1)) }, volatile, atomic }
                }
                43 => {
                    let flags = op(&rec, 0)?;
                    let elem = self.ty(op(&rec, 1)?)?;
                    at = 2;
                    let base = vt!();
                    let mut idx = Vec::new();
                    while at < rec.ops.len() {
                        idx.push(vt!());
                    }
                    Kind::Gep { inbounds: flags & 1 != 0, elem, base, idx }
                }
                34 | 13 => {
                    let cc = op(&rec, 1)?;
                    at = 2;
                    let (mut normal, mut unwind) = (String::new(), String::new());
                    if rec.code == 13 {
                        normal = bb(op(&rec, 2)?);
                        unwind = bb(op(&rec, 3)?);
                        at = 4;
                    } else if cc & (1 << 17) != 0 {
                        at += 1;
                    }
                    let explicit = if rec.code == 13 { cc & (1 << 13) != 0 } else { cc & (1 << 15) != 0 };
                    if !explicit {
                        return err("a call without its function type");
                    }
                    let fty = self.ty(op(&rec, at)?)?;
                    at += 1;
                    let callee = vt!();
                    let Ty::Func { ret, params, .. } = fty.clone() else { return err("a call's type is not a function type") };
                    let mut args = Vec::new();
                    for p in &params {
                        args.push(v!(p.clone()));
                    }
                    while at < rec.ops.len() {
                        args.push(vt!());
                    }
                    if rec.code == 13 {
                        Kind::Invoke { ret: *ret, fty: Some(fty), callee: callee.v, args, normal, unwind, attrs: Default::default() }
                    } else {
                        let tail = if cc & (1 << 14) != 0 {
                            Some("musttail".into())
                        } else if cc & 1 != 0 {
                            Some("tail".into())
                        } else if cc & (1 << 16) != 0 {
                            Some("notail".into())
                        } else {
                            None
                        };
                        Kind::Call { ret: *ret, fty: Some(fty), callee: callee.v, args, tail, attrs: Default::default() }
                    }
                }
                47 => {
                    let ty = self.ty(op(&rec, 0)?)?;
                    let cleanup = op(&rec, 1)? != 0;
                    let n = op(&rec, 2)?;
                    at = 3;
                    let mut clauses = Vec::new();
                    for _ in 0..n {
                        let catch = op(&rec, at)? == 0;
                        at += 1;
                        clauses.push((catch, vt!()));
                    }
                    Kind::LandingPad { ty, cleanup, clauses }
                }
                16 => {
                    let ty = self.ty(op(&rec, 0)?)?;
                    let mut incoming = Vec::new();
                    let mut i = 1;
                    while i + 1 < rec.ops.len() {
                        let rel = unsigned_to_signed(rec.ops[i]);
                        let id = (inst as i64 - rel) as u64;
                        let v = if id >= inst { Val::Local(format!("v{id}")) } else { self.value(id as usize)?.v };
                        incoming.push((v, bb(rec.ops[i + 1])));
                        i += 2;
                    }
                    Kind::Phi { ty, incoming }
                }
                26 => {
                    let a = vt!();
                    let idx = rec.ops[at..].iter().map(|&i| i as u32).collect();
                    Kind::ExtractValue(a, idx)
                }
                27 => {
                    let a = vt!();
                    let e = vt!();
                    let idx = rec.ops[at..].iter().map(|&i| i as u32).collect();
                    Kind::InsertValue(a, e, idx)
                }
                6 => {
                    let x = vt!();
                    let k = vt!();
                    Kind::ExtractElement(x, k)
                }
                7 => {
                    let x = vt!();
                    let et = match &x.ty {
                        Ty::Vector { elem, .. } => (**elem).clone(),
                        t => t.clone(),
                    };
                    let e = v!(et);
                    let k = vt!();
                    Kind::InsertElement(x, e, k)
                }
                8 => {
                    let a = vt!();
                    let b = v!(a.ty.clone());
                    let m = v!(Ty::Int(32));
                    let n = match &m.ty {
                        Ty::Vector { n, .. } => *n as usize,
                        _ => 0,
                    };
                    let mask = match &m.v {
                        Val::Zero => vec![0; n],
                        Val::Vector(items) | Val::Array(items) => items
                            .iter()
                            .map(|i| match &i.v {
                                Val::Int(s) => s.parse().unwrap_or(-1),
                                _ => -1,
                            })
                            .collect(),
                        Val::Undef | Val::Poison => vec![-1; n],
                        _ => return err("a shuffle mask that is not a constant"),
                    };
                    Kind::ShuffleVector(a, b, mask)
                }
                58 => Kind::Freeze(vt!()),
                23 => {
                    let t = self.ty(op(&rec, 0)?)?;
                    at = 1;
                    let x = v!(t);
                    let rt = self.ty(op(&rec, at)?)?;
                    Kind::VaArg(x, rt)
                }
                59 => {
                    let ptr = vt!();
                    let v = vt!();
                    let k = op(&rec, at)? as usize;
                    let Some(&name) = RMW.get(k) else { return err(format!("atomicrmw {k}")) };
                    let volatile = op(&rec, at + 1)? != 0;
                    let o = ordering(op(&rec, at + 2)?);
                    let a = rec.ops.get(at + 4).copied().unwrap_or(0);
                    Kind::AtomicRmw { op: name.into(), ptr, v, ordering: o, align: if a == 0 { None } else { Some(1u64 << (a - 1)) }, volatile }
                }
                46 => {
                    let ptr = vt!();
                    let cmp = vt!();
                    let new = v!(cmp.ty.clone());
                    let volatile = op(&rec, at)? != 0;
                    let success = ordering(op(&rec, at + 1)?);
                    let failure = ordering(op(&rec, at + 3)?);
                    let weak = rec.ops.get(at + 4).copied().unwrap_or(0) != 0;
                    let a = rec.ops.get(at + 5).copied().unwrap_or(0);
                    Kind::CmpXchg { ptr, cmp, new, success, failure, weak, align: if a == 0 { None } else { Some(1u64 << (a - 1)) }, volatile }
                }
                36 => Kind::Fence(ordering(op(&rec, 0)?)),
                // debug locations, operand bundles, block address users, debug records
                33 | 35 | 55 | 60 | 61 | 62 | 63 | 64 | 65 => continue,
                c => return err(format!("instruction record {c}")),
            };
            let result = result_ty(&kind, &self.named).map(|t| {
                let n = format!("v{inst}");
                self.values.push(V::Local(n.clone(), t));
                n
            });
            let term = matches!(kind, Kind::Ret(_) | Kind::Br(_) | Kind::CondBr(..) | Kind::Switch(..) | Kind::Unreachable | Kind::Resume(_) | Kind::Invoke { .. });
            insts.push(Inst { result, kind });
            if term {
                blocks.push(Block { name: bb(blocks.len() as u64), insts: core::mem::take(&mut insts) });
            }
        }
        if blocks.len() != nblocks {
            return err(format!("{} blocks declared, {} read", nblocks, blocks.len()));
        }
        // the function's values go; the module's stay
        self.values.truncate(module_values);
        self.made = made;
        let mut f = self.signature(d, blocks)?;
        for (p, n) in f.params.iter_mut().zip(names) {
            p.name = Some(n);
        }
        Ok(f)
    }
}

fn ordering(c: u64) -> String {
    String::from(ORDERINGS.get(c as usize).copied().filter(|s| !s.is_empty()).unwrap_or("seq_cst"))
}

/// A type from the type records, named structs as their names.
fn type_of(recs: &[Record], names: &[Option<String>], id: usize) -> Result<Ty, Error> {
    let Some(r) = recs.get(id) else { return err(format!("no type {id}")) };
    let t = |i: usize| -> Result<Ty, Error> { type_of(recs, names, op(r, i)? as usize) };
    Ok(match r.code {
        2 => Ty::Void,
        3 => Ty::Float,
        4 => Ty::Double,
        5 => Ty::Label,
        7 => Ty::Int(op(r, 0)? as u32),
        10 => Ty::Half,
        11 => Ty::Array(op(r, 0)?, Box::new(t(1)?)),
        12 => Ty::Vector { n: op(r, 0)? as u32, scalable: r.ops.get(2).copied().unwrap_or(0) != 0, elem: Box::new(t(1)?) },
        13 => Ty::Fp80,
        14 => Ty::Fp128,
        16 => Ty::Metadata,
        18 => {
            let mut fields = Vec::new();
            for i in 1..r.ops.len() {
                fields.push(t(i)?);
            }
            Ty::Struct { packed: op(r, 0)? != 0, fields }
        }
        6 | 20 => {
            // named: the name the type block gave it
            let anon_before = names[..id].iter().zip(recs).filter(|(n, r)| matches!(r.code, 6 | 20) && n.as_deref().is_none_or(str::is_empty)).count();
            match &names[id] {
                Some(n) if !n.is_empty() => Ty::Named(n.clone()),
                _ => Ty::Named(format!("anon.{}", anon_before + 1)),
            }
        }
        21 => {
            let mut params = Vec::new();
            for i in 2..r.ops.len() {
                params.push(t(i)?);
            }
            Ty::Func { ret: Box::new(t(1)?), params, vararg: op(r, 0)? != 0 }
        }
        22 => Ty::Token,
        23 => Ty::BFloat,
        25 => Ty::Ptr(r.ops.first().copied().unwrap_or(0) as u32),
        8 => Ty::Ptr(r.ops.get(1).copied().unwrap_or(0) as u32),
        c => return err(format!("type record {c}")),
    })
}

/// A float constant's bits as LLVM writes them in text.
fn float_text(t: &Ty, ops: &[u64]) -> Result<String, Error> {
    let w = |i: usize| ops.get(i).copied().ok_or_else(|| Error(String::from("llvm bitcode read: a short float record")));
    Ok(match t {
        Ty::Double => format!("0x{:016X}", w(0)?),
        Ty::Float => format!("0x{:016X}", f64::from(f32::from_bits(w(0)? as u32)).to_bits()),
        Ty::Half => format!("0xH{:04X}", w(0)? as u16),
        Ty::BFloat => format!("0xR{:04X}", w(0)? as u16),
        Ty::Fp80 => {
            let (a, b) = (w(0)?, w(1)?);
            let man = (b & 0xFFFF) | (a << 16);
            let se = a >> 48;
            format!("0xK{se:04X}{man:016X}")
        }
        Ty::Fp128 => format!("0xL{:016X}{:016X}", w(0)?, w(1)?),
        other => return err(format!("a float of type {other}")),
    })
}
