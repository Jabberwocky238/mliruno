//! A module as bitcode. Records are gathered into a tree first, so the type table (which comes
//! first in the module) holds every type the rest refers to; then the tree is written out.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::Error;

use super::bits::{BitWriter, signed};
use super::{BINOPS, CASTS, CONSTANTS, FCMP, FUNCTION, ICMP, IDENTIFICATION, MODULE, PARAMATTR, PARAMATTR_GROUP, RMW, STRTAB, TYPES, linkage_code, ordering_code, result_ty};
use crate::types::llvmir::import::float_hex;
use crate::types::llvmir::parse::{CExpr, Function, Kind, Module, ParamAttrs, TVal, Ty, Val};

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm bitcode write: {}", msg.into())))
}

enum Item {
    Block(u64, Vec<Item>),
    Rec(u64, Vec<u64>),
    Blob(u64, Vec<u8>),
}

fn emit(w: &mut BitWriter, items: &[Item]) {
    for it in items {
        match it {
            Item::Block(id, inner) => {
                w.enter(*id, 4);
                emit(w, inner);
                w.exit();
            }
            Item::Rec(code, ops) => w.record(*code, ops),
            Item::Blob(code, data) => w.blob(*code, data),
        }
    }
}

struct W<'m> {
    m: &'m Module,
    named: BTreeMap<String, Option<Ty>>,
    types: Vec<Ty>,
    type_ids: BTreeMap<String, u64>,
    globals: BTreeMap<String, u64>,
    groups: Vec<(u64, ParamAttrs)>,
    lists: Vec<Vec<u64>>,
}

/// A table of constants: their ids (from `base`) and records, in order.
struct Consts {
    base: u64,
    ids: BTreeMap<String, u64>,
    list: Vec<TVal>,
}

impl Consts {
    fn key(tv: &TVal) -> String {
        format!("{:?}|{:?}", tv.ty, tv.v)
    }
}

pub fn write(m: &Module) -> Result<Vec<u8>, Error> {
    let named: BTreeMap<String, Option<Ty>> = m.types.iter().cloned().collect();
    let mut w = W { m, named, types: Vec::new(), type_ids: BTreeMap::new(), globals: BTreeMap::new(), groups: Vec::new(), lists: Vec::new() };
    w.module()
}

