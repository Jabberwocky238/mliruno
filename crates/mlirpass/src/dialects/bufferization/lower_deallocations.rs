//! `bufferization-lower-deallocations` (upstream `LowerDeallocations.cpp`): each
//! `bufferization.dealloc` made memref.deallocs under scf.ifs: none to free (false ownerships),
//! one with nothing retained, one compared against the retained by their aligned pointers, or
//! several through the module's `dealloc_helper` function (made at the module's start), whose
//! answers come back through memrefs

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FunctionType, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::arith::CmpIPredicate;
use mlirformat::{arith, bufferization, func, memref, scf};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;
use crate::symbols::{find_symbol, is_symbol_table};

/// The ops the pass looks at or makes
pub(crate) trait LowerDeallocRegistry<'a>:
    mlirformat::Registry<'a> + Contains<bufferization::DeallocOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::ExtractAlignedPointerAsIndexOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>>
{
}

impl<'a, O> LowerDeallocRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<bufferization::DeallocOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::ExtractAlignedPointerAsIndexOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>>
{
}

/// `memref<N x elem>` (N `None`: dynamic)
fn memref_of<'a>(n: Option<i64>, elem: Type<'a>) -> Type<'a> {
    Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(vec![n.map_or(mlircontext::Dim::Dynamic, mlircontext::Dim::Static)]), elem: elem.into(), extras: Vec::new() }))
}

/// What builds at the rewriter's insertion point
struct B<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: LowerDeallocRegistry<'a>> B<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn index(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
    }

    fn bool(&mut self, b: bool) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::Bool(b) }, arith::Constant::state(arith::ConstantParts { result: Type::I1 }, Vec::new(), None))
    }

    fn pointer(&mut self, source: ValueId) -> ValueId {
        let source_ty = self.ty(source);
        self.rw.put(memref::ExtractAlignedPointerAsIndexOp::default(), memref::ExtractAlignedPointerAsIndexOp::state(memref::ExtractAlignedPointerAsIndexOpParts { source, source_ty, aligned_pointer: Type::Index }, Vec::new(), None))
    }

    fn cmpi(&mut self, predicate: CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let ty = self.ty(lhs);
        self.rw.put(arith::CmpI { predicate, ..Default::default() }, arith::CmpI::state(arith::CmpIParts { lhs, rhs, ty, result: Type::I1 }, Vec::new(), None))
    }

    fn and(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs, rhs, result: Type::I1 }, Vec::new(), None))
    }

    fn or(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs, rhs, result: Type::I1 }, Vec::new(), None))
    }

    fn xor(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs, rhs, result: Type::I1 }, Vec::new(), None))
    }

    fn alloc(&mut self, ty: Type<'a>) -> ValueId {
        let parts = memref::AllocOpParts { dynamic_sizes: Vec::new(), symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: ty };
        self.rw.put(memref::AllocOp::default(), memref::AllocOp::state(parts, Vec::new(), None))
    }

    fn cast(&mut self, source: ValueId, dest: Type<'a>) -> ValueId {
        let source_ty = self.ty(source);
        self.rw.put(memref::CastOp::default(), memref::CastOp::state(memref::CastOpParts { source, source_ty, dest }, Vec::new(), None))
    }

    fn store(&mut self, value: ValueId, m: ValueId, i: ValueId) {
        let (value_ty, memref_ty) = (self.ty(value), self.ty(m));
        self.rw.create(memref::StoreOp::default(), memref::StoreOp::state(memref::StoreOpParts { value, memref: m, indices: vec![i], value_ty, memref_ty, indices_ty: Type::Index }, Vec::new(), None));
    }

    fn load(&mut self, m: ValueId, i: ValueId) -> ValueId {
        let memref_ty = self.ty(m);
        let result = memref_ty.element_type().clone();
        self.rw.put(memref::LoadOp::default(), memref::LoadOp::state(memref::LoadOpParts { memref: m, indices: vec![i], memref_ty, indices_ty: Type::Index, result }, Vec::new(), None))
    }

    fn dealloc(&mut self, m: ValueId) {
        let memref_ty = self.ty(m);
        self.rw.create(memref::DeallocOp::default(), memref::DeallocOp::state(memref::DeallocOpParts { memref: m, memref_ty }, Vec::new(), None));
    }

    fn yield_(&mut self, results: Vec<ValueId>) {
        let results_ty = results.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results, results_ty }, Vec::new(), None));
    }

    /// `scf.if cond { body; yield }` of no results (an empty else region), at the insertion point
    fn if_then(&mut self, anchor: OpId, cond: ValueId, body: impl FnOnce(&mut Self)) {
        let (t, e) = self.rw.modify(anchor, |s| (s.create_region(), s.create_region()));
        let op = self.rw.create(scf::If::default(), scf::If::state(scf::IfParts { condition: cond, then_region: t, else_region: e, condition_ty: Type::I1, results: Vec::new() }, Vec::new(), None));
        let b = self.rw.create_block(t, &[]);
        self.rw.set_end(b);
        body(self);
        self.yield_(Vec::new());
        self.rw.set_after(op);
    }

    /// `scf.for iv = lb to ub step s iter_args(inits)`: `body` gives the yielded values; the
    /// loop's results
    fn for_loop(&mut self, anchor: OpId, lb: ValueId, ub: ValueId, step: ValueId, inits: Vec<ValueId>, body: impl FnOnce(&mut Self, ValueId, &[ValueId]) -> Vec<ValueId>) -> Vec<ValueId> {
        let region = self.rw.modify(anchor, |s| s.create_region());
        let results: Vec<Type<'a>> = inits.iter().map(|v| self.ty(*v)).collect();
        let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: inits, region, lower_bound_ty: Type::Index, results: results.clone() };
        let op = self.rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
        let mut types = vec![Type::Index];
        types.extend(results);
        let b = self.rw.create_block(region, &types);
        let args: Vec<ValueId> = self.rw.ssa().args(b).to_vec();
        self.rw.set_end(b);
        let ys = body(self, args[0], &args[1..]);
        self.yield_(ys);
        self.rw.set_after(op);
        self.rw.ssa().results(op).to_vec()
    }
}

