//! `convert-scf-to-openmp` (upstream `SCFToOpenMP.cpp`): each `scf.parallel` made an
//! `omp.parallel` of an `omp.wsloop` of an `omp.loop_nest` whose body (in a
//! `memref.alloca_scope`) is the parallel's; each reduction an `omp.declare_reduction` (its
//! initial value from the kind the reduction region matches, its combiner that region, an atomic
//! region where an `llvm.atomicrmw` does it) over a stack slot, the slots read back as the
//! parallel's results. Ops left unconverted are an error.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, BlockId, Const, Contains, Error, FloatKind, Mapping, OpId, RegionId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::arith::{CmpFPredicate, CmpIPredicate};
use mlirformat::llvm::{AtomicBinOp, AtomicOrdering, LlvmType};
use mlirformat::{arith, llvm, memref, omp, scf};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{walk_and_apply, Pattern, Rewriter, Selection};
use crate::symbols::{find_symbol, is_symbol_table};

/// The ops the pass looks at or makes
pub(super) trait ScfToOmpRegistry<'a>: mlirformat::Registry<'a> + Contains<scf::ParallelOp<'a>> + Contains<scf::ReduceOp<'a>> + Contains<scf::ReduceReturnOp<'a>> + Contains<arith::AddF<'a>> + Contains<arith::AddI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Select<'a>> + Contains<llvm::FAddOp<'a>> + Contains<llvm::AddOp<'a>> + Contains<llvm::OrOp<'a>> + Contains<llvm::XOrOp<'a>> + Contains<llvm::AndOp<'a>> + Contains<llvm::FMulOp<'a>> + Contains<llvm::MulOp<'a>> + Contains<llvm::ConstantOp<'a>> + Contains<llvm::AllocaOp<'a>> + Contains<llvm::StoreOp<'a>> + Contains<llvm::LoadOp<'a>> + Contains<llvm::AtomicRMWOp<'a>> + Contains<omp::DeclareReductionOp<'a>> + Contains<omp::ParallelOp<'a>> + Contains<omp::WsloopOp<'a>> + Contains<omp::LoopNestOp<'a>> + Contains<omp::YieldOp<'a>> + Contains<omp::TerminatorOp<'a>> + Contains<memref::AllocaScopeOp<'a>> + Contains<memref::AllocaScopeReturnOp<'a>> {}

impl<'a, O> ScfToOmpRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<scf::ParallelOp<'a>> + Contains<scf::ReduceOp<'a>> + Contains<scf::ReduceReturnOp<'a>> + Contains<arith::AddF<'a>> + Contains<arith::AddI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Select<'a>> + Contains<llvm::FAddOp<'a>> + Contains<llvm::AddOp<'a>> + Contains<llvm::OrOp<'a>> + Contains<llvm::XOrOp<'a>> + Contains<llvm::AndOp<'a>> + Contains<llvm::FMulOp<'a>> + Contains<llvm::MulOp<'a>> + Contains<llvm::ConstantOp<'a>> + Contains<llvm::AllocaOp<'a>> + Contains<llvm::StoreOp<'a>> + Contains<llvm::LoadOp<'a>> + Contains<llvm::AtomicRMWOp<'a>> + Contains<omp::DeclareReductionOp<'a>> + Contains<omp::ParallelOp<'a>> + Contains<omp::WsloopOp<'a>> + Contains<omp::LoopNestOp<'a>> + Contains<omp::YieldOp<'a>> + Contains<omp::TerminatorOp<'a>> + Contains<memref::AllocaScopeOp<'a>> + Contains<memref::AllocaScopeReturnOp<'a>> {}

/// What a reduction region computes
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    AddF,
    AddI,
    Or,
    Xor,
    And,
    MulF,
    MulI,
    /// min (true) / max of floats
    MinMaxF(bool),
    /// min (true) / max of signed integers
    MinMaxS(bool),
    /// min (true) / max of unsigned integers
    MinMaxU(bool),
}

