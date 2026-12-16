//! R39：按函数直接建 op 的 MIR 翻译（新路径）。op 一律用 `llvm::XxxOp { .. }.state()` 建在这个函数自己的 SsaCfg 里，
//! 值是 [`ValueId`]、类型是 [`Type`]。函数里只要有还没覆盖的构造就返回 [`Uncovered`]，整个函数退回 function.rs 的
//! 文本翻译（[`FnCx`](crate::function::FnCx)）；覆盖面逐步扩大，全部覆盖时同一提交删掉文本路径。
//!
//! 生成的 IR 必须与文本路径逐 op 相同（同样的 op、同样的次序、同样的块），产物才逐字节不变：每段都照着
//! function.rs 里对应的那段写，注释里写明对应谁。

use rustc_abi::{BackendRepr, Primitive, Scalar, Size};
use rustc_middle::mir::interpret::Scalar as ConstScalar;
use rustc_middle::mir::{self, BasicBlock, BinOp, Body, Local, Operand, Place, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::layout::{HasTypingEnv, LayoutOf, TyAndLayout};
use rustc_middle::ty::{self, Instance, Ty, TypeFoldable};

use mliruno::context::{ApInt, Attribute, BlockId, Const, Context, NamedAttr, Op as _, OpId, OperationState, RegionId, Scalar as ConstVal, Str, Type, ValueId};
use mliruno::format::dialects::llvm::{
    AShrOp, AddOp, AllocaOp, AndOp, BrOp, CallOp, CondBrOp, ConstantOp, ExtractValueOp, ICmpOp, ICmpPredicate, InsertValueOp, IntToPtrOp, InvokeOp, LLVMFuncOp,
    LShrOp, LandingpadOp, LifetimeEndOp, PoisonOp, ResumeOp,
    LifetimeStartOp, LoadOp, MemcpyOp, MulOp, OrOp, ReturnOp, SDivOp, SExtOp, SRemOp, ShlOp, StoreOp, SubOp, SwitchOp, TruncOp, UDivOp, URemOp, UndefOp,
    UnreachableOp, XOrOp, ZExtOp, ZeroOp,
};
use mliruno::format::{At, SsaCfg};

use crate::build;
use crate::cx::Cx;
use crate::function::{cold_blocks, foreign_abi};
use crate::globals::{Unit, func_decl, symbol_ref};

/// 函数里有新路径还没覆盖的构造：整个函数改走文本翻译
pub(crate) struct Uncovered;

type C<T> = Result<T, Uncovered>;

/// 一个值（同 function.rs 的 `Val`）
#[derive(Clone, Copy)]
enum V {
    Zst,
    Imm(ValueId),
    Pair(ValueId, ValueId),
    Mem(ValueId),
}

/// 一个位置：地址（ZST 可以没有）与不定长类型的元数据（同 function.rs 的 `PlaceVal`）
#[derive(Clone, Copy)]
struct Pv {
    addr: Option<ValueId>,
    meta: Option<ValueId>,
}

/// gep 的 `inbounds nuw`（同 function.rs 的 `GEP_INBOUNDS_NUW`）
const GEP_INBOUNDS_NUW: i128 = 7;

/// 布局的表示方式（同 function.rs 的 `Repr`）
#[derive(Clone, Copy)]
enum Repr {
    Zst,
    Scalar(Scalar),
    Pair(Scalar, Scalar, Size),
    Mem,
}

/// 整数二元运算（[`FnB::bin`]）
#[derive(Clone, Copy)]
enum Bin {
    Add,
    Sub,
    Mul,
    SDiv,
    UDiv,
    SRem,
    URem,
    And,
    Or,
    Xor,
    Shl,
    AShr,
    LShr,
}

struct FnB<'s, 'tcx, 'u> {
    cx: Cx<'tcx>,
    instance: Instance<'tcx>,
    mir: &'tcx Body<'tcx>,
    /// 本函数的局部 Unit（函数声明记在这里；没覆盖时连同它一起丢掉）
    unit: &'u mut Unit<'tcx>,
    ssa: SsaCfg<'s>,
    /// 函数体的 region
    region: RegionId,
    /// 生成展开（同 function.rs 的 `FnCx::unwind`）
    unwind: bool,
    /// 当前调用展开到的落地块（同 `FnCx::pad`）
    pad: Option<BlockId>,
    /// 要生成的落地块：（块, 去的 MIR 清理块；`Err(in_cleanup)` 为中止）（同 `FnCx::pads`）
    pads: Vec<(BlockId, Result<usize, bool>)>,
    /// 落地块拿到的异常的存放处（同 `FnCx::eh_slot`）
    eh_slot: Option<(ValueId, ValueId)>,
    /// 入口块（alloca 与形参落地）
    entry: BlockId,
    /// MIR 基本块对应的块
    blocks: Vec<BlockId>,
    /// 正在往里发 op 的块
    cur: BlockId,
    locals: Vec<Option<ValueId>>,
    cold: Vec<bool>,
}