/// upstream's `buildDeallocationLibraryFunction`: `dealloc_helper` at the start of `module`'s body
fn build_helper<'a, O: LowerDeallocRegistry<'a>>(ssa: &mut SSA<'a, O>, module: OpId) -> Option<String> {
    let body = *ssa.blocks(*ssa.regions(module).first()?).first()?;
    // a fresh name in the symbol table (upstream's SymbolTable::insert renames)
    let mut name = String::from("dealloc_helper");
    let mut k = 0;
    while find_symbol(ssa, module, &name).is_some() {
        name = alloc::format!("dealloc_helper_{k}");
        k += 1;
    }
    let idx_m = memref_of(None, Type::Index);
    let bool_m = memref_of(None, Type::I1);
    let args = vec![idx_m.clone(), idx_m, bool_m.clone(), bool_m.clone(), bool_m];
    let mut rw = Rewriter::new(ssa);
    rw.set_start(body);
    let region = rw.modify(module, |s| s.create_region());
    let f = func::FuncOp { sym_name: name.clone(), function_type: Type::Function(alloc::boxed::Box::new(FunctionType { inputs: args.clone(), results: Vec::new() })), sym_visibility: Some(String::from("private")), ..Default::default() };
    let fop = rw.create(f, func::FuncOp::state(func::FuncOpParts { body: region, __lifetime: core::marker::PhantomData }, Vec::new(), None));
    let block = rw.create_block(region, &args);
    let a: Vec<ValueId> = rw.ssa().args(block).to_vec();
    let (to_dealloc, to_retain, conds, dealloc_conds, retain_conds) = (a[0], a[1], a[2], a[3], a[4]);
    rw.set_start(block);
    let mut b = B { rw: &mut rw };
    let c0 = b.index(0);
    let c1 = b.index(1);
    let t = b.bool(true);
    let f = b.bool(false);
    let dim = |b: &mut B<'_, '_, 'a, O>, m: ValueId| {
        let source_ty = b.ty(m);
        b.rw.put(memref::DimOp::default(), memref::DimOp::state(memref::DimOpParts { source: m, index: c0, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    };
    let dealloc_size = dim(&mut b, to_dealloc);
    let retain_size = dim(&mut b, to_retain);
    b.for_loop(fop, c0, retain_size, c1, Vec::new(), |b, i, _| {
        b.store(f, retain_conds, i);
        Vec::new()
    });
    b.for_loop(fop, c0, dealloc_size, c1, Vec::new(), |b, outer, _| {
        let td = b.load(to_dealloc, outer);
        let cond = b.load(conds, outer);
        let no_retain_alias = b.for_loop(fop, c0, retain_size, c1, vec![t], |b, i, iter| {
            let rv = b.load(to_retain, i);
            let alias = b.cmpi(CmpIPredicate::eq, rv, td);
            b.if_then(fop, alias, |b| {
                let rc = b.load(retain_conds, i);
                let agg = b.or(rc, cond);
                b.store(agg, retain_conds, i);
            });
            let no = b.cmpi(CmpIPredicate::ne, rv, td);
            vec![b.and(iter[0], no)]
        })[0];
        let no_alias = b.for_loop(fop, c0, outer, c1, vec![no_retain_alias], |b, i, iter| {
            let prev = b.load(to_dealloc, i);
            let no = b.cmpi(CmpIPredicate::ne, prev, td);
            vec![b.and(iter[0], no)]
        })[0];
        let should = b.and(no_alias, cond);
        b.store(should, dealloc_conds, outer);
        Vec::new()
    });
    rw.create(func::Return::default(), func::Return::state(func::ReturnParts { operands: Vec::new(), types: Vec::new() }, Vec::new(), None));
    Some(name)
}

/// upstream's `DeallocOpConversion` of dealloc `op` (`helper`: its symbol table's helper)
fn lower<'a, O: LowerDeallocRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, helper: Option<&str>) -> Result<(), Error> {
    let memrefs: Vec<ValueId> = ssa.operand_group(op, 0).to_vec();
    let conds: Vec<ValueId> = ssa.operand_group(op, 1).to_vec();
    let retained: Vec<ValueId> = ssa.operand_group(op, 2).to_vec();
    let mut rw = Rewriter::new(ssa);
    rw.set_before(op);
    let mut b = B { rw: &mut rw };
    let replacements: Vec<ValueId> = if memrefs.is_empty() {
        let f = b.bool(false);
        vec![f; retained.len()]
    } else if memrefs.len() == 1 && retained.is_empty() {
        b.if_then(op, conds[0], |b| b.dealloc(memrefs[0]));
        Vec::new()
    } else if memrefs.len() == 1 {
        let m = b.pointer(memrefs[0]);
        let mut no_alias = Vec::new();
        for r in &retained {
            let rp = b.pointer(*r);
            no_alias.push(b.cmpi(CmpIPredicate::ne, m, rp));
        }
        let mut prev = no_alias[0];
        for n in &no_alias[1..] {
            prev = b.and(prev, *n);
        }
        let should = b.and(prev, conds[0]);
        b.if_then(op, should, |b| b.dealloc(memrefs[0]));
        let t = b.bool(true);
        no_alias
            .iter()
            .map(|n| {
                let aliases = b.xor(*n, t);
                b.and(aliases, conds[0])
            })
            .collect()
    } else {
        let Some(helper) = helper else {
            return Err(Error(String::from("library function required for generic lowering, but cannot be automatically inserted when operating on functions")));
        };
        let (n, m) = (memrefs.len() as i64, retained.len() as i64);
        let to_dealloc = b.alloc(memref_of(Some(n), Type::Index));
        let cond_m = b.alloc(memref_of(Some(conds.len() as i64), Type::I1));
        let to_retain = b.alloc(memref_of(Some(m), Type::Index));
        for (i, v) in memrefs.iter().enumerate() {
            let p = b.pointer(*v);
            let c = b.index(i as i64);
            b.store(p, to_dealloc, c);
        }
        for (i, v) in conds.iter().enumerate() {
            let c = b.index(i as i64);
            b.store(*v, cond_m, c);
        }
        for (i, v) in retained.iter().enumerate() {
            let p = b.pointer(*v);
            let c = b.index(i as i64);
            b.store(p, to_retain, c);
        }
        let cd = b.cast(to_dealloc, memref_of(None, Type::Index));
        let cc = b.cast(cond_m, memref_of(None, Type::I1));
        let cr = b.cast(to_retain, memref_of(None, Type::Index));
        let dealloc_conds = b.alloc(memref_of(Some(n), Type::I1));
        let retain_conds = b.alloc(memref_of(Some(m), Type::I1));
        let cdc = b.cast(dealloc_conds, memref_of(None, Type::I1));
        let crc = b.cast(retain_conds, memref_of(None, Type::I1));
        let operands = vec![cd, cr, cc, cdc, crc];
        let arg_types = operands.iter().map(|v| b.ty(*v)).collect();
        b.rw.create(func::Call { callee: Attribute::SymbolRef(vec![String::from(helper).into()]), ..Default::default() }, func::Call::state(func::CallParts { operands, arg_types, results: Vec::new() }, Vec::new(), None));
        for (i, v) in memrefs.iter().enumerate() {
            let c = b.index(i as i64);
            let should = b.load(dealloc_conds, c);
            b.if_then(op, should, |b| b.dealloc(*v));
        }
        let mut out = Vec::new();
        for i in 0..retained.len() {
            let c = b.index(i as i64);
            out.push(b.load(retain_conds, c));
        }
        for x in [to_dealloc, to_retain, cond_m, dealloc_conds, retain_conds] {
            b.dealloc(x);
        }
        out
    };
    rw.replace_op(op, &replacements);
    Ok(())
}

/// `bufferization-lower-deallocations`, on a builtin.module or a function
pub struct LowerDeallocations;

impl<'a, O: LowerDeallocRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for LowerDeallocations {
    const NAME: &'static str = "bufferization-lower-deallocations";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let module = ssa.name(op) == "builtin.module";
        if !module && !ssa.is::<func::FuncOp<'a>>(op) {
            return Err(Error(String::from("root operation must be a builtin.module or a function")));
        }
        let deallocs: Vec<OpId> = ssa.preorder(op).filter(|o| ssa.is::<bufferization::DeallocOp<'a>>(*o)).collect();
        // each symbol table's helper, made where a dealloc of several memrefs needs it
        let mut helpers: Vec<(OpId, String)> = Vec::new();
        if module {
            for d in &deallocs {
                if ssa.operand_group(*d, 0).len() <= 1 {
                    continue;
                }
                let mut t = ssa.parent_op(*d);
                while let Some(x) = t {
                    if is_symbol_table(ssa, x) {
                        break;
                    }
                    t = ssa.parent_op(x);
                }
                let Some(table) = t else { continue };
                if helpers.iter().any(|(h, _)| *h == table) {
                    continue;
                }
                // upstream builds them all at the module's start
                if let Some(name) = build_helper(ssa, op) {
                    helpers.push((table, name));
                }
            }
        }
        for d in deallocs {
            let ssa_ref = &*ssa;
            let mut t = ssa_ref.parent_op(d);
            while let Some(x) = t {
                if is_symbol_table(ssa_ref, x) {
                    break;
                }
                t = ssa_ref.parent_op(x);
            }
            let helper = t.and_then(|table| helpers.iter().find(|(h, _)| *h == table).map(|(_, n)| n.clone()));
            lower(ssa, d, helper.as_deref())?;
        }
        Ok(())
    }
}