/// upstream's `matchSimpleReduction`: one combiner op of the block's two arguments, in order,
/// its result returned
fn simple<'a, O: ScfToOmpRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Option<Kind> {
    let ops: Vec<OpId> = ssa.block_ops(b).collect();
    let args = ssa.args(b);
    if ops.len() != 2 || args.len() != 2 || ssa.operands(ops[0]) != args || !ssa.is::<scf::ReduceReturnOp<'a>>(ops[1]) {
        return None;
    }
    if ssa.results(ops[0]).len() != 1 || ssa.operand(ops[1], 0) != ssa.results(ops[0])[0] {
        return None;
    }
    let o = ops[0];
    Some(if ssa.is::<arith::AddF<'a>>(o) || ssa.is::<llvm::FAddOp<'a>>(o) {
        Kind::AddF
    } else if ssa.is::<arith::AddI<'a>>(o) || ssa.is::<llvm::AddOp<'a>>(o) {
        Kind::AddI
    } else if ssa.is::<arith::OrI<'a>>(o) || ssa.is::<llvm::OrOp<'a>>(o) {
        Kind::Or
    } else if ssa.is::<arith::XOrI<'a>>(o) || ssa.is::<llvm::XOrOp<'a>>(o) {
        Kind::Xor
    } else if ssa.is::<arith::AndI<'a>>(o) || ssa.is::<llvm::AndOp<'a>>(o) {
        Kind::And
    } else if ssa.is::<arith::MulF<'a>>(o) || ssa.is::<llvm::FMulOp<'a>>(o) {
        Kind::MulF
    } else if ssa.is::<arith::MulI<'a>>(o) || ssa.is::<llvm::MulOp<'a>>(o) {
        Kind::MulI
    } else {
        return None;
    })
}

/// upstream's `matchSelectReduction`: a compare of the two arguments, a select of them by it,
/// returned; whether it is a min (`None`: no such block). `less`: whether the predicate is a
/// less-than one (`None`: neither)
fn select<'a, O: ScfToOmpRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId, less: impl Fn(OpId) -> Option<bool>) -> Option<bool> {
    let ops: Vec<OpId> = ssa.block_ops(b).collect();
    if ops.len() != 3 {
        return None;
    }
    let (cmp, sel, term) = (ops[0], ops[1], ops[2]);
    if !ssa.is::<arith::Select<'a>>(sel) || !ssa.is::<scf::ReduceReturnOp<'a>>(term) {
        return None;
    }
    if ssa.operands(cmp) != ssa.args(b) {
        return None;
    }
    let is_less = less(cmp)?;
    if ssa.operand(sel, 0) != ssa.results(cmp)[0] {
        return None;
    }
    let (l, r) = (ssa.operand(cmp, 0), ssa.operand(cmp, 1));
    let (t, f) = (ssa.operand(sel, 1), ssa.operand(sel, 2));
    let same = t == l && f == r;
    let swapped = t == r && f == l;
    if (!same && !swapped) || ssa.results(sel)[0] != ssa.operand(term, 0) {
        return None;
    }
    Some((is_less && same) || (!is_less && swapped))
}

fn kind_of<'a, O: ScfToOmpRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Option<Kind> {
    if let Some(k) = simple(ssa, b) {
        return Some(k);
    }
    let cmpf = |o: OpId| {
        let p = ssa.get::<arith::CmpF<'a>>(o)?.predicate;
        match p {
            CmpFPredicate::olt | CmpFPredicate::ole => Some(true),
            CmpFPredicate::ogt | CmpFPredicate::oge => Some(false),
            _ => None,
        }
    };
    if let Some(min) = select(ssa, b, cmpf) {
        return Some(Kind::MinMaxF(min));
    }
    let cmpi = |signed: bool| {
        move |o: OpId| {
            let p = ssa.get::<arith::CmpI<'a>>(o)?.predicate;
            match (signed, p) {
                (true, CmpIPredicate::slt | CmpIPredicate::sle) | (false, CmpIPredicate::ult | CmpIPredicate::ule) => Some(true),
                (true, CmpIPredicate::sgt | CmpIPredicate::sge) | (false, CmpIPredicate::ugt | CmpIPredicate::uge) => Some(false),
                _ => None,
            }
        }
    };
    if let Some(min) = select(ssa, b, cmpi(true)) {
        return Some(Kind::MinMaxS(min));
    }
    select(ssa, b, cmpi(false)).map(Kind::MinMaxU)
}