/// 翻译一个函数（同 function.rs 的 `FnCx::translate`）；有没覆盖的构造时返回 [`Uncovered`]。
/// `exp`：试验开关 MLIRUNO_EXP_INDNOALIAS / MLIRUNO_EXP_MOVEARG 开着（建 CGU 时读一次）——新路径还没覆盖它们。
/// `unit`：本函数的局部 Unit（返回 [`Uncovered`] 时调用方丢掉它，文本翻译另用一个新的）
pub(crate) fn translate<'s, 'tcx>(cx: Cx<'tcx>, ctx: &Context, instance: Instance<'tcx>, unit: &mut Unit<'tcx>, symbol: &str, internal: bool, unwind: bool, exp: bool) -> C<SsaCfg<'s>> {
    if exp || instance.def.requires_caller_location(cx.tcx) {
        return Err(Uncovered);
    }
    let mir = cx.tcx.instance_mir(instance.def);
    if mir.spread_arg.is_some() || foreign_abi(cx, instance.ty(cx.tcx, cx.typing_env())) {
        return Err(Uncovered);
    }
    // 先看整个函数体都覆盖了没有，没覆盖就不动手（不留半个函数）
    let reachable = mir::traversal::mono_reachable_as_bitset(mir, cx.tcx, instance);
    let ssa = SsaCfg::new(ctx);
    let mut b = FnB {
        cx,
        instance,
        mir,
        unit,
        ssa,
        region: RegionId::default(),
        unwind,
        pad: None,
        pads: Vec::new(),
        eh_slot: None,
        entry: BlockId::default(),
        blocks: Vec::new(),
        cur: BlockId::default(),
        locals: vec![None; mir.local_decls.len()],
        cold: cold_blocks(cx.tcx, mir),
    };
    for (bb, data) in mir.basic_blocks.iter_enumerated() {
        if reachable.contains(bb) {
            b.covered(data)?;
        }
    }
    b.function(symbol, internal, &reachable)?;
    Ok(b.ssa)
}

impl<'s, 'tcx, 'u> FnB<'s, 'tcx, 'u> {
    fn mono<T: TypeFoldable<ty::TyCtxt<'tcx>> + Copy>(&self, v: T) -> T {
        self.instance.instantiate_mir_and_normalize_erasing_regions(self.cx.tcx, self.cx.typing_env(), ty::EarlyBinder::bind(self.cx.tcx, v))
    }

    fn local_ty(&self, local: Local) -> Ty<'tcx> {
        self.mono(self.mir.local_decls[local].ty)
    }

    fn layout(&self, ty: Ty<'tcx>) -> TyAndLayout<'tcx> {
        self.cx.layout_of(ty)
    }

    fn repr(&self, l: TyAndLayout<'tcx>) -> Repr {
        if l.is_zst() {
            return Repr::Zst;
        }
        match l.backend_repr {
            BackendRepr::Scalar(s) => Repr::Scalar(s),
            BackendRepr::ScalarPair { a, b, b_offset } => Repr::Pair(a, b, b_offset),
            _ => Repr::Mem,
        }
    }

    fn imm_ty(&self, s: Scalar) -> C<Type<'static>> {
        self.cx.imm_ty(s).ok_or(Uncovered)
    }

    fn mem_ty(&self, s: Scalar) -> C<Type<'static>> {
        self.cx.mem_ty(s).ok_or(Uncovered)
    }

    // ---------- 覆盖检查 ----------

    /// 这个块用到的构造新路径都覆盖了（与下面的翻译一一对应：这里放行的，翻译时都不会再遇到没覆盖的）
    fn covered(&self, data: &mir::BasicBlockData<'tcx>) -> C<()> {
        for stmt in &data.statements {
            match &stmt.kind {
                StatementKind::Assign(a) => {
                    let (dest, rv) = &**a;
                    self.plain(*dest)?;
                    self.covered_rvalue(rv)?;
                }
                StatementKind::Intrinsic(i) if matches!(&**i, mir::NonDivergingIntrinsic::Assume(_)) => {}
                StatementKind::SetDiscriminant { .. } | StatementKind::Intrinsic(_) => return Err(Uncovered),
                _ => {}
            }
        }
        match &data.terminator.kind {
            TerminatorKind::Goto { .. } | TerminatorKind::FalseEdge { .. } | TerminatorKind::FalseUnwind { .. } | TerminatorKind::Unreachable | TerminatorKind::CoroutineDrop => Ok(()),
            TerminatorKind::Return => self.covered_ret(),
            TerminatorKind::Call { args, .. } => {
                for a in args {
                    self.covered_operand(&a.node)?;
                }
                Ok(())
            }
            TerminatorKind::UnwindResume | TerminatorKind::UnwindTerminate(_) => Ok(()),
            TerminatorKind::SwitchInt { discr, .. } => {
                self.covered_operand(discr)?;
                let ty = self.operand_ty(discr);
                if ty.is_bool() {
                    return Ok(());
                }
                match self.repr(self.layout(ty)) {
                    Repr::Scalar(s) if matches!(s.primitive(), Primitive::Int(..)) => Ok(()),
                    _ => Err(Uncovered),
                }
            }
            _ => Err(Uncovered),
        }
    }

    /// 位置：投影在翻译时逐个判断（没覆盖的那种投影返回 [`Uncovered`]）
    fn plain(&self, _p: Place<'tcx>) -> C<()> {
        Ok(())
    }

    fn covered_rvalue(&self, rv: &Rvalue<'tcx>) -> C<()> {
        match rv {
            Rvalue::Use(op, _) => self.covered_operand(op),
            Rvalue::CopyForDeref(p) => self.plain(*p),
            Rvalue::Ref(_, _, p) | Rvalue::RawPtr(_, p) | Rvalue::Reborrow(_, _, p) => self.plain(*p),
            Rvalue::BinaryOp(op, ab) => {
                self.covered_operand(&ab.0)?;
                self.covered_operand(&ab.1)?;
                let lty = self.operand_ty(&ab.0);
                if lty.is_floating_point() {
                    return Err(Uncovered);
                }
                let Repr::Scalar(_) = self.repr(self.layout(lty)) else { return Err(Uncovered) };
                use BinOp::*;
                match op {
                    Add | AddUnchecked | Sub | SubUnchecked | Mul | MulUnchecked | Div | Rem | BitXor | BitAnd | BitOr | Shl | ShlUnchecked | Shr | ShrUnchecked | Eq | Ne | Lt | Le | Gt | Ge | Cmp => Ok(()),
                    AddWithOverflow | SubWithOverflow | MulWithOverflow | Offset => Err(Uncovered),
                }
            }
            _ => Err(Uncovered),
        }
    }

    fn covered_operand(&self, op: &Operand<'tcx>) -> C<()> {
        match op {
            Operand::Copy(p) | Operand::Move(p) => self.plain(*p),
            Operand::RuntimeChecks(_) => Ok(()),
            // 函数项（被调用者）是零大小的常量
            Operand::Constant(c) if self.layout(self.mono(c.const_).ty()).is_zst() => Ok(()),
            Operand::Constant(c) => {
                let cv = self.mono(c.const_);
                let l = self.layout(cv.ty());
                if l.is_zst() {
                    return Ok(());
                }
                let Ok(val) = cv.eval(self.cx.tcx, self.cx.typing_env(), c.span) else { return Err(Uncovered) };
                match (val, self.repr(l)) {
                    (mir::ConstValue::Scalar(ConstScalar::Int(_)), Repr::Scalar(s)) if !matches!(s.primitive(), Primitive::Float(_)) => Ok(()),
                    _ => Err(Uncovered),
                }
            }
        }
    }

    fn covered_ret(&self) -> C<()> {
        let l = self.layout(self.local_ty(mir::RETURN_PLACE));
        match self.repr(l) {
            Repr::Zst | Repr::Mem | Repr::Scalar(_) | Repr::Pair(..) => Ok(()),
        }
    }

    fn operand_ty(&self, op: &Operand<'tcx>) -> Ty<'tcx> {
        self.mono(op.ty(self.mir, self.cx.tcx))
    }

    // ---------- 建 op ----------

    /// 在当前块末尾建一个 op，返回它的第一个结果
    fn push(&mut self, name: &'static str, state: OperationState<'s>) -> Option<ValueId> {
        self.push_in(self.cur, name, state)
    }

    fn push_in(&mut self, block: BlockId, name: &'static str, state: OperationState<'s>) -> Option<ValueId> {
        let op = self.ssa.create(name, state);
        self.ssa.op_mut(op).insert(At::End(block));
        self.ssa.op(op).results().first().copied()
    }

    /// 有结果的 op
    fn val(&mut self, name: &'static str, state: OperationState<'s>) -> ValueId {
        self.push(name, state).expect("op 有结果")
    }

    fn int_const_in(&mut self, block: BlockId, ty: &Type<'static>, v: i128) -> ValueId {
        let width = match ty {
            Type::Integer { width, .. } => *width,
            _ => unreachable!("整数常量的类型是整数"),
        };
        let c = ConstantOp { value: build::int_attr(v, width), res: ty.clone(), ..Default::default() };
        self.push_in(block, ConstantOp::NAME, c.state()).expect("常量有结果")
    }

    /// 同 function.rs 的 `int_const`
    fn int_const(&mut self, ty: &Type<'static>, v: i128) -> ValueId {
        self.int_const_in(self.cur, ty, v)
    }

    /// 同 function.rs 的 `alloca_of`：在入口块分配 `count` 个 `elem`
    fn alloca_of(&mut self, elem: Type<'static>, count: u64, align: u64) -> ValueId {
        let isz = self.cx.isize_ty();
        let n = self.int_const_in(self.entry, &isz, i128::from(count));
        let a = AllocaOp { array_size: n, alignment: Some(build::int_attr(i128::from(align), 64)), elem_type: Attribute::Type(elem), res: build::ptr(), ..Default::default() };
        self.push_in(self.entry, AllocaOp::NAME, a.state()).expect("alloca 有结果")
    }

    /// 同 function.rs 的 `alloca_local`
    fn alloca_local(&mut self, local: Local, l: TyAndLayout<'tcx>) -> ValueId {
        let p = match self.repr(l) {
            Repr::Scalar(s) if let Some(t) = self.cx.mem_ty(s) => self.alloca_of(t, 1, l.align.bytes()),
            _ => self.alloca_of(Type::int(8), l.size.bytes().max(1), l.align.bytes()),
        };
        self.locals[local.as_usize()] = Some(p);
        p
    }

    /// 同 function.rs 的 `gep_to`（常量字节偏移，`inbounds nuw`）
    fn gep_in(&mut self, block: BlockId, addr: ValueId, off: u64) -> ValueId {
        if off == 0 {
            return addr;
        }
        let g = mliruno::format::dialects::llvm::GEPOp {
            base: addr,
            raw_constant_indices: build::dense_array(32, &[i128::from(off)]),
            elem_type: Attribute::Type(Type::int(8)),
            no_wrap_flags: Some(build::int_attr(7, 32)),
            res: build::ptr(),
            ..Default::default()
        };
        self.push_in(block, mliruno::format::dialects::llvm::GEPOp::NAME, g.state()).expect("gep 有结果")
    }

    /// 同 function.rs 的 `store_scalar_to`
    fn store_scalar_in(&mut self, block: BlockId, v: ValueId, addr: ValueId, s: Scalar) -> C<()> {
        // 同 `mem_ty`：x87 浮点没有类型（不覆盖）
        self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) {
            self.push_in(block, ZExtOp::NAME, ZExtOp { arg: v, res: Type::int(8), ..Default::default() }.state()).expect("zext 有结果")
        } else {
            v
        };
        self.push_in(block, StoreOp::NAME, StoreOp { value: v, addr, ..Default::default() }.state());
        Ok(())
    }

    /// 同 function.rs 的 `load_scalar`
    fn load_scalar(&mut self, addr: ValueId, s: Scalar) -> C<ValueId> {
        let mt = self.mem_ty(s)?;
        let v = self.val(LoadOp::NAME, LoadOp { addr, res: mt, ..Default::default() }.state());
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.val(TruncOp::NAME, TruncOp { arg: v, res: Type::int(1), ..Default::default() }.state()))
        } else {
            Ok(v)
        }
    }

    /// 同 function.rs 的 `load`
    fn load(&mut self, addr: Option<ValueId>, l: TyAndLayout<'tcx>) -> C<V> {
        let Some(addr) = addr else { return Ok(V::Zst) };
        Ok(match self.repr(l) {
            Repr::Zst => V::Zst,
            Repr::Scalar(s) => V::Imm(self.load_scalar(addr, s)?),
            Repr::Pair(a, b, off) => {
                let x = self.load_scalar(addr, a)?;
                let hi = self.gep_in(self.cur, addr, off.bytes());
                let y = self.load_scalar(hi, b)?;
                V::Pair(x, y)
            }
            Repr::Mem => V::Mem(addr),
        })
    }

    /// 同 function.rs 的 `store`
    fn store(&mut self, v: V, addr: Option<ValueId>, l: TyAndLayout<'tcx>) -> C<()> {
        let Some(addr) = addr else { return Ok(()) };
        match (v, self.repr(l)) {
            (V::Zst, _) | (_, Repr::Zst) => Ok(()),
            (V::Imm(x), Repr::Scalar(s)) => self.store_scalar_in(self.cur, x, addr, s),
            (V::Pair(x, y), Repr::Pair(a, b, off)) => {
                self.store_scalar_in(self.cur, x, addr, a)?;
                let hi = self.gep_in(self.cur, addr, off.bytes());
                self.store_scalar_in(self.cur, y, hi, b)
            }
            (V::Mem(src), _) => {
                self.memcpy(addr, src, l.size.bytes());
                Ok(())
            }
            _ => Err(Uncovered),
        }
    }

    /// 同 function.rs 的 `place`：ZST 没有地址
    fn place(&mut self, p: Place<'tcx>) -> C<(Option<ValueId>, TyAndLayout<'tcx>)> {
        let (pv, l) = self.place_addr(p)?;
        Ok((if l.is_zst() { None } else { pv.addr }, l))
    }

    /// 同 function.rs 的 `place_addr`：位置的地址与元数据，ZST 也保留地址
    fn place_addr(&mut self, place: Place<'tcx>) -> C<(Pv, TyAndLayout<'tcx>)> {
        let mut pty = mir::PlaceTy::from_ty(self.local_ty(place.local));
        let mut pv = Pv { addr: self.locals[place.local.as_usize()], meta: None };
        for elem in place.projection {
            let l = self.place_layout(pty);
            pv = self.project(pv, l, elem)?;
            let next = pty.projection_ty(self.cx.tcx, elem);
            pty = mir::PlaceTy { ty: self.mono(next.ty), variant_index: next.variant_index };
        }
        Ok((pv, self.place_layout(pty)))
    }

    fn place_layout(&self, pty: mir::PlaceTy<'tcx>) -> TyAndLayout<'tcx> {
        let l = self.layout(pty.ty);
        match pty.variant_index {
            Some(v) => l.for_variant(&self.cx, v),
            None => l,
        }
    }

    /// 同 function.rs 的 `project`（尾里有 trait 对象、偏移要按运行时对齐取整的字段还没覆盖）
    fn project(&mut self, pv: Pv, l: TyAndLayout<'tcx>, elem: mir::PlaceElem<'tcx>) -> C<Pv> {
        use mir::ProjectionElem as E;
        Ok(match elem {
            E::Deref => match self.load(pv.addr, l)? {
                V::Imm(p) => Pv { addr: Some(p), meta: None },
                V::Pair(p, m) => Pv { addr: Some(p), meta: Some(m) },
                _ => return Err(Uncovered),
            },
            E::Field(f, fty) => {
                let off = l.fields.offset(f.as_usize()).bytes();
                let fl = self.layout(self.mono(fty));
                let unsized_tail = !fl.is_sized();
                let dyn_align = unsized_tail && !matches!(fl.ty.kind(), ty::Slice(_) | ty::Str) && !matches!(l.ty.kind(), ty::Adt(d, _) if d.repr().packed());
                if dyn_align && pv.addr.is_some() && pv.meta.is_some() {
                    return Err(Uncovered);
                }
                let addr = pv.addr.map(|a| self.gep_in(self.cur, a, off));
                Pv { addr, meta: if unsized_tail { pv.meta } else { None } }
            }
            E::Index(i) => {
                let il = self.layout(self.local_ty(i));
                let V::Imm(idx) = self.load(self.locals[i.as_usize()], il)? else { return Err(Uncovered) };
                self.index(pv, l, idx)?
            }
            E::ConstantIndex { offset, from_end: false, .. } => {
                let isz = self.cx.isize_ty();
                let idx = self.int_const(&isz, i128::from(offset));
                self.index(pv, l, idx)?
            }
            E::ConstantIndex { offset, from_end: true, .. } => {
                let isz = self.cx.isize_ty();
                let len = self.len_of(&pv, l)?;
                let k = self.int_const(&isz, i128::from(offset));
                let idx = self.bin(Bin::Sub, len, k, isz);
                self.index(pv, l, idx)?
            }
            E::Subslice { from, to, from_end } => {
                let isz = self.cx.isize_ty();
                let meta = if from_end {
                    let len = self.len_of(&pv, l)?;
                    let k = self.int_const(&isz, i128::from(from + to));
                    Some(self.bin(Bin::Sub, len, k, isz.clone()))
                } else {
                    None
                };
                let idx = self.int_const(&isz, i128::from(from));
                let p = self.index(pv, l, idx)?;
                Pv { addr: p.addr, meta }
            }
            E::Downcast(..) | E::OpaqueCast(_) | E::UnwrapUnsafeBinder(_) => pv,
            _ => return Err(Uncovered),
        })
    }

    /// 同 function.rs 的 `len_of`
    fn len_of(&mut self, pv: &Pv, l: TyAndLayout<'tcx>) -> C<ValueId> {
        match (l.ty.kind(), pv.meta) {
            (ty::Slice(_), Some(m)) => Ok(m),
            (ty::Array(_, n), _) => {
                let n = self.mono(*n).try_to_target_usize(self.cx.tcx).expect("单态化后数组长度已知");
                let isz = self.cx.isize_ty();
                Ok(self.int_const(&isz, i128::from(n)))
            }
            _ => Err(Uncovered),
        }
    }

    /// 同 function.rs 的 `index`
    fn index(&mut self, pv: Pv, l: TyAndLayout<'tcx>, idx: ValueId) -> C<Pv> {
        let elem = match l.ty.kind() {
            ty::Array(e, _) | ty::Slice(e) => self.layout(*e),
            _ => return Err(Uncovered),
        };
        let Some(addr) = pv.addr else { return Ok(Pv { addr: None, meta: None }) };
        let esz = elem.size.bytes();
        if esz == 0 {
            return Ok(Pv { addr: Some(addr), meta: None });
        }
        Ok(Pv { addr: Some(self.gep_dyn(addr, idx, esz, GEP_INBOUNDS_NUW)), meta: None })
    }

    /// 同 function.rs 的 `gep_dyn`：动态下标（`rawConstantIndices` 里 i32::MIN 占位）
    fn gep_dyn(&mut self, addr: ValueId, idx: ValueId, esz: u64, flags: i128) -> ValueId {
        let g = mliruno::format::dialects::llvm::GEPOp {
            base: addr,
            dynamic_indices: vec![idx],
            raw_constant_indices: build::dense_array(32, &[i128::from(i32::MIN)]),
            elem_type: Attribute::Type(build::bytes(esz as usize)),
            no_wrap_flags: Some(build::int_attr(flags, 32)),
            res: build::ptr(),
            ..Default::default()
        };
        self.val(mliruno::format::dialects::llvm::GEPOp::NAME, g.state())
    }

    /// 同 function.rs 的 `memcpy`
    fn memcpy(&mut self, dst: ValueId, src: ValueId, size: u64) {
        if size == 0 {
            return;
        }
        let isz = self.cx.isize_ty();
        let n = self.int_const(&isz, i128::from(size));
        let m = MemcpyOp { dst, src, len: n, is_volatile: Attribute::Bool(false), ..Default::default() };
        self.push(MemcpyOp::NAME, m.state());
    }

    // ---------- 函数 ----------

    /// 同 function.rs 的 `ref_attrs`：引用形参的 `arg_attrs` 字典
    fn ref_attrs(&self, ty: Ty<'tcx>, sized: bool) -> Option<Vec<NamedAttr<'static>>> {
        let ty::Ref(_, inner, m) = *ty.kind() else { return None };
        let tcx = self.cx.tcx;
        let env = self.cx.typing_env();
        let flag = |name: &'static str| NamedAttr { name: Str::from(name), value: None };
        let mut d = Vec::new();
        match m {
            ty::Mutability::Not if inner.is_freeze(tcx, env) => d.extend([flag("llvm.noalias"), flag("llvm.readonly")]),
            ty::Mutability::Mut if inner.is_unpin(tcx, env) => d.push(flag("llvm.noalias")),
            _ => {}
        }
        d.extend([flag("llvm.nonnull"), flag("llvm.noundef")]);
        if !matches!(inner.kind(), ty::Dynamic(..)) {
            let l = self.layout(inner);
            d.push(NamedAttr { name: Str::from("llvm.align"), value: Some(build::int_attr(i128::from(l.align.bytes()), 64)) });
            if sized && l.is_sized() && l.size.bytes() > 0 {
                d.push(NamedAttr { name: Str::from("llvm.dereferenceable"), value: Some(build::int_attr(i128::from(l.size.bytes()), 64)) });
            }
        }
        Some(d)
    }

    /// 同 function.rs 的 `translate`：先定签名建 `llvm.func`，再在入口块落地形参、分配局部变量，最后逐块翻译
    fn function(&mut self, symbol: &str, internal: bool, reachable: &rustc_index::bit_set::DenseBitSet<BasicBlock>) -> C<()> {
        let ret = self.layout(self.local_ty(mir::RETURN_PLACE));
        // 形参：（类型, arg_attrs 字典；None 为 `{}`）
        let mut params: Vec<(Type<'static>, Option<Vec<NamedAttr<'static>>>)> = Vec::new();
        let mut any_attrs = false;
        let ret_ty = match self.repr(ret) {
            Repr::Zst => None,
            Repr::Scalar(s) => Some(self.imm_ty(s)?),
            Repr::Pair(a, b, _) => Some(build::pair(&self.imm_ty(a)?, &self.imm_ty(b)?)),
            Repr::Mem => {
                params.push((build::ptr(), Some(vec![NamedAttr { name: Str::from("llvm.sret"), value: Some(Attribute::Type(build::bytes(ret.size.bytes() as usize))) }])));
                None
            }
        };
        let sret = matches!(self.repr(ret), Repr::Mem);
        // 各形参在 `params` 里的位置（Scalar 一个、Pair 两个、Mem 一个、Zst 没有）
        let mut arg_at = Vec::new();
        for local in self.mir.args_iter() {
            let l = self.layout(self.local_ty(local));
            arg_at.push(params.len());
            match self.repr(l) {
                Repr::Zst => {}
                Repr::Scalar(s) => {
                    let d = self.ref_attrs(self.local_ty(local), true);
                    any_attrs |= d.is_some();
                    params.push((self.imm_ty(s)?, d));
                }
                Repr::Pair(a, b, _) => {
                    let d = self.ref_attrs(self.local_ty(local), false);
                    any_attrs |= d.is_some();
                    params.push((self.imm_ty(a)?, d));
                    params.push((self.imm_ty(b)?, None));
                }
                Repr::Mem => params.push((build::ptr(), None)),
            }
        }
        let tys: Vec<Type<'static>> = params.iter().map(|p| p.0.clone()).collect();
        let arg_attrs = (sret || any_attrs).then(|| Attribute::Array(params.iter().map(|p| Attribute::Dict(p.1.clone().unwrap_or_default())).collect()));
        let attrs = self.cx.tcx.codegen_instance_attrs(self.instance.def);
        let inline = attrs.inline;
        let pads = self.unwind
            && self.mir.basic_blocks.iter_enumerated().any(|(bb, d)| {
                reachable.contains(bb)
                    && matches!(&d.terminator.kind, TerminatorKind::Call { unwind: mir::UnwindAction::Cleanup(_) | mir::UnwindAction::Terminate(_), .. })
            });
        // 同 function.rs：有 eh_personality 语言项用它的符号，没有时用外部的 `rust_eh_personality`
        let personality_sym = pads.then(|| match self.cx.tcx.lang_items().eh_personality() {
            Some(def_id) => self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string(),
            None => String::from("rust_eh_personality"),
        });
        let personality = personality_sym.as_deref().map(sym_attr);
        let f = LLVMFuncOp {
            sym_name: Attribute::Str { lit: Str::from(symbol.to_string()), ty: None },
            function_type: Attribute::Type(build::func_type(&tys, ret_ty.as_ref())),
            linkage: internal.then(|| build::dialect_attr("llvm.linkage", "internal")),
            arg_attrs,
            no_inline: matches!(inline, rustc_attr_ir::InlineAttr::Never),
            always_inline: matches!(inline, rustc_attr_ir::InlineAttr::Always | rustc_attr_ir::InlineAttr::Force { .. }),
            inline_hint: matches!(inline, rustc_attr_ir::InlineAttr::Hint),
            cold: attrs.flags.contains(rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags::COLD),
            personality,
            ..Default::default()
        };
        let top = self.ssa.top();
        let func: OpId = self.ssa.create(LLVMFuncOp::NAME, f.state());
        self.ssa.op_mut(func).insert(At::End(top));
        let region = self.ssa.op(func).region(0);
        self.region = region;
        self.entry = self.ssa.region_mut(region).add_block();
        let args: Vec<ValueId> = tys.iter().enumerate().map(|(i, t)| self.ssa.block_mut(self.entry).insert_arg(i, t.clone(), None)).collect();
        for bb in self.mir.basic_blocks.indices() {
            let _ = bb;
            let blk = self.ssa.region_mut(region).add_block();
            self.blocks.push(blk);
        }
        self.cur = self.entry;
        if sret {
            self.locals[mir::RETURN_PLACE.as_usize()] = Some(args[0]);
        }
        if ret_ty.is_some() {
            self.alloca_local(mir::RETURN_PLACE, ret);
        }
        for (i, local) in self.mir.args_iter().enumerate() {
            let l = self.layout(self.local_ty(local));
            let at = arg_at[i];
            match self.repr(l) {
                Repr::Zst => {}
                Repr::Scalar(s) => {
                    let addr = self.alloca_local(local, l);
                    self.store_scalar_in(self.entry, args[at], addr, s)?;
                }
                Repr::Pair(a, b, off) => {
                    let addr = self.alloca_local(local, l);
                    self.store_scalar_in(self.entry, args[at], addr, a)?;
                    let hi = self.gep_in(self.entry, addr, off.bytes());
                    self.store_scalar_in(self.entry, args[at + 1], hi, b)?;
                }
                Repr::Mem => self.locals[local.as_usize()] = Some(args[at]),
            }
        }
        for local in self.mir.vars_and_temps_iter() {
            let l = self.layout(self.local_ty(local));
            if !l.is_zst() {
                self.alloca_local(local, l);
            }
        }
        for (bb, data) in self.mir.basic_blocks.iter_enumerated() {
            self.cur = self.blocks[bb.as_usize()];
            if !reachable.contains(bb) {
                self.push(UnreachableOp::NAME, UnreachableOp::default().state());
                continue;
            }
            for stmt in &data.statements {
                self.statement(&stmt.kind)?;
            }
            self.terminator(&data.terminator.kind)?;
        }
        self.landing_pads();
        // 同 function.rs：personality 的声明在函数体之后记（声明表先记的为准）
        if let Some(sym) = &personality_sym {
            self.declare(sym, &[], Some(&Type::int(32)));
        }
        let first = self.blocks[0];
        self.push_in(self.entry, BrOp::NAME, BrOp { dest: first, ..Default::default() }.state());
        Ok(())
    }

    // ---------- 语句 ----------

    /// 同 function.rs 的 `statement`（只到覆盖了的部分）
    fn statement(&mut self, kind: &StatementKind<'tcx>) -> C<()> {
        match kind {
            StatementKind::Assign(a) => {
                let (dest, rv) = &**a;
                let (addr, l) = self.place(*dest)?;
                let v = self.rvalue(rv, l)?;
                self.store(v, addr, l)
            }
            StatementKind::Intrinsic(i) if matches!(&**i, mir::NonDivergingIntrinsic::Assume(_)) => Ok(()),
            StatementKind::Intrinsic(_) | StatementKind::SetDiscriminant { .. } => Err(Uncovered),
            StatementKind::StorageLive(local) | StatementKind::StorageDead(local) => {
                if local.as_usize() > self.mir.arg_count
                    && let Some(p) = self.locals[local.as_usize()]
                {
                    if matches!(kind, StatementKind::StorageLive(_)) {
                        self.push(LifetimeStartOp::NAME, LifetimeStartOp { ptr: p, ..Default::default() }.state());
                    } else {
                        self.push(LifetimeEndOp::NAME, LifetimeEndOp { ptr: p, ..Default::default() }.state());
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    // ---------- 操作数与常量 ----------

    /// 同 function.rs 的 `operand`
    fn operand(&mut self, op: &Operand<'tcx>) -> C<V> {
        match op {
            Operand::Copy(p) | Operand::Move(p) => {
                let (addr, l) = self.place(*p)?;
                self.load(addr, l)
            }
            Operand::Constant(c) => self.constant(c),
            Operand::RuntimeChecks(c) => {
                let on = c.value(self.cx.tcx.sess);
                Ok(V::Imm(self.val(ConstantOp::NAME, ConstantOp { value: Attribute::Bool(on), res: Type::int(1), ..Default::default() }.state())))
            }
        }
    }

    /// 同 function.rs 的 `constant` / `const_value`（只到标量整数）
    fn constant(&mut self, c: &mir::ConstOperand<'tcx>) -> C<V> {
        let cv = self.mono(c.const_);
        let l = self.layout(cv.ty());
        if l.is_zst() {
            return Ok(V::Zst);
        }
        let Ok(val) = cv.eval(self.cx.tcx, self.cx.typing_env(), c.span) else { return Err(Uncovered) };
        match (val, self.repr(l)) {
            (mir::ConstValue::Scalar(ConstScalar::Int(i)), Repr::Scalar(s)) => Ok(V::Imm(self.scalar_const(s, i.to_bits(i.size()))?)),
            _ => Err(Uncovered),
        }
    }

    /// 同 function.rs 的 `scalar_const`（浮点除外）
    fn scalar_const(&mut self, s: Scalar, bits: u128) -> C<ValueId> {
        let t = self.imm_ty(s)?;
        Ok(match s.primitive() {
            Primitive::Bool => self.val(ConstantOp::NAME, ConstantOp { value: Attribute::Bool(bits != 0), res: Type::int(1), ..Default::default() }.state()),
            Primitive::Int(i, _) => {
                let w = i.size().bits() as u32;
                let v = ((bits << (128 - w)) as i128) >> (128 - w);
                self.int_const(&t, v)
            }
            Primitive::Float(_) => return Err(Uncovered),
            Primitive::Pointer(_) if bits == 0 => self.val(ZeroOp::NAME, ZeroOp { res: build::ptr(), ..Default::default() }.state()),
            Primitive::Pointer(_) => {
                let isz = self.cx.isize_ty();
                let n = self.int_const(&isz, bits as i128);
                self.val(IntToPtrOp::NAME, IntToPtrOp { arg: n, res: build::ptr(), ..Default::default() }.state())
            }
        })
    }

    fn imm(&mut self, op: &Operand<'tcx>) -> C<ValueId> {
        match self.operand(op)? {
            V::Imm(v) => Ok(v),
            _ => Err(Uncovered),
        }
    }

    // ---------- 右值 ----------

    /// 同 function.rs 的 `rvalue`（只到覆盖了的部分）
    fn rvalue(&mut self, rv: &Rvalue<'tcx>, dest: TyAndLayout<'tcx>) -> C<V> {
        match rv {
            Rvalue::Use(op, _) => self.operand(op),
            Rvalue::CopyForDeref(p) => {
                let (addr, l) = self.place(*p)?;
                self.load(addr, l)
            }
            Rvalue::Ref(_, _, p) | Rvalue::RawPtr(_, p) | Rvalue::Reborrow(_, _, p) => {
                let (pv, _) = self.place_addr(*p)?;
                let addr = match pv.addr {
                    Some(a) => a,
                    None => {
                        let isz = self.cx.isize_ty();
                        let n = self.int_const(&isz, dest.align.bytes().max(1) as i128);
                        self.val(IntToPtrOp::NAME, IntToPtrOp { arg: n, res: build::ptr(), ..Default::default() }.state())
                    }
                };
                Ok(match pv.meta {
                    Some(m) => V::Pair(addr, m),
                    None => V::Imm(addr),
                })
            }
            Rvalue::BinaryOp(op, ab) => self.binary(*op, &ab.0, &ab.1, dest),
            _ => Err(Uncovered),
        }
    }

    fn bin(&mut self, op: Bin, lhs: ValueId, rhs: ValueId, res: Type<'static>) -> ValueId {
        let (name, state) = match op {
            Bin::Add => (AddOp::NAME, AddOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::Sub => (SubOp::NAME, SubOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::Mul => (MulOp::NAME, MulOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::SDiv => (SDivOp::NAME, SDivOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::UDiv => (UDivOp::NAME, UDivOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::SRem => (SRemOp::NAME, SRemOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::URem => (URemOp::NAME, URemOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::And => (AndOp::NAME, AndOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::Or => (OrOp::NAME, OrOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::Xor => (XOrOp::NAME, XOrOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::Shl => (ShlOp::NAME, ShlOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::AShr => (AShrOp::NAME, AShrOp { lhs, rhs, res, ..Default::default() }.state()),
            Bin::LShr => (LShrOp::NAME, LShrOp { lhs, rhs, res, ..Default::default() }.state()),
        };
        self.val(name, state)
    }

    fn icmp(&mut self, predicate: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.val(ICmpOp::NAME, ICmpOp { lhs, rhs, predicate, res: Type::int(1), ..Default::default() }.state())
    }

    /// 同 function.rs 的 `int_resize`
    fn int_resize(&mut self, v: ValueId, from: &Type<'static>, to: &Type<'static>, signed: bool) -> ValueId {
        let bits = |t: &Type<'_>| match t {
            Type::Integer { width, .. } => *width,
            _ => 0,
        };
        let (f, t) = (bits(from), bits(to));
        if f == t {
            v
        } else if f > t {
            self.val(TruncOp::NAME, TruncOp { arg: v, res: to.clone(), ..Default::default() }.state())
        } else if signed {
            self.val(SExtOp::NAME, SExtOp { arg: v, res: to.clone(), ..Default::default() }.state())
        } else {
            self.val(ZExtOp::NAME, ZExtOp { arg: v, res: to.clone(), ..Default::default() }.state())
        }
    }

    /// 同 function.rs 的 `binary`（整数与指针标量；浮点、带溢出、offset、胖指针比较还没覆盖）
    fn binary(&mut self, op: BinOp, a: &Operand<'tcx>, b: &Operand<'tcx>, dest: TyAndLayout<'tcx>) -> C<V> {
        let lty = self.operand_ty(a);
        if lty.is_floating_point() {
            return Err(Uncovered);
        }
        let x = self.imm(a)?;
        let y = self.imm(b)?;
        let Repr::Scalar(ls) = self.repr(self.layout(lty)) else { return Err(Uncovered) };
        let t = self.imm_ty(ls)?;
        let signed = lty.is_signed();
        use BinOp::*;
        Ok(V::Imm(match op {
            Add | AddUnchecked => self.bin(Bin::Add, x, y, t),
            Sub | SubUnchecked => self.bin(Bin::Sub, x, y, t),
            Mul | MulUnchecked => self.bin(Bin::Mul, x, y, t),
            Div => self.bin(if signed { Bin::SDiv } else { Bin::UDiv }, x, y, t),
            Rem => self.bin(if signed { Bin::SRem } else { Bin::URem }, x, y, t),
            BitXor => self.bin(Bin::Xor, x, y, t),
            BitAnd => self.bin(Bin::And, x, y, t),
            BitOr => self.bin(Bin::Or, x, y, t),
            Shl | ShlUnchecked | Shr | ShrUnchecked => {
                let rty = self.operand_ty(b);
                let Repr::Scalar(rs) = self.repr(self.layout(rty)) else { return Err(Uncovered) };
                let rt = self.imm_ty(rs)?;
                let y = self.int_resize(y, &rt, &t, false);
                let y = if matches!(op, Shl | Shr) {
                    let bits = ls.size(&self.cx).bits() as i128;
                    let m = self.int_const(&t, bits - 1);
                    self.bin(Bin::And, y, m, t.clone())
                } else {
                    y
                };
                let k = match op {
                    Shl | ShlUnchecked => Bin::Shl,
                    _ if signed => Bin::AShr,
                    _ => Bin::LShr,
                };
                self.bin(k, x, y, t)
            }
            Eq | Ne | Lt | Le | Gt | Ge => {
                use ICmpPredicate as P;
                let p = match (op, signed) {
                    (Eq, _) => P::Eq,
                    (Ne, _) => P::Ne,
                    (Lt, true) => P::Slt,
                    (Lt, false) => P::Ult,
                    (Le, true) => P::Sle,
                    (Le, false) => P::Ule,
                    (Gt, true) => P::Sgt,
                    (Gt, false) => P::Ugt,
                    (_, true) => P::Sge,
                    (_, false) => P::Uge,
                };
                self.icmp(p, x, y)
            }
            Cmp => {
                // (x > y) - (x < y)
                let Repr::Scalar(ds) = self.repr(dest) else { return Err(Uncovered) };
                let rt = self.imm_ty(ds)?;
                let (gt, lt) = if signed { (ICmpPredicate::Sgt, ICmpPredicate::Slt) } else { (ICmpPredicate::Ugt, ICmpPredicate::Ult) };
                let g = self.icmp(gt, x, y);
                let l = self.icmp(lt, x, y);
                let g = self.val(ZExtOp::NAME, ZExtOp { arg: g, res: rt.clone(), ..Default::default() }.state());
                let l = self.val(ZExtOp::NAME, ZExtOp { arg: l, res: rt.clone(), ..Default::default() }.state());
                self.bin(Bin::Sub, g, l, rt)
            }
            AddWithOverflow | SubWithOverflow | MulWithOverflow | Offset => return Err(Uncovered),
        }))
    }

    // ---------- 终结符 ----------

    /// 同 function.rs 的 `terminator`（只到覆盖了的部分）
    fn terminator(&mut self, kind: &TerminatorKind<'tcx>) -> C<()> {
        match kind {
            TerminatorKind::Goto { target, .. } => self.br(*target),
            TerminatorKind::FalseEdge { real_target, .. } | TerminatorKind::FalseUnwind { real_target, .. } => self.br(*real_target),
            TerminatorKind::Return => self.ret()?,
            // 清理块走完，继续展开：取回落地块存下的异常
            TerminatorKind::UnwindResume if self.unwind => {
                let (ps, ss) = self.eh_slot();
                let eh = eh_ty();
                let p = self.val(LoadOp::NAME, LoadOp { addr: ps, res: build::ptr(), ..Default::default() }.state());
                let sel = self.val(LoadOp::NAME, LoadOp { addr: ss, res: Type::int(32), ..Default::default() }.state());
                let u = self.val(PoisonOp::NAME, PoisonOp { res: eh.clone(), ..Default::default() }.state());
                let e = self.val(InsertValueOp::NAME, InsertValueOp { container: u, value: p, position: build::dense_array(64, &[0]), res: eh.clone(), ..Default::default() }.state());
                let e = self.val(InsertValueOp::NAME, InsertValueOp { container: e, value: sel, position: build::dense_array(64, &[1]), res: eh, ..Default::default() }.state());
                self.push(ResumeOp::NAME, ResumeOp { value: e, ..Default::default() }.state());
            }
            TerminatorKind::UnwindTerminate(reason) if self.unwind => self.terminate(matches!(reason, mir::UnwindTerminateReason::InCleanup)),
            TerminatorKind::Unreachable | TerminatorKind::UnwindResume | TerminatorKind::UnwindTerminate(_) | TerminatorKind::CoroutineDrop => {
                self.push(UnreachableOp::NAME, UnreachableOp::default().state());
            }
            TerminatorKind::Call { func, args, destination, target, unwind, .. } => {
                self.pad = self.landing(unwind);
                self.call(func, args, *destination)?;
                self.pad = None;
                match target {
                    Some(t) => self.br(*t),
                    None => {
                        self.push(UnreachableOp::NAME, UnreachableOp::default().state());
                    }
                }
            }
            TerminatorKind::SwitchInt { discr, targets } => {
                let ty = self.operand_ty(discr);
                let d = self.imm(discr)?;
                if ty.is_bool() {
                    let t0 = targets.target_for_value(0).as_usize();
                    let t1 = targets.target_for_value(1).as_usize();
                    let c = CondBrOp {
                        condition: d,
                        branch_weights: weights(self.cold[t1], self.cold[t0]),
                        true_dest: self.blocks[t1],
                        false_dest: self.blocks[t0],
                        ..Default::default()
                    };
                    self.push(CondBrOp::NAME, c.state());
                } else {
                    let Repr::Scalar(s) = self.repr(self.layout(ty)) else { return Err(Uncovered) };
                    if !matches!(s.primitive(), Primitive::Int(..)) {
                        return Err(Uncovered);
                    }
                    let t = self.imm_ty(s)?;
                    let w = s.size(&self.cx).bits() as u32;
                    let mut values = Vec::new();
                    let mut dests = Vec::new();
                    for (v, bb) in targets.iter() {
                        values.push(ConstVal::Int(ApInt::new(w, ((v << (128 - w)) as i128) >> (128 - w))));
                        dests.push(self.blocks[bb.as_usize()]);
                    }
                    let n = values.len();
                    let case_values = (n > 0).then(|| Const { ty: Type::vector(&[n as i64], &[false], t), values, elements: true }.into());
                    let sw = SwitchOp {
                        value: d,
                        case_values,
                        case_operand_segments: build::dense_array(32, &vec![0; n]),
                        default_destination: self.blocks[targets.otherwise().as_usize()],
                        case_destinations: dests,
                        ..Default::default()
                    };
                    self.push(SwitchOp::NAME, sw.state());
                }
            }
            _ => return Err(Uncovered),
        }
        Ok(())
    }

    // ---------- 调用与展开（同 function.rs 的 call / emit_call / landing / landing_pads） ----------

    /// 同 function.rs 的 `declare`：本函数用到的外部函数声明（声明还是文本，与旧路径共用 Unit 的声明表）
    fn declare(&mut self, sym: &str, params: &[Type<'static>], ret: Option<&Type<'static>>) {
        if !self.unit.decls.contains_key(sym) {
            let params: Vec<String> = params.iter().map(ToString::to_string).collect();
            self.unit.decls.insert(sym.to_string(), func_decl(sym, &params, ret.map(ToString::to_string).as_deref()));
        }
    }

    /// 同 function.rs 的 `landing`：调用展开时去的落地块（每个调用点一个，放在函数末尾）
    fn landing(&mut self, a: &mir::UnwindAction) -> Option<BlockId> {
        if !self.unwind {
            return None;
        }
        let to = match a {
            mir::UnwindAction::Cleanup(bb) => Ok(bb.as_usize()),
            mir::UnwindAction::Terminate(reason) => Err(matches!(reason, mir::UnwindTerminateReason::InCleanup)),
            mir::UnwindAction::Continue | mir::UnwindAction::Unreachable => return None,
        };
        let b = self.ssa.region_mut(self.region).add_block();
        self.pads.push((b, to));
        Some(b)
    }

    /// 同 function.rs 的 `eh_slot`：（指针槽, 选择子槽），入口块里分配，用到时才分配
    fn eh_slot(&mut self) -> (ValueId, ValueId) {
        if let Some(s) = self.eh_slot {
            return s;
        }
        let s = (self.alloca_of(build::ptr(), 1, 8), self.alloca_of(Type::int(32), 1, 4));
        self.eh_slot = Some(s);
        s
    }

    /// 同 function.rs 的 `terminate`：调展开中止的语言项函数，后面不可达
    fn terminate(&mut self, in_cleanup: bool) {
        use rustc_attr_ir::LangItem;
        let item = if in_cleanup { LangItem::PanicInCleanup } else { LangItem::PanicCannotUnwind };
        let def_id = self.cx.tcx.require_lang_item(item, rustc_span::DUMMY_SP);
        let sym = self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string();
        self.declare(&sym, &[], None);
        let c = CallOp { callee: Some(sym_attr(&sym)), op_bundle_sizes: build::dense_array(32, &[]), ..Default::default() };
        self.push(CallOp::NAME, c.state());
        self.push(UnreachableOp::NAME, UnreachableOp::default().state());
    }

    /// 同 function.rs 的 `landing_pads`
    fn landing_pads(&mut self) {
        for (b, to) in core::mem::take(&mut self.pads) {
            self.cur = b;
            let eh = eh_ty();
            let e = self.val(LandingpadOp::NAME, LandingpadOp { cleanup: true, res: eh, ..Default::default() }.state());
            match to {
                Ok(bb) => {
                    let (ps, ss) = self.eh_slot();
                    let p = self.val(ExtractValueOp::NAME, ExtractValueOp { container: e, position: build::dense_array(64, &[0]), res: build::ptr(), ..Default::default() }.state());
                    let sel = self.val(ExtractValueOp::NAME, ExtractValueOp { container: e, position: build::dense_array(64, &[1]), res: Type::int(32), ..Default::default() }.state());
                    self.push(StoreOp::NAME, StoreOp { value: p, addr: ps, ..Default::default() }.state());
                    self.push(StoreOp::NAME, StoreOp { value: sel, addr: ss, ..Default::default() }.state());
                    let dest = self.blocks[bb];
                    self.push(BrOp::NAME, BrOp { dest, ..Default::default() }.state());
                }
                Err(in_cleanup) => self.terminate(in_cleanup),
            }
        }
    }

    /// 同 function.rs 的 `c_vec` 是否给出向量类型：外部调用约定在 aarch64 上按向量寄存器传的短向量（新路径不覆盖）
    fn c_vec(&self, l: TyAndLayout<'tcx>) -> bool {
        matches!(l.backend_repr, BackendRepr::SimdVector { .. })
            && self.cx.tcx.sess.target.arch == rustc_target::spec::Arch::AArch64
            && matches!(l.size.bytes(), 8 | 16)
    }

    /// 同 function.rs 的 `emit_call`：有落地块时发 `llvm.invoke`，正常出口是紧接着当前块的新块
    fn emit_call(&mut self, c: CallOp) -> Option<ValueId> {
        let Some(lp) = self.pad.take() else {
            return self.push(CallOp::NAME, c.state());
        };
        let at = self.ssa.region(self.region).blocks().iter().position(|b| *b == self.cur).expect("当前块在函数体里");
        let cont = self.ssa.region_mut(self.region).insert_block(at + 1);
        let inv = InvokeOp {
            callee_operands: c.callee_operands,
            callee: c.callee,
            arg_attrs: c.arg_attrs,
            op_bundle_sizes: c.op_bundle_sizes,
            normal_dest: cont,
            unwind_dest: lp,
            result: c.result,
            ..Default::default()
        };
        let r = self.push(InvokeOp::NAME, inv.state());
        self.cur = cont;
        r
    }

    /// 同 function.rs 的 `call`（直接调用与函数指针；内建函数、虚调用、track_caller、rust-call、`llvm.*`、
    /// 外部调用约定的短向量还没覆盖）
    fn call(&mut self, func: &Operand<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<()> {
        let tcx = self.cx.tcx;
        let fty = self.operand_ty(func);
        // 被调用者：直接调用记符号（Ok），经函数指针的记指针值（Err）
        let callee: Result<String, ValueId> = match *fty.kind() {
            ty::FnDef(def_id, gargs) => {
                let gargs = gargs.no_bound_vars().ok_or(Uncovered)?;
                let inst = Instance::expect_resolve(tcx, self.cx.typing_env(), def_id, gargs, rustc_span::DUMMY_SP);
                match inst.def {
                    ty::InstanceKind::Intrinsic(_) | ty::InstanceKind::Virtual(..) => return Err(Uncovered),
                    // 空的析构：不调用
                    ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, None)) => return Ok(()),
                    _ => {
                        if inst.def.requires_caller_location(tcx) {
                            return Err(Uncovered);
                        }
                        let sym = tcx.symbol_name(inst).name;
                        if sym.starts_with("llvm.") {
                            return Err(Uncovered);
                        }
                        Ok(sym.to_string())
                    }
                }
            }
            ty::FnPtr(..) => Err(self.imm(func)?),
            _ => return Err(Uncovered),
        };
        if matches!(fty.kind(), ty::FnDef(..) | ty::FnPtr(..)) && fty.fn_sig(tcx).abi() == rustc_abi::ExternAbi::RustCall {
            return Err(Uncovered);
        }
        let (daddr, dl) = self.place(dest)?;
        let callee_foreign = foreign_abi(self.cx, fty);
        if callee_foreign && matches!(self.repr(dl), Repr::Mem) && self.c_vec(dl) {
            return Err(Uncovered);
        }
        let mut vals = Vec::new();
        let mut tys = Vec::new();
        let ret_ty = match self.repr(dl) {
            Repr::Zst => None,
            Repr::Scalar(s) => Some(self.imm_ty(s)?),
            Repr::Pair(a, b, _) => Some(build::pair(&self.imm_ty(a)?, &self.imm_ty(b)?)),
            Repr::Mem => {
                vals.push(daddr.expect("非 ZST 有地址"));
                tys.push(build::ptr());
                None
            }
        };
        let mut items = Vec::with_capacity(args.len());
        for a in args {
            let l = self.layout(self.operand_ty(&a.node));
            let v = self.operand(&a.node)?;
            items.push((v, l));
        }
        for (v, l) in items {
            match (v, self.repr(l)) {
                (V::Zst, _) | (_, Repr::Zst) => {}
                (V::Imm(v), Repr::Scalar(s)) => {
                    vals.push(v);
                    tys.push(self.imm_ty(s)?);
                }
                (V::Pair(x, y), Repr::Pair(sa, sb, _)) => {
                    vals.push(x);
                    vals.push(y);
                    tys.push(self.imm_ty(sa)?);
                    tys.push(self.imm_ty(sb)?);
                }
                (V::Mem(_), _) if callee_foreign && self.c_vec(l) => return Err(Uncovered),
                (V::Mem(src), _) => {
                    // 被调用方拥有实参：传一份拷贝
                    let tmp = self.alloca_of(Type::int(8), l.size.bytes().max(1), l.align.bytes());
                    self.memcpy(tmp, src, l.size.bytes());
                    vals.push(tmp);
                    tys.push(build::ptr());
                }
                _ => return Err(Uncovered),
            }
        }
        if let Ok(sym) = &callee {
            self.declare(sym, &tys, ret_ty.as_ref());
        }
        // 结果经首个实参的地址返回：标上 `llvm.sret`（同 sret_attrs）
        let arg_attrs = matches!(self.repr(dl), Repr::Mem).then(|| {
            let mut ds = vec![Attribute::Dict(vec![NamedAttr { name: Str::from("llvm.sret"), value: Some(Attribute::Type(build::bytes(dl.size.bytes() as usize))) }])];
            ds.extend(std::iter::repeat_n(Attribute::Dict(Vec::new()), vals.len().saturating_sub(1)));
            Attribute::Array(ds)
        });
        let (callee_attr, operands) = match callee {
            Ok(sym) => (Some(sym_attr(&sym)), vals),
            Err(f) => {
                let mut ops = vec![f];
                ops.extend(vals);
                (None, ops)
            }
        };
        let c = CallOp { callee_operands: operands, callee: callee_attr, op_bundle_sizes: build::dense_array(32, &[]), arg_attrs, result: ret_ty.clone().into_iter().collect(), ..Default::default() };
        let r = self.emit_call(c);
        if let Some(rt) = ret_ty {
            let r = r.expect("有结果的调用");
            let v = match self.repr(dl) {
                Repr::Pair(a, b, _) => {
                    let (ta, tb) = (self.imm_ty(a)?, self.imm_ty(b)?);
                    let x = self.val(ExtractValueOp::NAME, ExtractValueOp { container: r, position: build::dense_array(64, &[0]), res: ta, ..Default::default() }.state());
                    let y = self.val(ExtractValueOp::NAME, ExtractValueOp { container: r, position: build::dense_array(64, &[1]), res: tb, ..Default::default() }.state());
                    V::Pair(x, y)
                }
                _ => V::Imm(r),
            };
            let _ = rt;
            self.store(v, daddr, dl)?;
        }
        Ok(())
    }

    fn br(&mut self, bb: BasicBlock) {
        let dest = self.blocks[bb.as_usize()];
        self.push(BrOp::NAME, BrOp { dest, ..Default::default() }.state());
    }

    /// 同 function.rs 的 `ret`（外部调用约定的短向量除外：那种函数整个没覆盖）
    fn ret(&mut self) -> C<()> {
        let l = self.layout(self.local_ty(mir::RETURN_PLACE));
        match self.repr(l) {
            Repr::Zst | Repr::Mem => {
                self.push(ReturnOp::NAME, ReturnOp::default().state());
            }
            Repr::Scalar(s) => {
                let addr = self.locals[0].expect("返回值有地址");
                let v = self.load_scalar(addr, s)?;
                self.push(ReturnOp::NAME, ReturnOp { arg: vec![v], ..Default::default() }.state());
            }
            Repr::Pair(a, b, _) => {
                let addr = self.locals[0];
                let V::Pair(x, y) = self.load(addr, l)? else { return Err(Uncovered) };
                let st = build::pair(&self.imm_ty(a)?, &self.imm_ty(b)?);
                let u = self.val(UndefOp::NAME, UndefOp { res: st.clone(), ..Default::default() }.state());
                let u = self.val(InsertValueOp::NAME, InsertValueOp { container: u, value: x, position: build::dense_array(64, &[0]), res: st.clone(), ..Default::default() }.state());
                let u = self.val(InsertValueOp::NAME, InsertValueOp { container: u, value: y, position: build::dense_array(64, &[1]), res: st, ..Default::default() }.state());
                self.push(ReturnOp::NAME, ReturnOp { arg: vec![u], ..Default::default() }.state());
            }
        }
        Ok(())
    }
}

/// 符号引用属性（`@sym`，不是裸标识符时带引号，同 symbol_ref）
fn sym_attr(sym: &str) -> Attribute<'static> {
    Attribute::SymbolRef(vec![Str::from(symbol_ref(sym)[1..].to_string())])
}

/// 落地块得到的异常：（异常对象指针, 选择子）（同 function.rs 的 `EH_TY`）
fn eh_ty() -> Type<'static> {
    build::pair(&build::ptr(), &Type::int(32))
}

/// 同 function.rs 的 `weights`：两个去向冷热不同时的分支权重
fn weights(true_cold: bool, false_cold: bool) -> Option<Attribute<'static>> {
    if true_cold == false_cold {
        return None;
    }
    Some(build::dense_array(32, if true_cold { &[1, 2000] } else { &[2000, 1] }))
}