impl W<'_> {
    fn ty(&mut self, t: &Ty) -> u64 {
        let key = format!("{t:?}");
        if let Some(&id) = self.type_ids.get(&key) {
            return id;
        }
        match t {
            Ty::Array(_, e) | Ty::Vector { elem: e, .. } => {
                self.ty(e);
            }
            Ty::Struct { fields, .. } => {
                for f in fields {
                    self.ty(f);
                }
            }
            Ty::Named(n) => {
                if let Some(Some(Ty::Struct { fields, .. })) = self.named.get(n).cloned() {
                    for f in &fields {
                        self.ty(f);
                    }
                }
            }
            Ty::Func { ret, params, .. } => {
                self.ty(ret);
                for p in params {
                    self.ty(p);
                }
            }
            _ => {}
        }
        // a struct's fields may have named it already
        if let Some(&id) = self.type_ids.get(&key) {
            return id;
        }
        let id = self.types.len() as u64;
        self.types.push(t.clone());
        self.type_ids.insert(key, id);
        id
    }

    fn type_block(&mut self) -> Item {
        let mut recs = vec![Item::Rec(1, vec![self.types.len() as u64])];
        let types = self.types.clone();
        for t in &types {
            let id = |w: &Self, t: &Ty| w.type_ids[&format!("{t:?}")];
            let item = match t {
                Ty::Void => Item::Rec(2, vec![]),
                Ty::Float => Item::Rec(3, vec![]),
                Ty::Double => Item::Rec(4, vec![]),
                Ty::Label => Item::Rec(5, vec![]),
                Ty::Int(n) => Item::Rec(7, vec![u64::from(*n)]),
                Ty::Half => Item::Rec(10, vec![]),
                Ty::Array(n, e) => Item::Rec(11, vec![*n, id(self, e)]),
                Ty::Vector { n, scalable, elem } => {
                    let mut v = vec![u64::from(*n), id(self, elem)];
                    if *scalable {
                        v.push(1);
                    }
                    Item::Rec(12, v)
                }
                Ty::Fp80 => Item::Rec(13, vec![]),
                Ty::Fp128 => Item::Rec(14, vec![]),
                Ty::Metadata => Item::Rec(16, vec![]),
                Ty::Struct { packed, fields } => {
                    let mut v = vec![u64::from(*packed)];
                    v.extend(fields.iter().map(|f| id(self, f)));
                    Item::Rec(18, v)
                }
                Ty::Named(n) => {
                    recs.push(Item::Rec(19, n.bytes().map(u64::from).collect()));
                    match self.named.get(n) {
                        Some(Some(Ty::Struct { packed, fields })) => {
                            let mut v = vec![u64::from(*packed)];
                            v.extend(fields.iter().map(|f| id(self, f)));
                            Item::Rec(20, v)
                        }
                        _ => Item::Rec(6, vec![]),
                    }
                }
                Ty::Func { ret, params, vararg } => {
                    let mut v = vec![u64::from(*vararg), id(self, ret)];
                    v.extend(params.iter().map(|p| id(self, p)));
                    Item::Rec(21, v)
                }
                Ty::Token => Item::Rec(22, vec![]),
                Ty::BFloat => Item::Rec(23, vec![]),
                Ty::Ptr(a) => Item::Rec(25, vec![u64::from(*a)]),
            };
            recs.push(item);
        }
        Item::Block(TYPES, recs)
    }

    /// The attribute list of a function (0: none), its groups registered.
    fn attr_list(&mut self, f: &Function) -> u64 {
        let mut slots: Vec<(u64, &ParamAttrs)> = vec![(0, &f.ret_attrs)];
        for (i, p) in f.params.iter().enumerate() {
            slots.push((i as u64 + 1, &p.attrs));
        }
        let mut list = Vec::new();
        for (idx, a) in slots {
            if *a == ParamAttrs::default() {
                continue;
            }
            let g = match self.groups.iter().position(|(i, g)| *i == idx && g == a) {
                Some(g) => g,
                None => {
                    self.groups.push((idx, a.clone()));
                    self.groups.len() - 1
                }
            };
            list.push(g as u64 + 1);
        }
        if list.is_empty() {
            return 0;
        }
        match self.lists.iter().position(|l| *l == list) {
            Some(i) => i as u64 + 1,
            None => {
                self.lists.push(list);
                self.lists.len() as u64
            }
        }
    }

    fn attr_blocks(&mut self) -> Vec<Item> {
        if self.groups.is_empty() {
            return Vec::new();
        }
        let mut recs = Vec::new();
        let groups = self.groups.clone();
        for (k, (idx, a)) in groups.iter().enumerate() {
            let mut v = vec![k as u64 + 1, *idx];
            for (on, kind) in [(a.signext, 24), (a.zeroext, 34), (a.inreg, 5), (a.noundef, 68)] {
                if on {
                    v.extend([0, kind]);
                }
            }
            if let Some(t) = &a.sret {
                let id = self.ty(t);
                v.extend([6, 29, id]);
            }
            if let Some(t) = &a.byval {
                let id = self.ty(t);
                v.extend([6, 3, id]);
            }
            if let Some(al) = a.align {
                v.extend([1, 1, al]);
            }
            recs.push(Item::Rec(3, v));
        }
        let lists = self.lists.iter().map(|l| Item::Rec(2, l.clone())).collect();
        vec![Item::Block(PARAMATTR_GROUP, recs), Item::Block(PARAMATTR, lists)]
    }

    fn module(&mut self) -> Result<Vec<u8>, Error> {
        let m = self.m;
        let mut strtab: Vec<u8> = Vec::new();
        let mut gid = 0u64;
        for g in &m.globals {
            self.globals.insert(g.name.clone(), gid);
            gid += 1;
        }
        for f in &m.functions {
            self.globals.insert(f.name.clone(), gid);
            gid += 1;
        }
        let mut body: Vec<Item> = Vec::new();
        if let Some(t) = &m.triple {
            body.push(Item::Rec(2, t.bytes().map(u64::from).collect()));
        }
        if let Some(d) = &m.datalayout {
            body.push(Item::Rec(3, d.bytes().map(u64::from).collect()));
        }
        let mut sections: Vec<String> = Vec::new();
        for s in m.globals.iter().filter_map(|g| g.section.clone()) {
            if !sections.contains(&s) {
                body.push(Item::Rec(5, s.bytes().map(u64::from).collect()));
                sections.push(s);
            }
        }
        // the global initializers: module-level constants
        let mut mc = Consts { base: gid, ids: BTreeMap::new(), list: Vec::new() };
        let mut inits = Vec::new();
        for g in &m.globals {
            inits.push(match &g.init {
                Some(v) => Some(self.constant(&TVal { ty: g.ty.clone(), v: v.clone() }, &mut mc)?),
                None => None,
            });
        }
        for (g, init) in m.globals.iter().zip(&inits) {
            let off = strtab.len() as u64;
            strtab.extend(g.name.as_bytes());
            let t = self.ty(&g.ty);
            let unnamed = match g.unnamed_addr.as_deref() {
                Some("unnamed_addr") => 1,
                Some("local_unnamed_addr") => 2,
                _ => 0,
            };
            let section = g.section.as_ref().and_then(|s| sections.iter().position(|x| x == s)).map_or(0, |i| i as u64 + 1);
            body.push(Item::Rec(
                7,
                vec![off, g.name.len() as u64, t, 2 | u64::from(g.constant), init.map_or(0, |i| i + 1), linkage_code(g.linkage.as_deref()), align_code(g.align), section, 0, u64::from(g.thread_local), unnamed, 0, 0, 0, 0, u64::from(g.dso_local)],
            ));
        }
        for f in &m.functions {
            let off = strtab.len() as u64;
            strtab.extend(f.name.as_bytes());
            let fty = Ty::Func { ret: alloc::boxed::Box::new(f.ret.clone()), params: f.params.iter().map(|p| p.ty.clone()).collect(), vararg: f.vararg };
            let t = self.ty(&fty);
            let attrs = self.attr_list(f);
            let pers = match &f.personality {
                Some(p) => self.globals.get(p).map_or(0, |id| id + 1),
                None => 0,
            };
            body.push(Item::Rec(8, vec![off, f.name.len() as u64, t, 0, u64::from(f.blocks.is_empty()), linkage_code(f.linkage.as_deref()), attrs, 0, 0, 0, 0, 0, 0, 0, 0, 0, pers, 0, 0]));
        }
        if !mc.list.is_empty() {
            body.push(self.const_block(&mc)?);
        }
        let first_local = mc.base + mc.list.len() as u64;
        for f in &m.functions {
            if !f.blocks.is_empty() {
                let b = self.function(f, first_local).map_err(|e| Error(format!("{} (in @{})", e.0, f.name)))?;
                body.push(b);
            }
        }
        // the attribute groups name types: the type table comes first
        let attrs = self.attr_blocks();
        let mut module = vec![Item::Rec(1, vec![2]), self.type_block()];
        module.extend(attrs);
        module.extend(body);
        let top = vec![
            Item::Block(IDENTIFICATION, vec![Item::Rec(1, b"mliruno".iter().map(|&c| u64::from(c)).collect()), Item::Rec(2, vec![0])]),
            Item::Block(MODULE, module),
            Item::Block(STRTAB, vec![Item::Blob(1, strtab)]),
        ];
        let mut bw = BitWriter::new();
        bw.bytes(b"BC\xC0\xDE");
        emit(&mut bw, &top);
        Ok(bw.finish())
    }

    /// The id of the constant `tv` (its parts first), added to `c` if new; globals are their own.
    fn constant(&mut self, tv: &TVal, c: &mut Consts) -> Result<u64, Error> {
        if let Val::Global(g) = &tv.v {
            return self.globals.get(g).copied().ok_or_else(|| Error(format!("llvm bitcode write: no global @{g}")));
        }
        let key = Consts::key(tv);
        if let Some(&id) = c.ids.get(&key) {
            return Ok(id);
        }
        self.ty(&tv.ty);
        match &tv.v {
            Val::Array(items) | Val::Struct(items) | Val::Vector(items) => {
                for it in items {
                    self.constant(it, c)?;
                }
            }
            Val::Expr(e) => match &**e {
                CExpr::Gep { elem, base, idx, .. } => {
                    self.ty(elem);
                    self.constant(base, c)?;
                    for i in idx {
                        self.constant(i, c)?;
                    }
                }
                CExpr::Cast { v, to, .. } => {
                    self.ty(to);
                    self.constant(v, c)?;
                }
                CExpr::Bin { a, b, .. } | CExpr::Cmp { a, b, .. } => {
                    self.constant(a, c)?;
                    self.constant(b, c)?;
                }
            },
            Val::Local(n) => return err(format!("%{n} is not a constant")),
            Val::Metadata => return err("metadata operands are not written"),
            _ => {}
        }
        let id = c.base + c.list.len() as u64;
        c.ids.insert(key, id);
        c.list.push(tv.clone());
        Ok(id)
    }

    fn const_block(&mut self, c: &Consts) -> Result<Item, Error> {
        let mut recs = Vec::new();
        let mut cur: Option<u64> = None;
        for tv in &c.list {
            let set_ty = if matches!(tv.v, Val::Asm { .. }) { Ty::Ptr(0) } else { tv.ty.clone() };
            let t = self.ty(&set_ty);
            if cur != Some(t) {
                recs.push(Item::Rec(1, vec![t]));
                cur = Some(t);
            }
            let id = |w: &mut Self, x: &TVal| -> Result<u64, Error> {
                if let Val::Global(g) = &x.v {
                    return w.globals.get(g).copied().ok_or_else(|| Error(format!("llvm bitcode write: no global @{g}")));
                }
                c.ids.get(&Consts::key(x)).copied().ok_or_else(|| Error(String::from("llvm bitcode write: a constant out of order")))
            };
            recs.push(match &tv.v {
                Val::Null | Val::Zero | Val::None => Item::Rec(2, vec![]),
                Val::Array(items) | Val::Struct(items) | Val::Vector(items) if items.is_empty() => Item::Rec(2, vec![]),
                Val::Undef => Item::Rec(3, vec![]),
                Val::Poison => Item::Rec(26, vec![]),
                Val::Bool(b) => Item::Rec(4, vec![signed(if *b { -1 } else { 0 })]),
                Val::Int(s) => int_record(s, &tv.ty)?,
                Val::Float(s) => float_record(s, &tv.ty)?,
                Val::Str(bytes) => Item::Rec(8, bytes.iter().map(|&b| u64::from(b)).collect()),
                Val::Array(items) | Val::Struct(items) | Val::Vector(items) => {
                    let mut v = Vec::new();
                    for it in items {
                        v.push(id(self, it)?);
                    }
                    Item::Rec(7, v)
                }
                Val::Expr(e) => match &**e {
                    CExpr::Gep { inbounds, elem, base, idx } => {
                        let mut v = vec![self.ty(elem), u64::from(*inbounds)];
                        for x in core::iter::once(base).chain(idx) {
                            v.push(self.ty(&x.ty));
                            v.push(id(self, x)?);
                        }
                        Item::Rec(32, v)
                    }
                    CExpr::Cast { op, v, .. } => {
                        let Some(opc) = CASTS.iter().position(|c| c == op) else { return err(format!("cast {op}")) };
                        Item::Rec(11, vec![opc as u64, self.ty(&v.ty), id(self, v)?])
                    }
                    CExpr::Bin { op, a, b } => Item::Rec(10, vec![binop_code(op)?, id(self, a)?, id(self, b)?]),
                    CExpr::Cmp { op, pred, a, b } => Item::Rec(17, vec![self.ty(&a.ty), id(self, a)?, id(self, b)?, pred_code(op == "fcmp", pred)?]),
                },
                Val::Asm { asm, constraints, side_effects, align_stack, intel } => {
                    let mut v = vec![self.ty(&tv.ty), u64::from(*side_effects) | u64::from(*align_stack) << 1 | u64::from(*intel) << 2, asm.len() as u64];
                    v.extend(asm.iter().map(|&b| u64::from(b)));
                    v.push(constraints.len() as u64);
                    v.extend(constraints.iter().map(|&b| u64::from(b)));
                    Item::Rec(30, v)
                }
                Val::Local(_) | Val::Global(_) | Val::Metadata => return err("not a constant"),
            });
        }
        Ok(Item::Block(CONSTANTS, recs))
    }

    /// Every constant operand of `f`, in a table after its arguments.
    fn collect(&mut self, f: &Function, c: &mut Consts) -> Result<(), Error> {
        let mut add = |w: &mut Self, tv: &TVal| -> Result<(), Error> {
            if matches!(tv.v, Val::Local(_) | Val::Global(_)) {
                return Ok(());
            }
            w.constant(tv, c).map(|_| ())
        };
        for b in &f.blocks {
            for i in &b.insts {
                for tv in operands(&i.kind) {
                    add(self, &tv)?;
                }
                match &i.kind {
                    Kind::Call { callee: v @ Val::Asm { .. }, ret, fty, args, .. } | Kind::Invoke { callee: v @ Val::Asm { .. }, ret, fty, args, .. } => {
                        let t = call_ty(ret, fty, args);
                        add(self, &TVal { ty: t, v: v.clone() })?;
                    }
                    Kind::Alloca { count: None, .. } => add(self, &one())?,
                    Kind::ShuffleVector(_, _, mask) => add(self, &mask_val(mask))?,
                    _ => {}
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    fn function(&mut self, f: &Function, first: u64) -> Result<Item, Error> {
        let mut locals: BTreeMap<String, (u64, Ty)> = BTreeMap::new();
        let mut next = first;
        for (i, p) in f.params.iter().enumerate() {
            let n = p.name.clone().unwrap_or_else(|| i.to_string());
            locals.insert(n, (next, p.ty.clone()));
            next += 1;
        }
        let mut c = Consts { base: next, ids: BTreeMap::new(), list: Vec::new() };
        self.collect(f, &mut c)?;
        next += c.list.len() as u64;
        let types = self.named.clone();
        for b in &f.blocks {
            for i in &b.insts {
                if let Some(t) = result_ty(&i.kind, &types) {
                    self.ty(&t);
                    if let Some(r) = &i.result {
                        locals.insert(r.clone(), (next, t));
                    }
                    next += 1;
                }
            }
        }
        let bbs: BTreeMap<&str, u64> = f.blocks.iter().enumerate().map(|(k, b)| (b.name.as_str(), k as u64)).collect();
        let bb = |n: &str| bbs.get(n).copied().ok_or_else(|| Error(format!("llvm bitcode write: no block %{n}")));
        let mut items = vec![Item::Rec(1, vec![f.blocks.len() as u64])];
        if !c.list.is_empty() {
            items.push(self.const_block(&c)?);
        }
        let mut inst = c.base + c.list.len() as u64;
        let globals = self.globals.clone();
        for b in &f.blocks {
            for i in &b.insts {
                let mut ops: Vec<u64> = Vec::new();
                let cx = Cx { locals: &locals, consts: &c, globals: &globals };
                // operand helpers
                let vid = |tv: &TVal| cx.id(tv);
                macro_rules! vt {
                    ($tv:expr) => {{
                        let tv: &TVal = $tv;
                        let id = vid(tv)?;
                        ops.push(u64::from((inst as u32).wrapping_sub(id as u32)));
                        if id >= inst {
                            ops.push(self.ty(&tv.ty));
                        }
                    }};
                }
                macro_rules! v {
                    ($tv:expr) => {{
                        let id = vid($tv)?;
                        ops.push(u64::from((inst as u32).wrapping_sub(id as u32)));
                    }};
                }
                let code = match &i.kind {
                    Kind::Ret(None) => 10,
                    Kind::Ret(Some(x)) => {
                        vt!(x);
                        10
                    }
                    Kind::Br(t) => {
                        ops.push(bb(t)?);
                        11
                    }
                    Kind::CondBr(cnd, t, e) => {
                        ops.push(bb(t)?);
                        ops.push(bb(e)?);
                        v!(cnd);
                        11
                    }
                    Kind::Switch(x, d, cases) => {
                        ops.push(self.ty(&x.ty));
                        v!(x);
                        ops.push(bb(d)?);
                        for (cv, to) in cases {
                            ops.push(vid(&TVal { ty: x.ty.clone(), v: cv.v.clone() })?);
                            ops.push(bb(to)?);
                        }
                        12
                    }
                    Kind::Unreachable => 15,
                    Kind::Resume(x) => {
                        vt!(x);
                        39
                    }
                    Kind::Bin { op, a, b } => {
                        vt!(a);
                        v!(&TVal { ty: a.ty.clone(), v: b.clone() });
                        ops.push(binop_code(op)?);
                        2
                    }
                    Kind::FNeg(a) => {
                        vt!(a);
                        ops.push(0);
                        56
                    }
                    Kind::ICmp { pred, a, b } | Kind::FCmp { pred, a, b } => {
                        vt!(a);
                        v!(&TVal { ty: a.ty.clone(), v: b.clone() });
                        ops.push(pred_code(matches!(i.kind, Kind::FCmp { .. }), pred)?);
                        28
                    }
                    Kind::Cast { op, v, to } => {
                        vt!(v);
                        ops.push(self.ty(to));
                        let Some(opc) = CASTS.iter().position(|c| c == op) else { return err(format!("cast {op}")) };
                        ops.push(opc as u64);
                        3
                    }
                    Kind::Select(cnd, a, b) => {
                        vt!(a);
                        v!(b);
                        vt!(cnd);
                        29
                    }
                    Kind::Alloca { ty, count, align } => {
                        let n = count.clone().unwrap_or_else(one);
                        ops.push(self.ty(ty));
                        ops.push(self.ty(&n.ty));
                        ops.push(vid(&n)?);
                        let a = align_code(*align);
                        ops.push((a & 31) | (1 << 6) | ((a >> 5) << 8));
                        19
                    }
                    Kind::Load { ty, ptr, align, volatile, atomic } => {
                        vt!(ptr);
                        ops.push(self.ty(ty));
                        ops.push(align_code(*align));
                        ops.push(u64::from(*volatile));
                        match atomic {
                            Some(o) => {
                                ops.extend([ordering_code(o), 1]);
                                41
                            }
                            None => 20,
                        }
                    }
                    Kind::Store { v, ptr, align, volatile, atomic } => {
                        vt!(ptr);
                        vt!(v);
                        ops.push(align_code(*align));
                        ops.push(u64::from(*volatile));
                        match atomic {
                            Some(o) => {
                                ops.extend([ordering_code(o), 1]);
                                45
                            }
                            None => 44,
                        }
                    }
                    Kind::Gep { inbounds, elem, base, idx } => {
                        ops.push(u64::from(*inbounds));
                        ops.push(self.ty(elem));
                        vt!(base);
                        for x in idx {
                            vt!(x);
                        }
                        43
                    }
                    Kind::Call { ret, fty, callee, args, tail, .. } => {
                        let t = call_ty(ret, fty, args);
                        let nfixed = if let Ty::Func { params, .. } = &t { params.len() } else { 0 };
                        let tbits = match tail.as_deref() {
                            Some("tail") => 1,
                            Some("musttail") => 1 | 1 << 14,
                            Some("notail") => 1 << 16,
                            _ => 0,
                        };
                        ops.push(0);
                        ops.push(1 << 15 | tbits);
                        ops.push(self.ty(&t));
                        vt!(&TVal { ty: if matches!(callee, Val::Asm { .. }) { t.clone() } else { Ty::Ptr(0) }, v: callee.clone() });
                        for (k, a) in args.iter().enumerate() {
                            if k < nfixed {
                                v!(a);
                            } else {
                                vt!(a);
                            }
                        }
                        34
                    }
                    Kind::Invoke { ret, fty, callee, args, normal, unwind, .. } => {
                        let t = call_ty(ret, fty, args);
                        let nfixed = if let Ty::Func { params, .. } = &t { params.len() } else { 0 };
                        ops.extend([0, 1 << 13, bb(normal)?, bb(unwind)?]);
                        ops.push(self.ty(&t));
                        vt!(&TVal { ty: Ty::Ptr(0), v: callee.clone() });
                        for (k, a) in args.iter().enumerate() {
                            if k < nfixed {
                                v!(a);
                            } else {
                                vt!(a);
                            }
                        }
                        13
                    }
                    Kind::LandingPad { ty, cleanup, clauses } => {
                        ops.push(self.ty(ty));
                        ops.push(u64::from(*cleanup));
                        ops.push(clauses.len() as u64);
                        for (catch, x) in clauses {
                            ops.push(u64::from(!*catch));
                            vt!(x);
                        }
                        47
                    }
                    Kind::Phi { ty, incoming } => {
                        ops.push(self.ty(ty));
                        for (x, from) in incoming {
                            let id = vid(&TVal { ty: ty.clone(), v: x.clone() })?;
                            ops.push(signed(inst as i64 - id as i64));
                            ops.push(bb(from)?);
                        }
                        16
                    }
                    Kind::ExtractValue(a, idx) => {
                        vt!(a);
                        ops.extend(idx.iter().map(|&k| u64::from(k)));
                        26
                    }
                    Kind::InsertValue(a, e, idx) => {
                        vt!(a);
                        vt!(e);
                        ops.extend(idx.iter().map(|&k| u64::from(k)));
                        27
                    }
                    Kind::ExtractElement(x, k) => {
                        vt!(x);
                        vt!(k);
                        6
                    }
                    Kind::InsertElement(x, e, k) => {
                        vt!(x);
                        v!(e);
                        vt!(k);
                        7
                    }
                    Kind::ShuffleVector(a, b, mask) => {
                        vt!(a);
                        v!(b);
                        v!(&mask_val(mask));
                        8
                    }
                    Kind::Freeze(x) => {
                        vt!(x);
                        58
                    }
                    Kind::VaArg(x, t) => {
                        ops.push(self.ty(&x.ty));
                        v!(x);
                        ops.push(self.ty(t));
                        23
                    }
                    Kind::AtomicRmw { op, ptr, v, ordering, align, volatile } => {
                        vt!(ptr);
                        vt!(v);
                        let Some(k) = RMW.iter().position(|r| r == op) else { return err(format!("atomicrmw {op}")) };
                        ops.extend([k as u64, u64::from(*volatile), ordering_code(ordering), 1, align_code(*align)]);
                        59
                    }
                    Kind::CmpXchg { ptr, cmp, new, success, failure, weak, align, volatile } => {
                        vt!(ptr);
                        vt!(cmp);
                        v!(new);
                        ops.extend([u64::from(*volatile), ordering_code(success), 1, ordering_code(failure), u64::from(*weak), align_code(*align)]);
                        46
                    }
                    Kind::Fence(o) => {
                        ops.extend([ordering_code(o), 1]);
                        36
                    }
                };
                items.push(Item::Rec(code, ops));
                if result_ty(&i.kind, &types).is_some() {
                    inst += 1;
                }
            }
        }
        Ok(Item::Block(FUNCTION, items))
    }
}

/// How operands resolve to value ids inside a function.
struct Cx<'a> {
    locals: &'a BTreeMap<String, (u64, Ty)>,
    consts: &'a Consts,
    globals: &'a BTreeMap<String, u64>,
}

impl Cx<'_> {
    fn id(&self, tv: &TVal) -> Result<u64, Error> {
        match &tv.v {
            Val::Local(n) => self.locals.get(n).map(|l| l.0).ok_or_else(|| Error(format!("llvm bitcode write: no value %{n}"))),
            Val::Global(g) => self.globals.get(g).copied().ok_or_else(|| Error(format!("llvm bitcode write: no global @{g}"))),
            _ => self.consts.ids.get(&Consts::key(tv)).copied().ok_or_else(|| Error(format!("llvm bitcode write: no constant {:?}", tv.v))),
        }
    }
}

/// The typed operands of an instruction that may be constants.
fn operands(k: &Kind) -> Vec<TVal> {
    let with = |a: &TVal, b: &Val| TVal { ty: a.ty.clone(), v: b.clone() };
    match k {
        Kind::Ret(Some(x)) | Kind::Resume(x) | Kind::FNeg(x) | Kind::Freeze(x) | Kind::VaArg(x, _) => vec![x.clone()],
        Kind::CondBr(c, ..) => vec![c.clone()],
        Kind::Switch(x, _, cases) => {
            let mut v = vec![x.clone()];
            v.extend(cases.iter().map(|(c, _)| with(x, &c.v)));
            v
        }
        Kind::Bin { a, b, .. } | Kind::ICmp { a, b, .. } | Kind::FCmp { a, b, .. } => vec![a.clone(), with(a, b)],
        Kind::Cast { v, .. } => vec![v.clone()],
        Kind::Select(a, b, c) | Kind::InsertElement(a, b, c) => vec![a.clone(), b.clone(), c.clone()],
        Kind::Alloca { count, .. } => count.iter().cloned().collect(),
        Kind::Load { ptr, .. } => vec![ptr.clone()],
        Kind::Store { v, ptr, .. } => vec![v.clone(), ptr.clone()],
        Kind::Gep { base, idx, .. } => {
            let mut v = vec![base.clone()];
            v.extend(idx.iter().cloned());
            v
        }
        Kind::Call { callee, args, .. } | Kind::Invoke { callee, args, .. } => {
            let mut v: Vec<TVal> = args.clone();
            if !matches!(callee, Val::Asm { .. }) {
                v.push(TVal { ty: Ty::Ptr(0), v: callee.clone() });
            }
            v
        }
        Kind::LandingPad { clauses, .. } => clauses.iter().map(|(_, c)| c.clone()).collect(),
        Kind::Phi { ty, incoming } => incoming.iter().map(|(v, _)| TVal { ty: ty.clone(), v: v.clone() }).collect(),
        Kind::ExtractValue(a, _) => vec![a.clone()],
        Kind::InsertValue(a, b, _) | Kind::ExtractElement(a, b) | Kind::ShuffleVector(a, b, _) => vec![a.clone(), b.clone()],
        Kind::AtomicRmw { ptr, v, .. } => vec![ptr.clone(), v.clone()],
        Kind::CmpXchg { ptr, cmp, new, .. } => vec![ptr.clone(), cmp.clone(), new.clone()],
        Kind::Ret(None) | Kind::Br(_) | Kind::Unreachable | Kind::Fence(_) => vec![],
    }
}

/// A call's function type: the one written, or the arguments' types.
fn call_ty(ret: &Ty, fty: &Option<Ty>, args: &[TVal]) -> Ty {
    match fty {
        Some(t @ Ty::Func { .. }) => t.clone(),
        _ => Ty::Func { ret: alloc::boxed::Box::new(ret.clone()), params: args.iter().map(|a| a.ty.clone()).collect(), vararg: false },
    }
}

fn one() -> TVal {
    TVal { ty: Ty::Int(32), v: Val::Int("1".into()) }
}

/// A shuffle mask as the `<N x i32>` constant bitcode stores (`poison` for -1).
fn mask_val(mask: &[i32]) -> TVal {
    let ty = Ty::Vector { n: mask.len() as u32, scalable: false, elem: alloc::boxed::Box::new(Ty::Int(32)) };
    if mask.iter().all(|&m| m == 0) {
        return TVal { ty, v: Val::Zero };
    }
    let items = mask.iter().map(|&m| TVal { ty: Ty::Int(32), v: if m < 0 { Val::Poison } else { Val::Int(m.to_string()) } }).collect();
    TVal { ty, v: Val::Vector(items) }
}

fn align_code(a: Option<u64>) -> u64 {
    match a {
        Some(a) if a > 0 => u64::from(a.trailing_zeros()) + 1,
        _ => 0,
    }
}

fn binop_code(op: &str) -> Result<u64, Error> {
    BINOPS.iter().position(|(i, f)| *i == op || (!f.is_empty() && *f == op)).map(|p| p as u64).ok_or_else(|| Error(format!("llvm bitcode write: binary operator {op}")))
}

fn pred_code(fp: bool, p: &str) -> Result<u64, Error> {
    let found = if fp { FCMP.iter().position(|x| *x == p) } else { ICMP.iter().position(|x| *x == p).map(|i| i + 32) };
    found.map(|p| p as u64).ok_or_else(|| Error(format!("llvm bitcode write: predicate {p}")))
}

fn int_record(s: &str, ty: &Ty) -> Result<Item, Error> {
    let bad = || Error(format!("llvm bitcode write: integer {s}"));
    let (neg, digits) = match s.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, s),
    };
    let mag: u128 = match digits.strip_prefix("0x") {
        Some(h) => u128::from_str_radix(h, 16).map_err(|_| bad())?,
        None => digits.parse().map_err(|_| bad())?,
    };
    let v: i128 = if neg { (mag as i128).wrapping_neg() } else { mag as i128 };
    let bits = if let Ty::Int(n) = ty { *n } else { 64 };
    if bits <= 64 {
        // sign-extended from the type's width
        let w = v as i64;
        let w = if bits < 64 { (w << (64 - bits)) >> (64 - bits) } else { w };
        return Ok(Item::Rec(4, vec![signed(w)]));
    }
    let lo = v as u64;
    let hi = (v >> 64) as u64;
    let words = if hi == 0 && (lo as i64) >= 0 { vec![lo] } else { vec![lo, hi] };
    Ok(Item::Rec(5, words.into_iter().map(|w| signed(w as i64)).collect()))
}

fn float_record(s: &str, ty: &Ty) -> Result<Item, Error> {
    let hex = float_hex(s, ty)?;
    let bits = u128::from_str_radix(hex.trim_start_matches("0x"), 16).map_err(|_| Error(format!("llvm bitcode write: float {s}")))?;
    Ok(match ty {
        Ty::Fp80 => {
            let man = bits as u64;
            let se = (bits >> 64) as u64 & 0xFFFF;
            Item::Rec(6, vec![(se << 48) | (man >> 16), man & 0xFFFF])
        }
        Ty::Fp128 => Item::Rec(6, vec![bits as u64, (bits >> 64) as u64]),
        _ => Item::Rec(6, vec![bits as u64]),
    })
}