/// The largest finite value of float kind `k` (`neg`: its negation), as MLIR prints it
fn largest(k: FloatKind, neg: bool) -> Option<String> {
    let lit = match k {
        FloatKind::F16 => "6.550400e+04",
        FloatKind::BF16 => "3.389530e+38",
        FloatKind::F32 => "3.40282347E+38",
        FloatKind::F64 => "1.7976931348623157E+308",
        _ => return None,
    };
    Some(if neg { format!("-{lit}") } else { String::from(lit) })
}

/// The initial value of a reduction of kind `k` over type `ty` (a splat for a vector)
fn init_value<'a>(k: Kind, ty: &Type<'a>) -> Option<Attribute<'a>> {
    let el = ty.element_type().clone();
    let w = el.bit_width()?;
    let int = |v: i128| -> Option<Scalar> { Some(Scalar::Int(ApInt::new(w, v))) };
    let float = |lit: &str| Scalar::parse(lit, &el);
    let (min_s, max_s) = (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1);
    let s = match k {
        Kind::AddF => float("0.000000e+00")?,
        Kind::MulF => float("1.000000e+00")?,
        Kind::AddI | Kind::Or | Kind::Xor => int(0)?,
        Kind::MulI => int(1)?,
        Kind::And => int(-1)?,
        // the identity of a min is the largest value, of a max the smallest
        Kind::MinMaxF(min) => {
            let Type::Float(fk) = el else { return None };
            float(&largest(fk, !min)?)?
        }
        Kind::MinMaxS(min) => int(if min { max_s } else { min_s })?,
        Kind::MinMaxU(min) => int(if min { -1 } else { 0 })?,
    };
    Some(match ty {
        Type::Shaped(sh) if sh.kind == ShapedKind::Vector => Const::splat(s, ty.clone()).into(),
        _ => Const::scalar(s, ty.clone()).into(),
    })
}

/// The `llvm.atomicrmw` kind of a reduction of kind `k`, where it has one
fn atomic(k: Kind) -> Option<AtomicBinOp> {
    Some(match k {
        Kind::AddF => AtomicBinOp::Fadd,
        Kind::AddI => AtomicBinOp::Add,
        Kind::Or => AtomicBinOp::Or,
        Kind::Xor => AtomicBinOp::Xor,
        Kind::And => AtomicBinOp::And,
        Kind::MinMaxS(true) => AtomicBinOp::Min,
        Kind::MinMaxS(false) => AtomicBinOp::Max,
        Kind::MinMaxU(true) => AtomicBinOp::Umin,
        Kind::MinMaxU(false) => AtomicBinOp::Umax,
        _ => return None,
    })
}

fn load<'a, O: ScfToOmpRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, addr: ValueId, res: Type<'a>) -> ValueId {
    rw.put(llvm::LoadOp::default(), llvm::LoadOp::state(llvm::LoadOpParts { addr, addr_ty: LlvmType::ptr(), res }, Vec::new(), None))
}

fn store<'a, O: ScfToOmpRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: ValueId, addr: ValueId) {
    let value_ty = rw.ssa().value_type(value).clone();
    rw.create(llvm::StoreOp::default(), llvm::StoreOp::state(llvm::StoreOpParts { value, addr, value_ty, addr_ty: LlvmType::ptr() }, Vec::new(), None));
}

fn omp_yield<'a, O: ScfToOmpRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, results: Vec<ValueId>) -> OpId {
    let results_ty = results.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    rw.create(omp::YieldOp::default(), omp::YieldOp::state(omp::YieldOpParts { results, results_ty }, Vec::new(), None))
}

/// upstream's `declareReduction` (with `createDecl` and `addAtomicRMW`): the symbol of the
/// `omp.declare_reduction` of reduction `i` of `reduce`, made before the op holding it in the
/// nearest symbol table, its combiner region taken from `reduce`; with the op
fn declare<'a, O: ScfToOmpRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, reduce: OpId, i: usize) -> Option<(String, OpId)> {
    let ssa = rw.ssa();
    let region = ssa.regions(reduce)[i];
    let &block = ssa.blocks(region).first()?;
    let ty = ssa.value_type(ssa.operand(reduce, i)).clone();
    let kind = kind_of(ssa, block)?;
    let init = init_value(kind, &ty)?;
    // the nearest symbol table and the op of it holding `reduce`
    let mut at = reduce;
    let table = loop {
        let p = ssa.parent_op(at)?;
        if is_symbol_table(ssa, p) {
            break p;
        }
        at = p;
    };
    let mut name = String::from("__scf_reduction");
    let mut k = 0;
    while find_symbol(ssa, table, &name).is_some() {
        name = format!("__scf_reduction_{k}");
        k += 1;
    }
    let saved = rw.insertion();
    rw.set_before(at);
    let regions: Vec<RegionId> = (0..6).map(|_| rw.modify(reduce, |s| s.create_region())).collect();
    let props = omp::DeclareReductionOp { sym_name: Attribute::Str { lit: name.clone().into(), ty: None }, type_: Attribute::Type(ty.clone()), ..Default::default() };
    let parts = omp::DeclareReductionOpParts { alloc_region: regions[0], initializer_region: regions[1], reduction_region: regions[2], atomic_reduction_region: regions[3], cleanup_region: regions[4], data_ptr_ptr_region: regions[5], __lifetime: core::marker::PhantomData };
    let decl = rw.create(props, omp::DeclareReductionOp::state(parts, Vec::new(), None));
    // the initializer
    let ib = rw.create_block(regions[1], &[ty.clone()]);
    rw.set_end(ib);
    let c = rw.put(llvm::ConstantOp { value: init }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: ty.clone() }, Vec::new(), None));
    omp_yield(rw, vec![c]);
    // the combiner: the reduction region, its scf.reduce.return an omp.yield
    if let Some(term) = rw.ssa().last_op(block) {
        let operands = rw.ssa().operands(term).to_vec();
        rw.set_before(term);
        omp_yield(rw, operands);
        rw.erase_op(term);
    }
    rw.inline_region(region, regions[2], 0);
    // the atomic region
    if let Some(bin_op) = atomic(kind).filter(|_| !matches!(&ty, Type::Shaped(s) if s.kind == ShapedKind::Vector)) {
        let ab = rw.create_block(regions[3], &[LlvmType::ptr(), LlvmType::ptr()]);
        let args = rw.ssa().args(ab).to_vec();
        rw.set_end(ab);
        let loaded = load(rw, args[1], ty.clone());
        let parts = llvm::AtomicRMWOpParts { ptr: args[0], val: loaded, ptr_ty: LlvmType::ptr(), res: ty };
        rw.create(llvm::AtomicRMWOp { bin_op, ordering: AtomicOrdering::Monotonic, ..Default::default() }, llvm::AtomicRMWOp::state(parts, Vec::new(), None));
        omp_yield(rw, Vec::new());
    }
    if let Some(s) = saved {
        rw.set_insertion(s);
    }
    Some((name, decl))
}

/// upstream's `ParallelOpLowering`, of `threads` threads (0: OpenMP's default)
pub struct ParallelOpLowering;

impl ParallelOpLowering {
    fn lower<'a, O: ScfToOmpRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, threads: u32) -> bool {
        let ssa = rw.ssa();
        let lbs = ssa.operand_group(op, 0).to_vec();
        let ubs = ssa.operand_group(op, 1).to_vec();
        let steps = ssa.operand_group(op, 2).to_vec();
        let inits = ssa.operand_group(op, 3).to_vec();
        if inits.iter().any(|v| !LlvmType::compatible(ssa.value_type(*v))) {
            return false;
        }
        let body_region = ssa.regions(op)[0];
        let Some(&body) = ssa.blocks(body_region).first() else { return false };
        let Some(reduce) = ssa.last_op(body).filter(|t| ssa.is::<scf::ReduceOp<'a>>(*t)) else { return false };
        let result_types: Vec<Type<'a>> = ssa.results(op).iter().map(|r| ssa.value_type(*r).clone()).collect();
        let mut syms = Vec::new();
        let mut decls = Vec::new();
        for i in 0..inits.len() {
            let Some((name, decl)) = declare(rw, reduce, i) else { return false };
            syms.push(Attribute::SymbolRef(vec![name.into()]));
            decls.push(decl);
        }
        rw.set_before(op);
        let one = rw.put(llvm::ConstantOp { value: Attribute::integer(1, Type::int(64)) }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: Type::int(64) }, Vec::new(), None));
        let mut vars = Vec::new();
        for init in &inits {
            let ty = rw.ssa().value_type(*init).clone();
            let parts = llvm::AllocaOpParts { array_size: one, array_size_ty: Type::int(64), res: LlvmType::ptr() };
            let slot = rw.put(llvm::AllocaOp { elem_type: Attribute::Type(ty), ..Default::default() }, llvm::AllocaOp::state(parts, Vec::new(), None));
            store(rw, *init, slot);
            vars.push(slot);
        }
        // each reduction: the private slot's value combined with the operand, stored back
        let operands = rw.ssa().operands(reduce).to_vec();
        for (y, decl) in operands.iter().zip(&decls) {
            rw.set_before(reduce);
            let pvt = rw.add_arg(body, LlvmType::ptr(), None);
            let ty = rw.ssa().value_type(*y).clone();
            let val = load(rw, pvt, ty);
            let red_region = rw.ssa().regions(*decl)[2];
            let Some(&rb) = rw.ssa().blocks(red_region).first() else { return false };
            let rargs = rw.ssa().args(rb).to_vec();
            let mut map = Mapping::new();
            map.map_value(rargs[0], val);
            map.map_value(rargs[1], *y);
            for o in rw.ssa().block_ops(rb).collect::<Vec<_>>() {
                if rw.ssa().is::<omp::YieldOp<'a>>(o) {
                    let r = map.value(rw.ssa().operand(o, 0));
                    store(rw, r, pvt);
                    break;
                }
                rw.clone_op(o, &mut map);
            }
        }
        rw.erase_op(reduce);
        rw.set_before(op);
        let threads_vars: Vec<ValueId> = if threads > 0 { vec![rw.put(llvm::ConstantOp { value: Attribute::integer(i128::from(threads), Type::int(32)) }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: Type::int(32) }, Vec::new(), None))] } else { Vec::new() };
        let par_region = rw.modify(op, |s| s.create_region());
        let threads_ty = threads_vars.iter().map(|_| Type::int(32)).collect();
        let pp = omp::ParallelOpParts { allocate_vars: Vec::new(), allocator_vars: Vec::new(), if_expr: Vec::new(), num_threads_vars: threads_vars, private_vars: Vec::new(), reduction_vars: Vec::new(), region: par_region, allocate_vars_ty: Vec::new(), allocator_vars_ty: Vec::new(), if_expr_ty: Type::I1, num_threads_vars_ty: threads_ty, private_vars_ty: Vec::new(), reduction_vars_ty: Vec::new() };
        let par = rw.create(omp::ParallelOp::default(), omp::ParallelOp::state(pp, Vec::new(), None));
        let pb = rw.create_block(par_region, &[]);
        rw.set_end(pb);
        let ws_region = rw.modify(op, |s| s.create_region());
        let ptrs: Vec<Type<'a>> = vars.iter().map(|_| LlvmType::ptr()).collect();
        let wp = omp::WsloopOpParts { allocate_vars: Vec::new(), allocator_vars: Vec::new(), linear_vars: Vec::new(), linear_step_vars: Vec::new(), private_vars: Vec::new(), reduction_vars: vars.clone(), schedule_chunk: Vec::new(), region: ws_region, allocate_vars_ty: Vec::new(), allocator_vars_ty: Vec::new(), linear_vars_ty: Vec::new(), linear_step_vars_ty: Vec::new(), private_vars_ty: Vec::new(), reduction_vars_ty: ptrs.clone(), schedule_chunk_ty: Vec::new() };
        let mut wprops = omp::WsloopOp::default();
        if !vars.is_empty() {
            wprops.reduction_syms = Some(Attribute::Array(syms));
            wprops.reduction_byref = Some(Attribute::dense_array(1, &vec![false; vars.len()]));
        }
        rw.create(wprops, omp::WsloopOp::state(wp, Vec::new(), None));
        rw.create(omp::TerminatorOp::default(), omp::TerminatorOp::state(omp::TerminatorOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        let wb = rw.create_block(ws_region, &ptrs);
        let wargs = rw.ssa().args(wb).to_vec();
        rw.set_end(wb);
        let n = lbs.len();
        let nest_region = rw.modify(op, |s| s.create_region());
        let np = omp::LoopNestOpParts { loop_lower_bounds: lbs, loop_upper_bounds: ubs, loop_steps: steps, region: nest_region, loop_lower_bounds_ty: vec![Type::Index; n] };
        rw.create(omp::LoopNestOp { collapse_num_loops: Some(Attribute::i64(n as i64)), ..Default::default() }, omp::LoopNestOp::state(np, Vec::new(), None));
        rw.inline_region(body_region, nest_region, 0);
        // the private slots: the wsloop's arguments
        let extra: Vec<ValueId> = rw.ssa().args(body)[n..].to_vec();
        for (e, w) in extra.iter().zip(&wargs) {
            rw.replace_all_uses(*e, *w);
        }
        for i in (n..n + extra.len()).rev() {
            rw.erase_arg(body, i);
        }
        // the body in an alloca scope
        let ops: Vec<OpId> = rw.ssa().block_ops(body).collect();
        rw.set_end(body);
        let scope_region = rw.modify(op, |s| s.create_region());
        let scope = rw.create(memref::AllocaScopeOp::default(), memref::AllocaScopeOp::state(memref::AllocaScopeOpParts { body_region: scope_region, results: Vec::new() }, Vec::new(), None));
        omp_yield(rw, Vec::new());
        let sb = rw.create_block(scope_region, &[]);
        for o in ops {
            rw.move_op(o, mlircontext::At::End(sb));
        }
        rw.set_end(sb);
        rw.create(memref::AllocaScopeReturnOp::default(), memref::AllocaScopeReturnOp::state(memref::AllocaScopeReturnOpParts { results: Vec::new(), results_ty: Vec::new() }, Vec::new(), None));
        let _ = scope;
        // the results: the slots read after the parallel
        rw.set_after(par);
        let results: Vec<ValueId> = vars.iter().zip(&result_types).map(|(v, t)| load(rw, *v, t.clone())).collect();
        rw.replace_op(op, &results);
        true
    }
}

/// [`ParallelOpLowering`] with OpenMP's default number of threads
pub struct ParallelOpLoweringDefault;

impl<'a, O: ScfToOmpRegistry<'a>> Pattern<'a, O> for ParallelOpLoweringDefault {
    const NAME: &'static str = "ParallelOpLowering";

    fn matches(op: &O) -> bool {
        Contains::<scf::ParallelOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        ParallelOpLowering::lower(rw, op, 0)
    }
}

/// `convert-scf-to-openmp` (option `num-threads`, default 0: OpenMP's default)
pub struct ConvertScfToOpenMp;

impl<'a, O: ScfToOmpRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertScfToOpenMp {
    const NAME: &'static str = "convert-scf-to-openmp";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["num-threads"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let threads: u32 = options.value("num-threads", 0)?;
        if threads == 0 {
            let patterns: Selection<'a, O, (ParallelOpLoweringDefault, ())> = Selection::all();
            walk_and_apply(ssa, op, &patterns);
        } else {
            // walkAndApplyPatterns: each parallel once, after what is in it
            let mut ops = ssa.postorder(op);
            ops.pop();
            let mut rw = Rewriter::new(ssa);
            for o in ops {
                if rw.ssa().contains(o) && rw.ssa().is::<scf::ParallelOp<'a>>(o) {
                    rw.set_before(o);
                    ParallelOpLowering::lower(&mut rw, o, threads);
                }
            }
        }
        if let Some(bad) = ssa.preorder(op).find(|o| ssa.is::<scf::ReduceOp<'a>>(*o) || ssa.is::<scf::ReduceReturnOp<'a>>(*o) || ssa.is::<scf::ParallelOp<'a>>(*o)) {
            return Err(Error(format!("'{}' op: unconverted operation found", ssa.name(bad))));
        }
        Ok(())
    }
}

