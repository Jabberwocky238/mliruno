//! MIR → llvm 方言：按函数直接建 op（R39）。op 一律用 `llvm::XxxOp { .. }` 建在这个函数自己的部分
//! （从模块派生的图，见 [`Built`]）里，值是 [`ValueId`]、类型是 [`IrTy`]；函数间可并行。
//! 注释里的"同 function.rs 的 …"指 R39 之前拼文本的旧实现（已删），产物与它逐字节相同。

use rustc_abi::{BackendRepr, FieldIdx, Primitive, Scalar, Size, TagEncoding, VariantIdx, Variants};
use rustc_middle::mir::interpret::Scalar as ConstScalar;
use rustc_middle::mir::{self, BasicBlock, BinOp, Body, Local, Operand, Place, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::layout::{HasTypingEnv, LayoutOf, TyAndLayout};
use rustc_middle::ty::{self, Instance, Ty, TypeFoldable};

use mliruno::pass::{ReduceKind, VecOp};
use mliruno::context::{At, Attr, BlockId, Op, OpId, RegionId, Sym, Ty as IrTy, TypeData, ValueId};
use mliruno::format::{ApFloat, ApInt, Const, Linkage, Scalar as ConstVal};
use mliruno::format::dialects::llvm::{
    Dereferenceable, TailCallKind,
    AShrOp, AddOp, AddressOfOp, AllocaOp, BitcastOp, FAddOp, FCmpOp, FCmpPredicate, FDivOp, FMulOp, FNegOp, FPExtOp, FPToSIOp, FPToUIOp, FPTruncOp,
    FRemOp, FSubOp, PtrToIntOp, SIToFPOp, SelectOp, ThreadlocalAddressOp, UIToFPOp, BitReverseOp, ByteSwapOp, CountLeadingZerosOp,
    CountTrailingZerosOp, CtPopOp, FshlOp, FshrOp, SAddSat, SSubSat, Trap, UAddSat, USubSat, AtomicCmpXchgOp, AtomicRMWOp, FenceOp, CallIntrinsicOp, InlineAsmOp, ExtractElementOp, FAbsOp, InsertElementOp, MaxNumOp,
    MinNumOp, SMaxOp, SMinOp, ShuffleVectorOp, SqrtOp, UMaxOp, UMinOp, VectorReduceMulOp, VectorReduceSMaxOp, VectorReduceSMinOp,
    VectorReduceUMaxOp, VectorReduceUMinOp, AndOp, BrOp, CallOp, CondBrOp, ConstantOp, ExtractValueOp, ICmpOp, ICmpPredicate, InsertValueOp, IntToPtrOp, InvokeOp, LLVMFuncOp,
    LShrOp, LandingpadOp, LifetimeEndOp, PoisonOp, ResumeOp,
    LifetimeStartOp, LoadOp, MemcpyOp, MemmoveOp, MemsetOp, MulOp, OrOp, ReturnOp, SDivOp, SExtOp, SRemOp, ShlOp, StoreOp, SubOp, SwitchOp, TruncOp, UDivOp, URemOp, UndefOp,
    UnreachableOp, XOrOp, ZExtOp, ZeroOp,
};

use crate::cx::Cx;
use crate::function::{AsmArch, Reg, cold_blocks, foreign_abi, is_empty_template, unsize_pointees};

/// 不支持的构造：源码位置与说明（报给 rustc 的诊断）
pub(crate) struct Unsupported(pub(crate) rustc_span::Span, pub(crate) String);
use crate::build::Built;
use crate::globals::{FnDecl, Target, Unit};

/// 翻译里遇到不支持的构造（由 [`translate`] 换成带源码位置的 [`Unsupported`]）：说明缺什么（内建函数名……）；
/// 空的由所在的语句 / 终结符补上它的 MIR（同 R39 之前的文本路径）
pub(crate) struct Uncovered(String);

impl Uncovered {
    /// 没有具体说明（由所在的语句 / 终结符补 MIR）
    fn any() -> Self {
        Self(String::new())
    }

    /// 说明缺什么
    fn what(s: String) -> Self {
        Self(s)
    }

    /// 还没有说明时用 `mir`（语句 / 终结符的 MIR）补上
    fn or_mir(self, mir: impl FnOnce() -> String) -> Self {
        if self.0.is_empty() { Self(format!("这里的构造（MIR：`{}`）", mir())) } else { self }
    }
}

type C<T> = Result<T, Uncovered>;

/// 一个函数类型的窄整数扩展（见 `FnB::narrow_exts`）；Rust 自己的约定全空
#[derive(Default)]
struct NarrowExts {
    /// 各参数的属性
    args: Vec<Option<(Sym, Attr)>>,
    /// 返回值的属性，写成 `res_attrs`
    ret: Option<Attr>,
}

impl NarrowExts {
    /// 第 `i` 个参数的
    fn arg(&self, i: usize) -> Option<(Sym, Attr)> {
        self.args.get(i).cloned().flatten()
    }
}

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
/// gep 的 `inbounds`（同 function.rs 的 `GEP_INBOUNDS`）
const GEP_INBOUNDS: i128 = 3;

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
    cx: Cx<'tcx, 's>,
    instance: Instance<'tcx>,
    mir: &'tcx Body<'tcx>,
    /// 本函数的局部 Unit（函数声明记在这里；没覆盖时连同它一起丢掉）
    unit: &'u mut Unit<'tcx, 's>,
    /// 本函数的部分：op 都建在这里
    part: Built,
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
    /// 当前语句 / 终结符的源信息（求 panic 的调用位置用；同 `FnCx::si`）
    si: mir::SourceInfo,
    /// `#[track_caller]` 函数的隐式最后一个形参（同 `FnCx::caller_location`）
    caller_location: Option<ValueId>,
    /// 本函数是外部调用约定（同 `FnCx::self_foreign`）
    foreign: bool,
    /// 正在建 `become` 的调用：`call` 建成保证的尾调用、直接返回它的结果，建完清掉（内建函数就地展开的不清）
    tail: bool,
    /// 入口块（alloca 与形参落地）
    entry: BlockId,
    /// MIR 基本块对应的块
    blocks: Vec<BlockId>,
    /// 正在往里发 op 的块
    cur: BlockId,
    locals: Vec<Option<ValueId>>,
    cold: Vec<bool>,
}

/// 翻译一个函数，建在 `part`（从模块派生的一部分）里；有不支持的构造时报 [`Unsupported`]（带当时的源码位置）。
/// `unit`：本函数的局部 Unit（函数声明、匿名内存记在这里，并入时按次序合进 CGU 的）
pub(crate) fn translate<'s, 'tcx>(cx: Cx<'tcx, 's>, part: Built, instance: Instance<'tcx>, unit: &mut Unit<'tcx, 's>, symbol: &str, internal: bool, unwind: bool) -> Result<Built, Unsupported> {
    let mir = cx.tcx.instance_mir(instance.def);
    let foreign = foreign_abi(cx, instance.ty(cx.tcx, cx.typing_env()));
    // 单态化后按常量分支走不到的块不翻译（其中可能调用没被收集的单态项），只留 `unreachable`
    let reachable = mir::traversal::mono_reachable_as_bitset(mir, cx.tcx, instance);
    let mut b = FnB {
        cx,
        instance,
        mir,
        unit,
        part,
        region: RegionId::default(),
        unwind,
        pad: None,
        pads: Vec::new(),
        eh_slot: None,
        si: mir::SourceInfo::outermost(mir.span),
        caller_location: None,
        foreign,
        tail: false,
        entry: BlockId::default(),
        blocks: Vec::new(),
        cur: BlockId::default(),
        locals: vec![None; mir.local_decls.len()],
        cold: cold_blocks(cx.tcx, mir),
    };
    match b.function(symbol, internal, &reachable) {
        Ok(()) => Ok(b.part),
        Err(Uncovered(what)) => Err(Unsupported(b.si.span, if what.is_empty() { String::from("这里的构造") } else { what })),
    }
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

    fn imm_ty(&self, s: Scalar) -> C<IrTy> {
        self.cx.imm_ty(s).ok_or_else(Uncovered::any)
    }

    fn mem_ty(&self, s: Scalar) -> C<IrTy> {
        self.cx.mem_ty(s).ok_or_else(Uncovered::any)
    }

    fn operand_ty(&self, op: &Operand<'tcx>) -> Ty<'tcx> {
        self.mono(op.ty(self.mir, self.cx.tcx))
    }

    // ---------- 建 op ----------

    /// 在当前块末尾建一个 op，返回它的第一个结果
    fn push(&mut self, op: &impl Op) -> Option<ValueId> {
        self.push_in(self.cur, op)
    }

    fn push_in(&mut self, block: BlockId, op: &impl Op) -> Option<ValueId> {
        self.part.push(block, op)
    }

    /// 有结果的 op
    fn val(&mut self, op: &impl Op) -> ValueId {
        self.push(op).expect("op 有结果")
    }

    fn int_const_in(&mut self, block: BlockId, ty: IrTy, v: i128) -> ValueId {
        let width = self.cx.int_width(ty).expect("整数常量的类型是整数");
        let c = ConstantOp { value: self.cx.int_attr(v, width), res: ty, ..Default::default() };
        self.push_in(block, &c).expect("常量有结果")
    }

    /// 同 function.rs 的 `int_const`
    fn int_const(&mut self, ty: IrTy, v: i128) -> ValueId {
        self.int_const_in(self.cur, ty, v)
    }

    /// 同 function.rs 的 `alloca_of`：在入口块分配 `count` 个 `elem`
    fn alloca_of(&mut self, elem: IrTy, count: u64, align: u64) -> ValueId {
        let isz = self.cx.isize_ty();
        let n = self.int_const_in(self.entry, isz, i128::from(count));
        let a = AllocaOp { array_size: n, alignment: Some(self.cx.int_attr(i128::from(align), 64)), elem_type: self.cx.type_attr(elem), res: self.cx.ptr(), ..Default::default() };
        self.push_in(self.entry, &a).expect("alloca 有结果")
    }

    /// 同 function.rs 的 `alloca_local`
    fn alloca_local(&mut self, local: Local, l: TyAndLayout<'tcx>) -> ValueId {
        let p = match self.repr(l) {
            Repr::Scalar(s) if let Some(t) = self.cx.mem_ty(s) => self.alloca_of(t, 1, l.align.bytes()),
            _ => self.alloca_of(IrTy::I8, l.size.bytes().max(1), l.align.bytes()),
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
            raw_constant_indices: self.cx.dense_array(32, &[i128::from(off)]),
            elem_type: self.cx.type_attr(IrTy::I8),
            no_wrap_flags: Some(self.cx.int_attr(7, 32)),
            res: self.cx.ptr(),
            ..Default::default()
        };
        self.push_in(block, &g).expect("gep 有结果")
    }

    /// 同 function.rs 的 `store_scalar_to`
    fn store_scalar_in(&mut self, block: BlockId, v: ValueId, addr: ValueId, s: Scalar) -> C<()> {
        // 同 `mem_ty`：x87 浮点没有类型（不覆盖）
        self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) {
            self.push_in(block, &ZExtOp { arg: v, res: mliruno::context::Ty::I8, ..Default::default() }).expect("zext 有结果")
        } else {
            v
        };
        self.push_in(block, &StoreOp { value: v, addr, ..Default::default() });
        Ok(())
    }

    /// 同 function.rs 的 `load_scalar`
    fn load_scalar(&mut self, addr: ValueId, s: Scalar) -> C<ValueId> {
        let mt = self.mem_ty(s)?;
        // 引用、Box、NonNull 的读：读出来的指针非空（同 cg_llvm 给的 !nonnull）；能访问几个字节不知道，写 0
        let nonnull = matches!(s.primitive(), Primitive::Pointer(_)) && !s.valid_range(&self.cx).contains(0);
        let dereferenceable = nonnull.then_some(Dereferenceable { bytes: 0, mayBeNull: false });
        let v = self.val(&LoadOp { addr, dereferenceable, res: mt, ..Default::default() });
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.val(&TruncOp { arg: v, res: mliruno::context::Ty::I1, ..Default::default() }))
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
            _ => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `place`：ZST 没有地址
    fn place(&mut self, p: Place<'tcx>) -> C<(Option<ValueId>, TyAndLayout<'tcx>)> {
        let (pv, l) = self.place_pv(p)?;
        Ok((pv.addr, l))
    }

    /// 同 [`place`](Self::place)，连同元数据
    fn place_pv(&mut self, p: Place<'tcx>) -> C<(Pv, TyAndLayout<'tcx>)> {
        let (mut pv, l) = self.place_addr(p)?;
        if l.is_zst() {
            pv.addr = None;
        }
        Ok((pv, l))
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
                _ => return Err(Uncovered::any()),
            },
            E::Field(f, fty) => {
                let off = l.fields.offset(f.as_usize()).bytes();
                let fl = self.layout(self.mono(fty));
                let unsized_tail = !fl.is_sized();
                let dyn_align = unsized_tail && !matches!(fl.ty.kind(), ty::Slice(_) | ty::Str) && !matches!(l.ty.kind(), ty::Adt(d, _) if d.repr().packed());
                let addr = match (pv.addr, pv.meta) {
                    // 尾里有 trait 对象：偏移按运行时对齐向上取整（同 function.rs）
                    (Some(a), Some(meta)) if dyn_align => {
                        let isz = self.cx.isize_ty();
                        let (_, align) = self.size_and_align_of_dst(fl, meta)?;
                        let k = self.int_const(isz, i128::from(off));
                        let aligned = self.align_up(k, align);
                        Some(self.gep_dyn(a, aligned, 1, GEP_INBOUNDS))
                    }
                    (a, _) => a.map(|a| self.gep_in(self.cur, a, off)),
                };
                Pv { addr, meta: if unsized_tail { pv.meta } else { None } }
            }
            E::Index(i) => {
                let il = self.layout(self.local_ty(i));
                let V::Imm(idx) = self.load(self.locals[i.as_usize()], il)? else { return Err(Uncovered::any()) };
                self.index(pv, l, idx)?
            }
            E::ConstantIndex { offset, from_end: false, .. } => {
                let isz = self.cx.isize_ty();
                let idx = self.int_const(isz, i128::from(offset));
                self.index(pv, l, idx)?
            }
            E::ConstantIndex { offset, from_end: true, .. } => {
                let isz = self.cx.isize_ty();
                let len = self.len_of(&pv, l)?;
                let k = self.int_const(isz, i128::from(offset));
                let idx = self.bin(Bin::Sub, len, k, isz);
                self.index(pv, l, idx)?
            }
            E::Subslice { from, to, from_end } => {
                let isz = self.cx.isize_ty();
                let meta = if from_end {
                    let len = self.len_of(&pv, l)?;
                    let k = self.int_const(isz, i128::from(from + to));
                    Some(self.bin(Bin::Sub, len, k, isz))
                } else {
                    None
                };
                let idx = self.int_const(isz, i128::from(from));
                let p = self.index(pv, l, idx)?;
                Pv { addr: p.addr, meta }
            }
            E::Downcast(..) | E::OpaqueCast(_) | E::UnwrapUnsafeBinder(_) => pv,
            _ => return Err(Uncovered::any()),
        })
    }

    /// 同 function.rs 的 `len_of`
    fn len_of(&mut self, pv: &Pv, l: TyAndLayout<'tcx>) -> C<ValueId> {
        match (l.ty.kind(), pv.meta) {
            (ty::Slice(_), Some(m)) => Ok(m),
            (ty::Array(_, n), _) => {
                let n = self.mono(*n).try_to_target_usize(self.cx.tcx).expect("单态化后数组长度已知");
                let isz = self.cx.isize_ty();
                Ok(self.int_const(isz, i128::from(n)))
            }
            _ => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `index`
    fn index(&mut self, pv: Pv, l: TyAndLayout<'tcx>, idx: ValueId) -> C<Pv> {
        let elem = match l.ty.kind() {
            ty::Array(e, _) | ty::Slice(e) => self.layout(*e),
            _ => return Err(Uncovered::any()),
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
            raw_constant_indices: self.cx.dense_array(32, &[i128::from(i32::MIN)]),
            elem_type: self.cx.type_attr(self.cx.bytes(esz as usize)),
            no_wrap_flags: Some(self.cx.int_attr(flags, 32)),
            res: self.cx.ptr(),
            ..Default::default()
        };
        self.val(&g)
    }

    /// 同 function.rs 的 `memcpy`
    fn memcpy(&mut self, dst: ValueId, src: ValueId, size: u64) {
        if size == 0 {
            return;
        }
        let isz = self.cx.isize_ty();
        let n = self.int_const(isz, i128::from(size));
        self.memcpy_n(dst, src, n);
    }

    /// 同 function.rs 的 `memcpy_n`：拷贝 `n`（指针宽度的整数值）个字节
    fn memcpy_n(&mut self, dst: ValueId, src: ValueId, n: ValueId) {
        let m = MemcpyOp { dst, src, len: n, is_volatile: self.cx.bool_attr(false), ..Default::default() };
        self.push(&m);
    }

    /// `n`（指针宽度的整数值）个字节写成字节 `v`（i8）：llvm.memset 内建（同 rustc 的 LLVM 后端；常量长度的小块由选指令就地展开）
    fn memset_n(&mut self, dst: ValueId, v: ValueId, n: ValueId) {
        let m = MemsetOp { dst, val: v, len: n, is_volatile: self.cx.bool_attr(false), ..Default::default() };
        self.push(&m);
    }

    // ---------- 函数 ----------

    /// 同 function.rs 的 `ref_attrs`：引用形参的 `arg_attrs` 字典
    fn ref_attrs(&self, ty: Ty<'tcx>, sized: bool) -> Option<Vec<(Sym, Attr)>> {
        let ty::Ref(_, inner, m) = *ty.kind() else { return None };
        let tcx = self.cx.tcx;
        let env = self.cx.typing_env();
        let flag = |name: &'static str| (self.cx.sym(name), Attr::UNIT);
        let mut d = Vec::new();
        match m {
            ty::Mutability::Not if inner.is_freeze(tcx, env) => d.extend([flag("llvm.noalias"), flag("llvm.readonly")]),
            ty::Mutability::Mut if inner.is_unpin(tcx, env) => d.push(flag("llvm.noalias")),
            _ => {}
        }
        d.extend([flag("llvm.nonnull"), flag("llvm.noundef")]);
        if !matches!(inner.kind(), ty::Dynamic(..)) {
            let l = self.layout(inner);
            d.push((self.cx.sym("llvm.align"), self.cx.int_attr(i128::from(l.align.bytes()), 64)));
            if sized && l.is_sized() && l.size.bytes() > 0 {
                d.push((self.cx.sym("llvm.dereferenceable"), self.cx.int_attr(i128::from(l.size.bytes()), 64)));
            }
        }
        Some(d)
    }

    /// 形参类型不是引用、布局却是单个安全指针时（只抓一个引用的闭包、包着引用的新类型、Box），
    /// 照 rustc 的 adjust_for_rust_scalar 从 `pointee_info_at(偏移 0)` 给属性：冻结的共享引用 noalias + readonly，Unpin 的可变引用
    /// 与 Unpin、全局分配器的 Box noalias；nonnull / noundef / align；两种引用另给 dereferenceable（Box 可能在调用中途释放，不给）。
    /// 原来只有形参类型本身是引用（[`Self::ref_attrs`]）才给：hashbrown reserve_rehash 的 hasher 闭包只抓 &RandomState、按值传成
    /// 一个指针，没有属性，环里经它读的哈希种子证不出不被表的写改到，每圈重读（kern::map 的 reserve_rehash 47M 对 LLVM 31M）
    fn pointee_attrs(&self, l: TyAndLayout<'tcx>) -> Option<Vec<(Sym, Attr)>> {
        use rustc_abi::PointerKind;
        let p = l.pointee_info_at(&self.cx, Size::ZERO)?;
        let kind = p.safe?;
        // 可空（Option<&T> / Option<Box<T>> 这类以 null 为空位的）：pointee_info_at 照样给出被指向者（同 rustc），但值域含 0，
        // rustc 的 adjust_for_rust_scalar 不给 nonnull、dereferenceable 降成 dereferenceable_or_null。原来一律给 nonnull +
        // dereferenceable：std 的 thread_local lazy::Storage::get_or_init_slow 收 Option<&mut Option<T>>，None 被当成可读、
        // 读被提前到判空之前（统筹第十五轮 PTRATTR 全 feature 段错误，RandomState::new 的 KEYS）
        let BackendRepr::Scalar(sc) = l.backend_repr else { return None };
        let nullable = sc.valid_range(&self.cx).contains(0);
        let flag = |name: &'static str| (self.cx.sym(name), Attr::UNIT);
        let mut d = Vec::new();
        match kind {
            PointerKind::SharedRef { frozen: true } => d.extend([flag("llvm.noalias"), flag("llvm.readonly")]),
            PointerKind::MutableRef { unpin: true } | PointerKind::Box { unpin: true, global: true } => d.push(flag("llvm.noalias")),
            _ => {}
        }
        if !nullable {
            d.push(flag("llvm.nonnull"));
        }
        d.push(flag("llvm.noundef"));
        d.push((self.cx.sym("llvm.align"), self.cx.int_attr(i128::from(p.align.bytes()), 64)));
        if !nullable && p.size.bytes() > 0 && matches!(kind, PointerKind::SharedRef { frozen: true } | PointerKind::MutableRef { unpin: true }) {
            d.push((self.cx.sym("llvm.dereferenceable"), self.cx.int_attr(i128::from(p.size.bytes()), 64)));
        }
        Some(d)
    }

    /// 外部调用约定的函数类型 `fty`：各参数、返回值由产生它的一方做的窄整数扩展（`llvm.zeroext` / `llvm.signext`），照
    /// rustc 按目标约定算的 `fn_abi`。LLVM 编的另一方把它们当成已扩展到 32 位的来用，不写就会读到高位的垃圾。
    /// Rust 自己的约定只扩展 `bool`，它是 `i1`，在寄存器里本来就是 0 / 1，不用写
    fn narrow_exts(&self, fty: Ty<'tcx>) -> C<NarrowExts> {
        use rustc_target::callconv::{ArgAbi, ArgExtension, PassMode};
        if !foreign_abi(self.cx, fty) {
            return Ok(NarrowExts::default());
        }
        let tcx = self.cx.tcx;
        let abi = tcx.fn_abi_of_fn_ptr(self.cx.typing_env().as_query_input((fty.fn_sig(tcx), ty::List::empty()))).map_err(|_| Uncovered::any())?;
        let ext = |a: &ArgAbi<'tcx, Ty<'tcx>>| {
            let PassMode::Direct(attrs) = &a.mode else { return None };
            let name = match attrs.arg_ext {
                ArgExtension::None => return None,
                ArgExtension::Zext => "llvm.zeroext",
                ArgExtension::Sext => "llvm.signext",
            };
            Some((self.cx.sym(name), Attr::UNIT))
        };
        Ok(NarrowExts { args: abi.args.iter().map(ext).collect(), ret: ext(&abi.ret).map(|a| self.cx.dicts(vec![vec![a]])) })
    }

    /// 同 function.rs 的 `translate`：先定签名建 `llvm.func`，再在入口块落地形参、分配局部变量，最后逐块翻译
    fn function(&mut self, symbol: &str, internal: bool, reachable: &rustc_index::bit_set::DenseBitSet<BasicBlock>) -> C<()> {
        let ret = self.layout(self.local_ty(mir::RETURN_PLACE));
        // 形参：（类型, arg_attrs 字典；None 为 `{}`）
        let mut params: Vec<(IrTy, Option<Vec<(Sym, Attr)>>)> = Vec::new();
        let mut any_attrs = false;
        let ret_ty = match self.repr(ret) {
            Repr::Zst => None,
            Repr::Scalar(s) => Some(self.imm_ty(s)?),
            Repr::Pair(a, b, _) => Some(self.cx.pair(self.imm_ty(a)?, self.imm_ty(b)?)),
            Repr::Mem if self.foreign && self.c_vec(ret) => Some(self.c_vec_ty(ret)?),
            Repr::Mem => {
                params.push((self.cx.ptr(), Some(vec![(self.cx.sym("llvm.sret"), self.cx.type_attr(self.cx.bytes(ret.size.bytes() as usize)))])));
                None
            }
        };
        // 外部调用约定的短向量在寄存器里返回（`ret_ty` 有值），不经 sret
        let sret = matches!(self.repr(ret), Repr::Mem) && ret_ty.is_none();
        let narrow = self.narrow_exts(self.instance.ty(self.cx.tcx, self.cx.typing_env()))?;
        // 各形参在 `params` 里的位置（Scalar 一个、Pair 两个、Mem 一个、Zst 没有）
        let mut arg_at = Vec::new();
        for (i, local) in self.mir.args_iter().enumerate() {
            let l = self.layout(self.local_ty(local));
            arg_at.push(params.len());
            // rust-call：调用方把最后的元组拆成各字段传（同 function.rs 的 spread_arg / param）
            if self.mir.spread_arg == Some(local) {
                for j in 0..l.fields.count() {
                    match self.repr(l.field(&self.cx, j)) {
                        Repr::Zst => {}
                        Repr::Scalar(s) => params.push((self.imm_ty(s)?, None)),
                        Repr::Pair(a, b, _) => {
                            params.push((self.imm_ty(a)?, None));
                            params.push((self.imm_ty(b)?, None));
                        }
                        Repr::Mem => params.push((self.cx.ptr(), None)),
                    }
                }
                continue;
            }
            match self.repr(l) {
                Repr::Zst => {}
                Repr::Scalar(s) => {
                    let d = self.ref_attrs(self.local_ty(local), true).or_else(|| self.pointee_attrs(l)).or_else(|| narrow.arg(i).map(|a| vec![a]));
                    any_attrs |= d.is_some();
                    params.push((self.imm_ty(s)?, d));
                }
                Repr::Pair(a, b, _) => {
                    let d = self.ref_attrs(self.local_ty(local), false);
                    any_attrs |= d.is_some();
                    params.push((self.imm_ty(a)?, d));
                    params.push((self.imm_ty(b)?, None));
                }
                Repr::Mem if self.foreign && self.c_vec(l) => params.push((self.c_vec_ty(l)?, None)),
                Repr::Mem => {
                    // 按内存传的形参标 noalias（同 function.rs）
                    let d = (l.size.bytes() > 0).then(|| {
                        let flag = |name: &'static str| (self.cx.sym(name), Attr::UNIT);
                        vec![
                            flag("llvm.noalias"),
                            flag("llvm.nonnull"),
                            flag("llvm.noundef"),
                            (self.cx.sym("llvm.align"), self.cx.int_attr(i128::from(l.align.bytes()), 64)),
                            (self.cx.sym("llvm.dereferenceable"), self.cx.int_attr(i128::from(l.size.bytes()), 64)),
                        ]
                    });
                    any_attrs |= d.is_some();
                    params.push((self.cx.ptr(), d));
                }
            }
        }
        let track_caller = self.instance.def.requires_caller_location(self.cx.tcx);
        if track_caller {
            params.push((self.cx.ptr(), None));
        }
        let tys: Vec<IrTy> = params.iter().map(|p| p.0).collect();
        let arg_attrs = (sret || any_attrs).then(|| self.cx.dicts(params.iter().map(|p| p.1.clone().unwrap_or_default()).collect()));
        let attrs = self.cx.tcx.codegen_instance_attrs(self.instance.def);
        let inline = attrs.inline;
        let tcx = self.cx.tcx;
        let catches = |d: &mir::BasicBlockData<'tcx>| match &d.terminator.kind {
            TerminatorKind::Call { func, .. } => match *self.mono(func.ty(self.mir, tcx)).kind() {
                ty::FnDef(def_id, _) => tcx.intrinsic(def_id).is_some() && tcx.item_name(def_id).as_str() == "catch_unwind",
                _ => false,
            },
            _ => false,
        };
        let pads = self.unwind
            && self.mir.basic_blocks.iter_enumerated().any(|(bb, d)| {
                reachable.contains(bb)
                    && (catches(d) || matches!(
                        &d.terminator.kind,
                        TerminatorKind::Call { unwind: mir::UnwindAction::Cleanup(_) | mir::UnwindAction::Terminate(_), .. }
                            | TerminatorKind::Drop { unwind: mir::UnwindAction::Cleanup(_) | mir::UnwindAction::Terminate(_), .. }
                            | TerminatorKind::Assert { unwind: mir::UnwindAction::Cleanup(_) | mir::UnwindAction::Terminate(_), .. }
                    ))
            });
        // 同 function.rs：有 eh_personality 语言项用它的符号，没有时用外部的 `rust_eh_personality`
        let personality_sym = pads.then(|| match self.cx.tcx.lang_items().eh_personality() {
            Some(def_id) => self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string(),
            None => String::from("rust_eh_personality"),
        });
        let personality = personality_sym.as_deref().map(|s| self.cx.sym_attr(s));
        let f = LLVMFuncOp {
            sym_name: self.cx.str_attr(symbol),
            function_type: self.cx.type_attr(self.cx.func_type(&tys, ret_ty)),
            linkage: internal.then(|| Linkage::Internal),
            arg_attrs,
            res_attrs: narrow.ret,
            no_inline: matches!(inline, rustc_attr_ir::InlineAttr::Never),
            always_inline: matches!(inline, rustc_attr_ir::InlineAttr::Always | rustc_attr_ir::InlineAttr::Force { .. }),
            inline_hint: matches!(inline, rustc_attr_ir::InlineAttr::Hint),
            cold: attrs.flags.contains(rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags::COLD),
            personality,
            ..Default::default()
        };
        let func: OpId = self.part.top(&f);
        let region = self.part.cfg.op(func).regions()[0];
        self.region = region;
        self.entry = self.part.cfg.region_mut(region).add_block();
        let args: Vec<ValueId> = tys.iter().map(|&t| self.part.arg(self.entry, t)).collect();
        for bb in self.mir.basic_blocks.indices() {
            let _ = bb;
            let blk = self.part.cfg.region_mut(region).add_block();
            self.blocks.push(blk);
        }
        self.cur = self.entry;
        if sret {
            self.locals[mir::RETURN_PLACE.as_usize()] = Some(args[0]);
        }
        if ret_ty.is_some() {
            self.alloca_local(mir::RETURN_PLACE, ret);
        }
        if track_caller {
            self.caller_location = args.last().copied();
        }
        for (i, local) in self.mir.args_iter().enumerate() {
            let l = self.layout(self.local_ty(local));
            let at = arg_at[i];
            if self.mir.spread_arg == Some(local) {
                // 拼回局部变量（同 function.rs：各字段的 gep、写入都在入口块）
                let addr = self.alloca_local(local, l);
                let mut k = at;
                for j in 0..l.fields.count() {
                    let fl = l.field(&self.cx, j);
                    let a = self.gep_in(self.entry, addr, l.fields.offset(j).bytes());
                    let v = match self.repr(fl) {
                        Repr::Zst => V::Zst,
                        Repr::Scalar(_) => {
                            k += 1;
                            V::Imm(args[k - 1])
                        }
                        Repr::Pair(..) => {
                            k += 2;
                            V::Pair(args[k - 2], args[k - 1])
                        }
                        Repr::Mem => {
                            k += 1;
                            V::Mem(args[k - 1])
                        }
                    };
                    self.store(v, Some(a), fl)?;
                }
                continue;
            }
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
                Repr::Mem if self.foreign && self.c_vec(l) => {
                    // 外部调用约定的短向量：按值在向量寄存器里传进来，存进本地变量
                    let addr = self.alloca_local(local, l);
                    self.push_in(self.entry, &StoreOp { value: args[at], addr, ..Default::default() });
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
                self.push(&UnreachableOp::default());
                continue;
            }
            for stmt in &data.statements {
                self.si = stmt.source_info;
                self.statement(&stmt.kind).map_err(|e| e.or_mir(|| format!("{:?}", stmt.kind)))?;
            }
            self.si = data.terminator.source_info;
            self.terminator(&data.terminator.kind).map_err(|e| e.or_mir(|| format!("{:?}", data.terminator.kind)))?;
        }
        self.landing_pads();
        // 同 function.rs：personality 的声明在函数体之后记（声明表先记的为准）
        if let Some(sym) = &personality_sym {
            self.declare(sym, &[], Some(IrTy::I32));
        }
        let first = self.blocks[0];
        self.push_in(self.entry, &BrOp { dest: first, ..Default::default() });
        Ok(())
    }

    // ---------- 语句 ----------

    /// 同 function.rs 的 `statement`（只到覆盖了的部分）
    fn statement(&mut self, kind: &StatementKind<'tcx>) -> C<()> {
        match kind {
            StatementKind::Assign(a) => {
                let (dest, rv) = &**a;
                let (addr, l) = self.place(*dest)?;
                if let Rvalue::Aggregate(kind, ops) = rv {
                    return self.aggregate(addr, l, kind, ops);
                }
                if let Rvalue::Use(op, _) | Rvalue::Repeat(op, _) = rv
                    && self.uninit(op)
                {
                    return Ok(());
                }
                if let Rvalue::Repeat(op, count) = rv {
                    return self.repeat(addr, l, op, self.mono(*count));
                }
                let v = self.rvalue(rv, l)?;
                self.store(v, addr, l)
            }
            StatementKind::Intrinsic(i) if matches!(&**i, mir::NonDivergingIntrinsic::Assume(_)) => Ok(()),
            StatementKind::SetDiscriminant { place, variant_index } => {
                let (addr, l) = self.place(**place)?;
                self.set_discriminant(addr, l, *variant_index)
            }
            StatementKind::Intrinsic(i) => {
                let mir::NonDivergingIntrinsic::CopyNonOverlapping(c) = &**i else { return Err(Uncovered::any()) };
                let pointee = self.operand_ty(&c.dst).builtin_deref(true).ok_or_else(Uncovered::any)?;
                let size = self.cx.size_of(pointee);
                let (dst, src, count) = (self.imm(&c.dst)?, self.imm(&c.src)?, self.imm(&c.count)?);
                let isz = self.cx.isize_ty();
                let k = self.int_const(isz, i128::from(size));
                let n = self.bin(Bin::Mul, count, k, isz);
                self.memcpy_n(dst, src, n);
                Ok(())
            }
            StatementKind::StorageLive(local) | StatementKind::StorageDead(local) => {
                if local.as_usize() > self.mir.arg_count
                    && let Some(p) = self.locals[local.as_usize()]
                {
                    if matches!(kind, StatementKind::StorageLive(_)) {
                        self.push(&LifetimeStartOp { ptr: p, ..Default::default() });
                    } else {
                        self.push(&LifetimeEndOp { ptr: p, ..Default::default() });
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// 同 function.rs 的 `aggregate`
    fn aggregate(&mut self, addr: Option<ValueId>, l: TyAndLayout<'tcx>, kind: &mir::AggregateKind<'tcx>, ops: &rustc_index::IndexSlice<FieldIdx, Operand<'tcx>>) -> C<()> {
        use mir::AggregateKind as A;
        if let A::RawPtr(..) = kind {
            let data = self.operand(&ops[FieldIdx::from_u32(0)])?;
            let meta = self.operand(&ops[FieldIdx::from_u32(1)])?;
            let v = match (data, meta) {
                (V::Imm(p), V::Zst) => V::Imm(p),
                (V::Imm(p), V::Imm(m)) => V::Pair(p, m),
                _ => return Err(Uncovered::any()),
            };
            return self.store(v, addr, l);
        }
        let Some(addr) = addr else { return Ok(()) };
        let (vl, variant, active) = match kind {
            A::Adt(_, v, _, _, active) => (l.for_variant(&self.cx, *v), Some(*v), *active),
            A::Array(_) | A::Tuple | A::Closure(..) | A::CoroutineClosure(..) => (l, None, None),
            A::Coroutine(..) => (l, Some(rustc_abi::FIRST_VARIANT), None),
            A::RawPtr(..) => unreachable!("上面处理过"),
        };
        for (i, op) in ops.iter_enumerated() {
            let f = active.unwrap_or(i);
            let (off, fl) = match kind {
                A::Array(e) => {
                    let el = self.layout(self.mono(*e));
                    (el.size.bytes() * u64::from(i.as_u32()), el)
                }
                _ => (vl.fields.offset(f.as_usize()).bytes(), vl.field(&self.cx, f.as_usize())),
            };
            if self.uninit(op) {
                continue;
            }
            let v = self.operand(op)?;
            let a = self.gep_in(self.cur, addr, off);
            self.store(v, Some(a), fl)?;
        }
        if let Some(v) = variant {
            self.set_discriminant(Some(addr), l, v)?;
        }
        Ok(())
    }

    /// 同 function.rs 的 `set_discriminant`
    fn set_discriminant(&mut self, addr: Option<ValueId>, l: TyAndLayout<'tcx>, v: VariantIdx) -> C<()> {
        let Some(addr) = addr else { return Ok(()) };
        let Variants::Multiple { tag, ref tag_encoding, tag_field, .. } = l.variants else { return Ok(()) };
        let value: u128 = match *tag_encoding {
            TagEncoding::Direct => match l.ty.discriminant_for_variant(self.cx.tcx, v) {
                Some(d) => d.val,
                None => u128::from(v.as_u32()),
            },
            TagEncoding::Niche { untagged_variant, ref niche_variants, niche_start } => {
                if v == untagged_variant {
                    return Ok(());
                }
                u128::from(v.as_u32() - niche_variants.start.as_u32()).wrapping_add(niche_start)
            }
        };
        let off = l.fields.offset(tag_field.as_usize()).bytes();
        let a = self.gep_in(self.cur, addr, off);
        let c = self.scalar_const(tag, value)?;
        self.store_scalar_in(self.cur, c, a, tag)
    }

    /// 同 function.rs 的 `unary`（浮点取负还没覆盖）
    fn unary(&mut self, op: mir::UnOp, a: &Operand<'tcx>, dest: TyAndLayout<'tcx>) -> C<V> {
        if let mir::UnOp::PtrMetadata = op {
            return Ok(match self.operand(a)? {
                V::Pair(_, m) => V::Imm(m),
                _ => V::Zst,
            });
        }
        let ty = self.operand_ty(a);
        let x = self.imm(a)?;
        let Repr::Scalar(ds) = self.repr(dest) else { return Err(Uncovered::any()) };
        let t = self.imm_ty(ds)?;
        Ok(V::Imm(match op {
            mir::UnOp::Not if ty.is_bool() => {
                let one = self.val(&ConstantOp { value: self.cx.bool_attr(true), res: IrTy::I1, ..Default::default() });
                self.bin(Bin::Xor, x, one, IrTy::I1)
            }
            mir::UnOp::Not => {
                let m = self.int_const(t, -1);
                self.bin(Bin::Xor, x, m, t)
            }
            mir::UnOp::Neg if ty.is_floating_point() => self.val(&FNegOp { operand: x, res: t, ..Default::default() }),
            mir::UnOp::Neg => {
                let z = self.int_const(t, 0);
                self.bin(Bin::Sub, z, x, t)
            }
            mir::UnOp::PtrMetadata => unreachable!("上面处理过"),
        }))
    }

    /// 同 function.rs 的 `discriminant`
    fn discriminant(&mut self, p: Place<'tcx>, dest: TyAndLayout<'tcx>) -> C<V> {
        let (addr, l) = self.place(p)?;
        let Repr::Scalar(ds) = self.repr(dest) else { return Err(Uncovered::any()) };
        let dt = self.imm_ty(ds)?;
        let tcx = self.cx.tcx;
        let variant_discr = |v: VariantIdx| match l.ty.discriminant_for_variant(tcx, v) {
            Some(d) => d.val,
            None => u128::from(v.as_u32()),
        };
        match l.variants {
            Variants::Empty => Ok(V::Imm(self.val(&PoisonOp { res: dt, ..Default::default() }))),
            Variants::Single { index } => Ok(V::Imm(self.scalar_const(ds, variant_discr(index))?)),
            Variants::Multiple { tag, ref tag_encoding, tag_field, .. } => {
                let Some(addr) = addr else { return Err(Uncovered::any()) };
                let off = l.fields.offset(tag_field.as_usize()).bytes();
                let a = self.gep_in(self.cur, addr, off);
                let tt = self.imm_ty(tag)?;
                let t = self.load_scalar(a, tag)?;
                match *tag_encoding {
                    TagEncoding::Direct => {
                        let signed = matches!(tag.primitive(), Primitive::Int(_, true));
                        Ok(V::Imm(self.int_resize(t, tt, dt, signed)))
                    }
                    TagEncoding::Niche { untagged_variant, ref niche_variants, niche_start } => {
                        // 指针型 niche 按指针宽度的整数比较
                        let (t, tt, tag) = if tt == self.cx.ptr() {
                            let isz = self.cx.isize_ty();
                            let ti = self.val(&PtrToIntOp { arg: t, res: isz, ..Default::default() });
                            let int = Scalar::Initialized {
                                value: Primitive::Int(tcx.data_layout.ptr_sized_integer(), false),
                                valid_range: rustc_abi::WrappingRange::full(tcx.data_layout.pointer_size()),
                            };
                            (ti, isz, int)
                        } else {
                            (t, tt, tag)
                        };
                        let (lo, hi) = (niche_variants.start.as_u32(), niche_variants.last.as_u32());
                        let start = self.scalar_const(tag, niche_start)?;
                        let rel = self.bin(Bin::Sub, t, start, tt);
                        let span = self.scalar_const(tag, u128::from(hi - lo))?;
                        let in_niche = self.icmp(ICmpPredicate::Ule, rel, span);
                        let rel = self.int_resize(rel, tt, dt, false);
                        let base = self.scalar_const(ds, u128::from(lo))?;
                        let niche = self.bin(Bin::Add, rel, base, dt);
                        let untagged = self.scalar_const(ds, u128::from(untagged_variant.as_u32()))?;
                        Ok(V::Imm(self.select(in_niche, niche, untagged, dt)))
                    }
                }
            }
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
                Ok(V::Imm(self.val(&ConstantOp { value: self.cx.bool_attr(on), res: IrTy::I1, ..Default::default() })))
            }
        }
    }

    /// 整个没初始化的常量（`[MaybeUninit; N]`、`MaybeUninit::uninit()`）：不用写进目的地（同 cg_ssa 的 codegen_rvalue）
    fn uninit(&self, op: &Operand<'tcx>) -> bool {
        let Operand::Constant(c) = op else { return false };
        self.mono(c.const_).eval(self.cx.tcx, self.cx.typing_env(), c.span).is_ok_and(|v| v.all_bytes_uninit(self.cx.tcx))
    }

    /// 同 function.rs 的 `constant`
    fn constant(&mut self, c: &mir::ConstOperand<'tcx>) -> C<V> {
        let cv = self.mono(c.const_);
        let ty = cv.ty();
        if self.layout(ty).is_zst() {
            return Ok(V::Zst);
        }
        let Ok(val) = cv.eval(self.cx.tcx, self.cx.typing_env(), c.span) else { return Err(Uncovered::any()) };
        self.const_value(val, ty)
    }

    /// 同 function.rs 的 `const_value`
    fn const_value(&mut self, val: mir::ConstValue, ty: Ty<'tcx>) -> C<V> {
        use mir::ConstValue as K;
        let l = self.layout(ty);
        if l.is_zst() {
            return Ok(V::Zst);
        }
        match (val, self.repr(l)) {
            (K::Scalar(ConstScalar::Int(i)), Repr::Scalar(s)) => Ok(V::Imm(self.scalar_const(s, i.to_bits(i.size()))?)),
            (K::Indirect { alloc_id, offset }, Repr::Scalar(s)) => Ok(V::Imm(self.alloc_scalar(alloc_id, offset, s)?)),
            (K::Indirect { alloc_id, offset }, Repr::Pair(a, b, off)) => {
                let x = self.alloc_scalar(alloc_id, offset, a)?;
                let y = self.alloc_scalar(alloc_id, offset + off, b)?;
                Ok(V::Pair(x, y))
            }
            (K::Scalar(ConstScalar::Ptr(ptr, _)), Repr::Scalar(_)) => {
                let (prov, off) = ptr.prov_and_relative_offset();
                Ok(V::Imm(self.global_ptr(prov.alloc_id(), off.bytes())?))
            }
            (K::Slice { alloc_id, meta }, Repr::Pair(_, b, _)) => {
                let p = self.global_ptr(alloc_id, 0)?;
                let m = self.scalar_const(b, u128::from(meta))?;
                Ok(V::Pair(p, m))
            }
            (K::Indirect { alloc_id, offset }, Repr::Mem) => Ok(V::Mem(self.global_ptr(alloc_id, offset.bytes())?)),
            _ => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `alloc_scalar`：全局分配里的一个标量
    fn alloc_scalar(&mut self, id: rustc_middle::mir::interpret::AllocId, at: Size, s: Scalar) -> C<ValueId> {
        use rustc_middle::mir::interpret::{AllocError, alloc_range};
        let alloc = self.cx.tcx.global_alloc(id).unwrap_memory();
        let size = s.size(&self.cx);
        let is_ptr = matches!(s.primitive(), Primitive::Pointer(_));
        match alloc.inner().read_scalar(&self.cx, alloc_range(at, size), is_ptr) {
            Ok(ConstScalar::Int(i)) => self.scalar_const(s, i.to_bits(size)),
            Ok(ConstScalar::Ptr(ptr, _)) => {
                let (prov, off) = ptr.prov_and_relative_offset();
                self.global_ptr(prov.alloc_id(), off.bytes())
            }
            Err(AllocError::InvalidUninitBytes(_)) => {
                let t = self.imm_ty(s)?;
                Ok(self.val(&PoisonOp { res: t, ..Default::default() }))
            }
            Err(_) => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `global_ptr`：指向全局分配 `id` 偏移 `off` 处的指针
    fn global_ptr(&mut self, id: rustc_middle::mir::interpret::AllocId, off: u64) -> C<ValueId> {
        match self.unit.target(id) {
            Ok(Target::Symbol(name)) => {
                let base = self.val(&AddressOfOp { global_name: self.cx.sym_attr(&name), res: self.cx.ptr(), ..Default::default() });
                Ok(self.gep_in(self.cur, base, off))
            }
            Ok(Target::Dangling(align)) => {
                let isz = self.cx.isize_ty();
                let n = self.int_const(isz, i128::from(align.max(1) + off));
                Ok(self.val(&IntToPtrOp { arg: n, res: self.cx.ptr(), ..Default::default() }))
            }
            Err(_) => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `scalar_const`（浮点除外）
    fn scalar_const(&mut self, s: Scalar, bits: u128) -> C<ValueId> {
        let t = self.imm_ty(s)?;
        Ok(match s.primitive() {
            Primitive::Bool => self.val(&ConstantOp { value: self.cx.bool_attr(bits != 0), res: IrTy::I1, ..Default::default() }),
            Primitive::Int(i, _) => {
                let w = i.size().bits() as u32;
                let v = ((bits << (128 - w)) as i128) >> (128 - w);
                self.int_const(t, v)
            }
            Primitive::Float(f) => {
                // 按位建浮点常量（≤ 64 位经 ApFloat；f128 的位 ApFloat 装不下，暂按十六进制位型写，等 mlircontext 给出 128 位构造）
                let value = match (self.cx.ctx().ty_data(t), u64::try_from(bits)) {
                    (&TypeData::Float(kind), Ok(b)) if f.size().bits() <= 64 => match ApFloat::from_bits(kind, b) {
                        Some(v) => self.cx.float_attr(v, t),
                        None => self.cx.float_bits_attr(bits, t),
                    },
                    _ => self.cx.float_bits_attr(bits, t),
                };
                self.val(&ConstantOp { value, res: t, ..Default::default() })
            }
            Primitive::Pointer(_) if bits == 0 => self.val(&ZeroOp { res: self.cx.ptr(), ..Default::default() }),
            Primitive::Pointer(_) => {
                let isz = self.cx.isize_ty();
                let n = self.int_const(isz, bits as i128);
                self.val(&IntToPtrOp { arg: n, res: self.cx.ptr(), ..Default::default() })
            }
        })
    }

    fn imm(&mut self, op: &Operand<'tcx>) -> C<ValueId> {
        match self.operand(op)? {
            V::Imm(v) => Ok(v),
            _ => Err(Uncovered::any()),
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
                        let n = self.int_const(isz, dest.align.bytes().max(1) as i128);
                        self.val(&IntToPtrOp { arg: n, res: self.cx.ptr(), ..Default::default() })
                    }
                };
                Ok(match pv.meta {
                    Some(m) => V::Pair(addr, m),
                    None => V::Imm(addr),
                })
            }
            Rvalue::BinaryOp(op, ab) => self.binary(*op, &ab.0, &ab.1, dest),
            Rvalue::Cast(kind, op, ty) => self.cast(*kind, op, self.mono(*ty), dest),
            Rvalue::UnaryOp(op, a) => self.unary(*op, a, dest),
            Rvalue::WrapUnsafeBinder(op, _) => self.operand(op),
            // 线程局部量的地址：`threadlocal.address(addressof @x)`
            Rvalue::ThreadLocalRef(def_id) => {
                let sym = self.unit.thread_local_symbol(*def_id).map_err(|_| Uncovered::any())?;
                let a = self.val(&AddressOfOp { global_name: self.cx.sym_attr(&sym), res: self.cx.ptr(), ..Default::default() });
                Ok(V::Imm(self.val(&ThreadlocalAddressOp { global: a, res: self.cx.ptr(), ..Default::default() })))
            }
            Rvalue::Discriminant(p) => self.discriminant(*p, dest),
            _ => Err(Uncovered::any()),
        }
    }

    fn bin(&mut self, op: Bin, lhs: ValueId, rhs: ValueId, res: IrTy) -> ValueId {
        match op {
            Bin::Add => self.val(&AddOp { lhs, rhs, res, ..Default::default() }),
            Bin::Sub => self.val(&SubOp { lhs, rhs, res, ..Default::default() }),
            Bin::Mul => self.val(&MulOp { lhs, rhs, res, ..Default::default() }),
            Bin::SDiv => self.val(&SDivOp { lhs, rhs, res, ..Default::default() }),
            Bin::UDiv => self.val(&UDivOp { lhs, rhs, res, ..Default::default() }),
            Bin::SRem => self.val(&SRemOp { lhs, rhs, res, ..Default::default() }),
            Bin::URem => self.val(&URemOp { lhs, rhs, res, ..Default::default() }),
            Bin::And => self.val(&AndOp { lhs, rhs, res, ..Default::default() }),
            Bin::Or => self.val(&OrOp { lhs, rhs, res, ..Default::default() }),
            Bin::Xor => self.val(&XOrOp { lhs, rhs, res, ..Default::default() }),
            Bin::Shl => self.val(&ShlOp { lhs, rhs, res, ..Default::default() }),
            Bin::AShr => self.val(&AShrOp { lhs, rhs, res, ..Default::default() }),
            Bin::LShr => self.val(&LShrOp { lhs, rhs, res, ..Default::default() }),
        }
    }

    fn icmp(&mut self, predicate: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.val(&ICmpOp { lhs, rhs, predicate, res: mliruno::context::Ty::I1, ..Default::default() })
    }

    /// 同 function.rs 的 `int_resize`
    fn int_resize(&mut self, v: ValueId, from: IrTy, to: IrTy, signed: bool) -> ValueId {
        let bits = |t: IrTy| self.cx.int_width(t).unwrap_or(0);
        let (f, t) = (bits(from), bits(to));
        if f == t {
            v
        } else if f > t {
            self.val(&TruncOp { arg: v, res: to, ..Default::default() })
        } else if signed {
            self.val(&SExtOp { arg: v, res: to, ..Default::default() })
        } else {
            self.val(&ZExtOp { arg: v, res: to, ..Default::default() })
        }
    }

    /// 同 function.rs 的 `binary`（整数与指针标量；浮点、带溢出、offset、胖指针比较还没覆盖）
    fn binary(&mut self, op: BinOp, a: &Operand<'tcx>, b: &Operand<'tcx>, dest: TyAndLayout<'tcx>) -> C<V> {
        let lty = self.operand_ty(a);
        if let Repr::Pair(s0, s1, _) = self.repr(self.layout(lty)) {
            return self.binary_pair(op, a, b, s0, s1);
        }
        let x = self.imm(a)?;
        let y = self.imm(b)?;
        let Repr::Scalar(ls) = self.repr(self.layout(lty)) else { return Err(Uncovered::any()) };
        let t = self.imm_ty(ls)?;
        let signed = lty.is_signed();
        use BinOp::*;
        if lty.is_floating_point() {
            return self.float_binary(op, x, y, t);
        }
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
                let Repr::Scalar(rs) = self.repr(self.layout(rty)) else { return Err(Uncovered::any()) };
                let rt = self.imm_ty(rs)?;
                let y = self.int_resize(y, rt, t, false);
                let y = if matches!(op, Shl | Shr) {
                    let bits = ls.size(&self.cx).bits() as i128;
                    let m = self.int_const(t, bits - 1);
                    self.bin(Bin::And, y, m, t)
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
                let Repr::Scalar(ds) = self.repr(dest) else { return Err(Uncovered::any()) };
                let rt = self.imm_ty(ds)?;
                let (gt, lt) = if signed { (ICmpPredicate::Sgt, ICmpPredicate::Slt) } else { (ICmpPredicate::Ugt, ICmpPredicate::Ult) };
                let g = self.icmp(gt, x, y);
                let l = self.icmp(lt, x, y);
                let g = self.val(&ZExtOp { arg: g, res: rt, ..Default::default() });
                let l = self.val(&ZExtOp { arg: l, res: rt, ..Default::default() });
                self.bin(Bin::Sub, g, l, rt)
            }
            AddWithOverflow | SubWithOverflow | MulWithOverflow => {
                let w = ls.size(&self.cx).bits();
                return Ok(self.with_overflow(op, signed, x, y, t, w));
            }
            Offset => {
                let pointee = match lty.kind() {
                    ty::RawPtr(p, _) | ty::Ref(_, p, _) => self.layout(*p),
                    _ => return Err(Uncovered::any()),
                };
                let flags = if self.operand_ty(b).is_signed() { GEP_INBOUNDS } else { GEP_INBOUNDS_NUW };
                self.gep_dyn(x, y, pointee.size.bytes(), flags)
            }
        }))
    }

    /// 同 function.rs 的 `binary_pair`：胖指针按（地址，元数据）字典序、无符号比较
    fn binary_pair(&mut self, op: BinOp, a: &Operand<'tcx>, b: &Operand<'tcx>, s0: Scalar, s1: Scalar) -> C<V> {
        use ICmpPredicate as P;
        let (V::Pair(a0, a1), V::Pair(b0, b1)) = (self.operand(a)?, self.operand(b)?) else { return Err(Uncovered::any()) };
        let _ = (self.imm_ty(s0)?, self.imm_ty(s1)?);
        let i1 = IrTy::I1;
        use BinOp::*;
        let r = match op {
            Eq | Ne => {
                let p = if op == Eq { P::Eq } else { P::Ne };
                let x = self.icmp(p, a0, b0);
                let y = self.icmp(p, a1, b1);
                self.bin(if op == Eq { Bin::And } else { Bin::Or }, x, y, i1)
            }
            Lt | Le | Gt | Ge => {
                // 严格比较地址；地址相等时按元数据（含等号的比较带等号）
                let (strict, last) = match op {
                    Lt => (P::Ult, P::Ult),
                    Le => (P::Ult, P::Ule),
                    Gt => (P::Ugt, P::Ugt),
                    _ => (P::Ugt, P::Uge),
                };
                let x = self.icmp(strict, a0, b0);
                let e = self.icmp(P::Eq, a0, b0);
                let y = self.icmp(last, a1, b1);
                let y = self.bin(Bin::And, e, y, i1);
                self.bin(Bin::Or, x, y, i1)
            }
            _ => return Err(Uncovered::any()),
        };
        Ok(V::Imm(r))
    }

    /// 两个操作数、结果同型（n 道 `t`）的 NEON 内建 `name`（`aarch64.neon.sqdmulh.v8i16` 等）
    /// 不逐道展开：两边按向量读出来，交成 `llvm.call_intrinsic "llvm.<name>"`，结果按向量写回 `daddr`，由选指令对到一条机器指令
    /// （sqdmulh / tbl / umaxp…；同 x86 那套 f36465549）。zmij 的 vqdmulhq_n_s16 原来每道 sext → mul → ashr → 饱和 → trunc，
    /// 8 道 50 多条，LLVM 一条
    fn neon_call(&mut self, name: &str, n: u64, t: IrTy, a: ValueId, b: ValueId, daddr: ValueId) {
        let vt = self.cx.vector(&[n as i64], t);
        let vty = vt;
        let cx = self.cx;
        let one = || Some(cx.int_attr(1, 64));
        let va = self.val(&LoadOp { addr: a, alignment: one(), res: vty, ..Default::default() });
        let vb = self.val(&LoadOp { addr: b, alignment: one(), res: vty, ..Default::default() });
        let c = CallIntrinsicOp {
            args: vec![va, vb],
            intrin: self.cx.str_attr(&format!("llvm.{name}")),
            op_bundle_sizes: self.cx.dense_array(32, &[]),
            results: vec![vty],
            ..Default::default()
        };
        let v = self.val(&c);
        self.push(&StoreOp { value: v, addr: daddr, alignment: one(), ..Default::default() });
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId, res: IrTy) -> ValueId {
        self.val(&SelectOp { condition, true_value, false_value, res, ..Default::default() })
    }

    /// 同 function.rs 的 `with_overflow`：（结果, 是否溢出）
    fn with_overflow(&mut self, op: BinOp, signed: bool, x: ValueId, y: ValueId, t: IrTy, w: u64) -> V {
        use ICmpPredicate as P;
        let i1 = IrTy::I1;
        let (r, o) = match op {
            BinOp::AddWithOverflow | BinOp::SubWithOverflow => {
                let add = matches!(op, BinOp::AddWithOverflow);
                let r = self.bin(if add { Bin::Add } else { Bin::Sub }, x, y, t);
                let o = if !signed {
                    // 无符号：加法结果比 x 小；减法 x < y
                    if add { self.icmp(P::Ult, r, x) } else { self.icmp(P::Ult, x, y) }
                } else {
                    // 有符号：加法 ((x^r) & (y^r)) < 0；减法 ((x^y) & (x^r)) < 0
                    let a = self.bin(Bin::Xor, x, r, t);
                    let b = if add { self.bin(Bin::Xor, y, r, t) } else { self.bin(Bin::Xor, x, y, t) };
                    let m = self.bin(Bin::And, a, b, t);
                    let z = self.int_const(t, 0);
                    self.icmp(P::Slt, m, z)
                };
                (r, o)
            }
            _ if w <= 32 => {
                // 乘法：在两倍宽度里算，看高半部分
                let wt = self.cx.int((w * 2) as u32);
                let ext = |this: &mut Self, v: ValueId, res: IrTy| {
                    if signed {
                        this.val(&SExtOp { arg: v, res, ..Default::default() })
                    } else {
                        this.val(&ZExtOp { arg: v, res, ..Default::default() })
                    }
                };
                let xa = ext(self, x, wt);
                let ya = ext(self, y, wt);
                let p = self.bin(Bin::Mul, xa, ya, wt);
                let r = self.val(&TruncOp { arg: p, res: t, ..Default::default() });
                let back = ext(self, r, wt);
                let o = self.icmp(P::Ne, back, p);
                (r, o)
            }
            _ if w == 64 => {
                // 64 位乘法：在 128 位里算，看高 64 位（同 LLVM：选指令成 mul + umulh / smulh，原来用除法验算 r / y == x，
                // 每次一条 udiv；乘数是常量 1 时（Layout::array::<u8>）整个判断折成假——json 合并后的 Value::deserialize 里两处、
                // 各 30 万次约 20 条）。无符号：高 64 位非零；有符号：高 64 位不等于低 64 位的符号扩展
                let wt = self.cx.int(128);
                let ext = |this: &mut Self, v: ValueId| {
                    let res = this.cx.int(128);
                    if signed {
                        this.val(&SExtOp { arg: v, res, ..Default::default() })
                    } else {
                        this.val(&ZExtOp { arg: v, res, ..Default::default() })
                    }
                };
                let xa = ext(self, x);
                let ya = ext(self, y);
                let p = self.bin(Bin::Mul, xa, ya, wt);
                let r = self.val(&TruncOp { arg: p, res: t, ..Default::default() });
                let c64 = self.int_const(wt, 64);
                let hw = self.bin(if signed { Bin::AShr } else { Bin::LShr }, p, c64, wt);
                let hi = self.val(&TruncOp { arg: hw, res: t, ..Default::default() });
                let o = if signed {
                    let c63 = self.int_const(t, 63);
                    let sign = self.bin(Bin::AShr, r, c63, t);
                    self.icmp(P::Ne, hi, sign)
                } else {
                    let zero = self.int_const(t, 0);
                    self.icmp(P::Ne, hi, zero)
                };
                (r, o)
            }
            _ => {
                // 128 位乘法：y ≠ 0 时用除法验算 r / y == x；有符号另判 MIN * -1
                let r = self.bin(Bin::Mul, x, y, t);
                let zero = self.int_const(t, 0);
                let one = self.int_const(t, 1);
                let y0 = self.icmp(P::Eq, y, zero);
                let o = if !signed {
                    let d = self.select(y0, one, y, t);
                    let q = self.bin(Bin::UDiv, r, d, t);
                    let ne = self.icmp(P::Ne, q, x);
                    let nz = self.icmp(P::Ne, y, zero);
                    self.bin(Bin::And, ne, nz, i1)
                } else {
                    let m1 = self.int_const(t, -1);
                    let min = self.int_const(t, if w == 128 { i128::MIN } else { i128::from(i64::MIN) >> (64 - w) });
                    let ym1 = self.icmp(P::Eq, y, m1);
                    let bad = self.bin(Bin::Or, y0, ym1, i1);
                    let d = self.select(bad, one, y, t);
                    let q = self.bin(Bin::SDiv, r, d, t);
                    let ne = self.icmp(P::Ne, q, x);
                    let nz = self.icmp(P::Ne, y, zero);
                    let general = self.bin(Bin::And, ne, nz, i1);
                    let xmin = self.icmp(P::Eq, x, min);
                    self.select(ym1, xmin, general, i1)
                };
                (r, o)
            }
        };
        V::Pair(r, o)
    }

    /// 同 function.rs 的 `cast`（浮点的转换与指针强转还没覆盖）
    fn cast(&mut self, kind: rustc_middle::mir::CastKind, op: &Operand<'tcx>, to: Ty<'tcx>, dest: TyAndLayout<'tcx>) -> C<V> {
        use rustc_middle::mir::CastKind as K;
        let from = self.operand_ty(op);
        if let K::PointerCoercion(c, _) = kind {
            return self.coerce(c, op, from, to);
        }
        let v = self.operand(op)?;
        // 表示不同的 transmute：经一块栈内存中转，按源布局写、按目标布局读
        if kind == K::Transmute {
            let fl = self.layout(from);
            let same = match (self.repr(fl), self.repr(dest)) {
                (Repr::Scalar(_), Repr::Scalar(_)) | (Repr::Zst, Repr::Zst) | (Repr::Mem, Repr::Mem) => true,
                (Repr::Pair(..), Repr::Pair(..)) => fl.size == dest.size,
                _ => false,
            };
            if !same {
                let size = fl.size.bytes().max(dest.size.bytes()).max(1);
                let align = fl.align.bytes().max(dest.align.bytes());
                let slot = self.alloca_of(IrTy::I8, size, align);
                self.store(v, Some(slot), fl)?;
                return self.load(Some(slot), dest);
            }
        }
        let V::Imm(x) = v else {
            return match kind {
                K::PtrToPtr | K::Transmute | K::Subtype | K::BoxDerefTransmute => match (v, self.repr(dest)) {
                    // 胖指针转瘦指针：丢掉元数据
                    (V::Pair(p, _), Repr::Scalar(_)) => Ok(V::Imm(p)),
                    (v, _) => Ok(v),
                },
                _ => Err(Uncovered::any()),
            };
        };
        let Repr::Scalar(fs) = self.repr(self.layout(from)) else { return Err(Uncovered::any()) };
        let Repr::Scalar(ds) = self.repr(dest) else { return Err(Uncovered::any()) };
        let (ft, tt) = (self.imm_ty(fs)?, self.imm_ty(ds)?);
        let ptr = self.cx.ptr();
        Ok(V::Imm(match kind {
            K::IntToInt => self.int_resize(x, ft, tt, from.is_signed()),
            K::FloatToInt => self.float_to_int(x, ft, tt, to.is_signed()),
            K::IntToFloat if from.is_signed() => self.val(&SIToFPOp { arg: x, res: tt, ..Default::default() }),
            K::IntToFloat => self.val(&UIToFPOp { arg: x, res: tt, ..Default::default() }),
            K::FloatToFloat => {
                let (fb, tb) = (self.layout(from).size.bits(), dest.size.bits());
                if fb < tb {
                    self.val(&FPExtOp { arg: x, res: tt, ..Default::default() })
                } else if fb > tb {
                    self.val(&FPTruncOp { arg: x, res: tt, ..Default::default() })
                } else {
                    x
                }
            }
            K::PointerExposeProvenance => self.val(&PtrToIntOp { arg: x, res: tt, ..Default::default() }),
            K::PointerWithExposedProvenance => self.val(&IntToPtrOp { arg: x, res: tt, ..Default::default() }),
            K::PtrToPtr | K::FnPtrToPtr | K::Subtype | K::BoxDerefTransmute => x,
            K::Transmute if ft == tt => x,
            K::Transmute if ft == ptr => self.val(&PtrToIntOp { arg: x, res: tt, ..Default::default() }),
            K::Transmute if tt == ptr => self.val(&IntToPtrOp { arg: x, res: tt, ..Default::default() }),
            K::Transmute => self.val(&BitcastOp { arg: x, res: tt, ..Default::default() }),
            K::PointerCoercion(..) => unreachable!("前面已处理"),
        }))
    }

    /// 同 function.rs 的 `binary` 的浮点部分
    fn float_binary(&mut self, op: BinOp, x: ValueId, y: ValueId, t: IrTy) -> C<V> {
        use BinOp::*;
        use FCmpPredicate as P;
        let (lhs, rhs, res) = (x, y, t);
        Ok(V::Imm(match op {
            Add | AddUnchecked => self.val(&FAddOp { lhs, rhs, res, ..Default::default() }),
            Sub | SubUnchecked => self.val(&FSubOp { lhs, rhs, res, ..Default::default() }),
            Mul | MulUnchecked => self.val(&FMulOp { lhs, rhs, res, ..Default::default() }),
            Div => self.val(&FDivOp { lhs, rhs, res, ..Default::default() }),
            Rem => self.val(&FRemOp { lhs, rhs, res, ..Default::default() }),
            Eq | Ne | Lt | Le | Gt | Ge => {
                let p = match op {
                    Eq => P::Oeq,
                    Ne => P::Une,
                    Lt => P::Olt,
                    Le => P::Ole,
                    Gt => P::Ogt,
                    _ => P::Oge,
                };
                self.fcmp(p, x, y)
            }
            _ => return Err(Uncovered::any()),
        }))
    }

    fn fcmp(&mut self, predicate: FCmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.val(&FCmpOp { lhs, rhs, predicate, res: mliruno::context::Ty::I1, ..Default::default() })
    }

    /// 同 function.rs 的 `float_to_int`：饱和、NaN 为 0
    fn float_to_int(&mut self, x: ValueId, ft: IrTy, tt: IrTy, signed: bool) -> ValueId {
        let cx = self.cx;
        let w = cx.int_width(tt).expect("整数类型");
        let f32_ = ft == IrTy::F32;
        let pow2 = |me: &mut Self, e: i32, neg: bool| -> ValueId {
            let v = if neg { -(2f64.powi(e)) } else { 2f64.powi(e) };
            let bits = if f32_ { ApFloat { kind: mliruno::context::FloatKind::F32, bits: u64::from((v as f32).to_bits()) } } else { ApFloat { kind: mliruno::context::FloatKind::F64, bits: v.to_bits() } };
            let value = cx.float_attr(bits, ft);
            me.val(&ConstantOp { value, res: ft, ..Default::default() })
        };
        let r = if signed {
            self.val(&FPToSIOp { arg: x, res: tt, ..Default::default() })
        } else {
            self.val(&FPToUIOp { arg: x, res: tt, ..Default::default() })
        };
        let (lo, hi, min, max) = if signed {
            (pow2(self, w as i32 - 1, true), pow2(self, w as i32 - 1, false), i128::MIN >> (128 - w), i128::MAX >> (128 - w))
        } else {
            let value = ConstVal::zero(cx.ctx(), ft).expect("浮点类型").into_attr(cx.ctx(), ft);
            let z = self.val(&ConstantOp { value, res: ft, ..Default::default() });
            (z, pow2(self, w as i32, false), 0, -1)
        };
        let under = self.fcmp(FCmpPredicate::Olt, x, lo);
        let over = self.fcmp(FCmpPredicate::Oge, x, hi);
        let nan = self.fcmp(FCmpPredicate::Uno, x, x);
        let (kmin, kmax, zero) = (self.int_const(tt, min), self.int_const(tt, max), self.int_const(tt, 0));
        let r = self.select(under, kmin, r, tt);
        let r = self.select(over, kmax, r, tt);
        self.select(nan, zero, r, tt)
    }

    /// 同 function.rs 的 `coerce`：函数项 / 闭包取地址、数组与 trait 对象的 unsize、只改类型的几种
    fn coerce(&mut self, c: rustc_middle::ty::adjustment::PointerCoercion, op: &Operand<'tcx>, from: Ty<'tcx>, to: Ty<'tcx>) -> C<V> {
        use rustc_middle::ty::adjustment::PointerCoercion as PC;
        let tcx = self.cx.tcx;
        let fn_addr = |this: &mut Self, inst: Instance<'tcx>| -> C<V> {
            let sym = this.unit.fn_addr(inst).map_err(|_| Uncovered::any())?;
            Ok(V::Imm(this.val(&AddressOfOp { global_name: this.cx.sym_attr(&sym), res: this.cx.ptr(), ..Default::default() })))
        };
        match c {
            PC::ReifyFnPointer(_) => {
                let ty::FnDef(def_id, args) = *from.kind() else { return Err(Uncovered::any()) };
                let args = args.no_bound_vars().ok_or_else(Uncovered::any)?;
                let inst = Instance::resolve_for_fn_ptr(tcx, self.cx.typing_env(), def_id, args).ok_or_else(Uncovered::any)?;
                fn_addr(self, inst)
            }
            PC::ClosureFnPointer(_) => {
                let ty::Closure(def_id, args) = *from.kind() else { return Err(Uncovered::any()) };
                let inst = Instance::resolve_closure(tcx, def_id, args, ty::ClosureKind::FnOnce);
                fn_addr(self, inst)
            }
            PC::UnsafeFnPointer | PC::MutToConstPointer | PC::ArrayToPointer => self.operand(op),
            PC::Unsize => {
                let (src, dst) = unsize_pointees(self.cx, from, to).ok_or_else(Uncovered::any)?;
                let (src, dst) = tcx.struct_lockstep_tails_for_codegen(src, dst, self.cx.typing_env());
                let (p, old) = match self.operand(op)? {
                    V::Imm(p) => (p, None),
                    V::Pair(p, m) => (p, Some(m)),
                    _ => return Err(Uncovered::any()),
                };
                let meta = match (src.kind(), dst.kind()) {
                    (ty::Array(_, len), ty::Slice(_)) => {
                        let n = len.try_to_target_usize(tcx).ok_or_else(Uncovered::any)?;
                        let isz = self.cx.isize_ty();
                        self.int_const(isz, i128::from(n))
                    }
                    (ty::Dynamic(a, _), ty::Dynamic(b, _)) => {
                        let m = old.ok_or_else(Uncovered::any)?;
                        if a.principal_def_id() == b.principal_def_id() || b.principal_def_id().is_none() {
                            m
                        } else if let Some(idx) = tcx.supertrait_vtable_slot((src, dst)) {
                            // 同 vtable_slot：虚表第 idx 项
                            let psize = tcx.data_layout.pointer_size().bytes();
                            let a = self.gep_in(self.cur, m, idx as u64 * psize);
                            self.val(&LoadOp { addr: a, res: self.cx.ptr(), ..Default::default() })
                        } else {
                            m
                        }
                    }
                    (_, ty::Dynamic(data, _)) => {
                        let principal = data.principal().map(|p| tcx.instantiate_bound_regions_with_erased(p));
                        let name = self.unit.vtable(src, principal);
                        self.val(&AddressOfOp { global_name: self.cx.sym_attr(&name), res: self.cx.ptr(), ..Default::default() })
                    }
                    _ => return Err(Uncovered::any()),
                };
                Ok(V::Pair(p, meta))
            }
        }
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
                let eh = self.eh_ty();
                let p = self.val(&LoadOp { addr: ps, res: self.cx.ptr(), ..Default::default() });
                let sel = self.val(&LoadOp { addr: ss, res: mliruno::context::Ty::I32, ..Default::default() });
                let u = self.val(&PoisonOp { res: eh, ..Default::default() });
                let e = self.val(&InsertValueOp { container: u, value: p, position: self.cx.dense_array(64, &[0]), res: eh, ..Default::default() });
                let e = self.val(&InsertValueOp { container: e, value: sel, position: self.cx.dense_array(64, &[1]), res: eh, ..Default::default() });
                self.push(&ResumeOp { value: e, ..Default::default() });
            }
            TerminatorKind::UnwindTerminate(reason) if self.unwind => self.terminate(matches!(reason, mir::UnwindTerminateReason::InCleanup)),
            TerminatorKind::Unreachable | TerminatorKind::UnwindResume | TerminatorKind::UnwindTerminate(_) | TerminatorKind::CoroutineDrop => {
                self.push(&UnreachableOp::default());
            }
            TerminatorKind::Drop { place, target, unwind, .. } => {
                self.pad = self.landing(unwind);
                self.drop(*place, *target)?;
                self.pad = None;
                self.br(*target);
            }
            TerminatorKind::Assert { cond, expected, target, msg, unwind } => {
                let c = self.imm(cond)?;
                let fail = self.split();
                let t = self.blocks[target.as_usize()];
                let (yes, no) = if *expected { (t, fail) } else { (fail, t) };
                // 断言失败那边冷（同 function.rs）
                let br = CondBrOp { condition: c, branch_weights: self.weights(!*expected, *expected), true_dest: yes, false_dest: no, ..Default::default() };
                self.push(&br);
                self.cur = fail;
                self.pad = self.landing(unwind);
                self.assert_failed(msg)?;
                self.pad = None;
            }
            TerminatorKind::InlineAsm { template, operands, options, targets, .. } => self.inline_asm(template, operands, *options, targets)?,
            TerminatorKind::Call { func, args, destination, target, unwind, .. } => {
                self.pad = self.landing(unwind);
                self.call(func, args, *destination)?;
                self.pad = None;
                match target {
                    Some(t) => self.br(*t),
                    None => {
                        self.push(&UnreachableOp::default());
                    }
                }
            }
            // `become f(..)`：保证的尾调用，返回值就是它的结果
            TerminatorKind::TailCall { func, args, .. } => {
                self.tail = true;
                let r = self.call(func, args, Place::return_place());
                let open = std::mem::take(&mut self.tail);
                r?;
                // 就地展开的内建函数、空的析构：没有调用，照常返回
                if open {
                    self.ret()?;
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
                        branch_weights: self.weights(self.cold[t1], self.cold[t0]),
                        true_dest: self.blocks[t1],
                        false_dest: self.blocks[t0],
                        ..Default::default()
                    };
                    self.push(&c);
                } else {
                    let Repr::Scalar(s) = self.repr(self.layout(ty)) else { return Err(Uncovered::any()) };
                    if !matches!(s.primitive(), Primitive::Int(..)) {
                        return Err(Uncovered::any());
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
                    let case_values = (n > 0).then(|| Const { ty: self.cx.vector(&[n as i64], t), values, elements: true }.into_attr(self.cx.ctx()));
                    let sw = SwitchOp {
                        value: d,
                        case_values,
                        case_operand_segments: self.cx.dense_array(32, &vec![0; n]),
                        default_destination: self.blocks[targets.otherwise().as_usize()],
                        case_destinations: dests,
                        ..Default::default()
                    };
                    self.push(&sw);
                }
            }
            _ => return Err(Uncovered::any()),
        }
        Ok(())
    }

    // ---------- 调用与展开（同 function.rs 的 call / emit_call / landing / landing_pads） ----------

    /// 本函数用到的外部函数的声明（先记先得）
    fn declare(&mut self, sym: &str, params: &[IrTy], ret: Option<IrTy>) {
        if !self.unit.decls.contains_key(sym) {
            self.unit.decls.insert(sym.to_string(), FnDecl { params: params.to_vec(), ret });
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
        let b = self.part.cfg.region_mut(self.region).add_block();
        self.pads.push((b, to));
        Some(b)
    }

    /// 同 function.rs 的 `eh_slot`：（指针槽, 选择子槽），入口块里分配，用到时才分配
    fn eh_slot(&mut self) -> (ValueId, ValueId) {
        if let Some(s) = self.eh_slot {
            return s;
        }
        let s = (self.alloca_of(self.cx.ptr(), 1, 8), self.alloca_of(IrTy::I32, 1, 4));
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
        let c = CallOp { callee: Some(self.cx.sym_attr(&sym)), op_bundle_sizes: self.cx.dense_array(32, &[]), ..Default::default() };
        self.push(&c);
        self.push(&UnreachableOp::default());
    }

    /// 同 function.rs 的 `landing_pads`
    fn landing_pads(&mut self) {
        for (b, to) in core::mem::take(&mut self.pads) {
            self.cur = b;
            let eh = self.eh_ty();
            let e = self.val(&LandingpadOp { cleanup: true, res: eh, ..Default::default() });
            match to {
                Ok(bb) => {
                    let (ps, ss) = self.eh_slot();
                    let p = self.val(&ExtractValueOp { container: e, position: self.cx.dense_array(64, &[0]), res: self.cx.ptr(), ..Default::default() });
                    let sel = self.val(&ExtractValueOp { container: e, position: self.cx.dense_array(64, &[1]), res: mliruno::context::Ty::I32, ..Default::default() });
                    self.push(&StoreOp { value: p, addr: ps, ..Default::default() });
                    self.push(&StoreOp { value: sel, addr: ss, ..Default::default() });
                    let dest = self.blocks[bb];
                    self.push(&BrOp { dest, ..Default::default() });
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

    /// 同 function.rs 的 `c_vec`：短向量的 llvm 向量类型
    fn c_vec_ty(&self, l: TyAndLayout<'tcx>) -> C<IrTy> {
        let BackendRepr::SimdVector { element, count } = l.backend_repr else { return Err(Uncovered::any()) };
        let t = self.imm_ty(element)?;
        Ok(self.cx.vector(&[count.as_u64() as i64], t))
    }

    /// 紧接着当前块插一个新块（文本路径里写在当前位置的标签：`^cont` / `^assert` / `^dropcall`）
    fn split(&mut self) -> BlockId {
        let at = self.part.cfg.region(self.region).blocks().iter().position(|b| *b == self.cur).expect("当前块在函数体里");
        self.part.cfg.region_mut(self.region).insert_block(at + 1)
    }

    /// 同 function.rs 的 `emit_call`：有落地块时发 `llvm.invoke`，正常出口是紧接着当前块的新块
    fn emit_call(&mut self, c: CallOp) -> Option<ValueId> {
        let Some(lp) = self.pad.take() else {
            return self.push(&c);
        };
        let cont = self.split();
        let inv = InvokeOp {
            callee_operands: c.callee_operands,
            callee: c.callee,
            var_callee_type: c.var_callee_type,
            arg_attrs: c.arg_attrs,
            res_attrs: c.res_attrs,
            op_bundle_sizes: c.op_bundle_sizes,
            normal_dest: cont,
            unwind_dest: lp,
            result: c.result,
            ..Default::default()
        };
        let r = self.push(&inv);
        self.cur = cont;
        r
    }

    /// 同 function.rs 的 `call`（直接调用与函数指针；内建函数、虚调用、track_caller、rust-call、`llvm.*`、
    /// 外部调用约定的短向量还没覆盖）
    fn call(&mut self, func: &Operand<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<()> {
        let tcx = self.cx.tcx;
        let fty = self.operand_ty(func);
        // 虚调用：第一个实参只传数据指针；按值的 dyn self 改用（数据指针，虚表）（同 function.rs）
        let mut virtual_self = false;
        let mut self_override: Option<V> = None;
        let mut track_caller = false;
        // 被调用者：直接调用记符号（Ok），经函数指针 / 虚表的记指针值（Err）
        let callee: Result<String, ValueId> = match *fty.kind() {
            ty::FnDef(def_id, gargs) => {
                let gargs = gargs.no_bound_vars().ok_or_else(Uncovered::any)?;
                let inst = Instance::expect_resolve(tcx, self.cx.typing_env(), def_id, gargs, rustc_span::DUMMY_SP);
                match inst.def {
                    ty::InstanceKind::Intrinsic(_) => {
                        if self.intrinsic(def_id, gargs, args, dest)? {
                            return Ok(());
                        }
                        // 同 function.rs：自己不展开的、带缺省函数体的内建函数，调它的缺省体
                        match tcx.intrinsic(def_id) {
                            Some(i) if !i.must_be_overridden => Ok(tcx.symbol_name(Instance::new_raw(def_id, gargs)).name.to_string()),
                            _ => return Err(Uncovered::what(format!("内建函数 `{}`", tcx.item_name(def_id)))),
                        }
                    }
                    // 空的析构：不调用
                    ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, None)) => return Ok(()),
                    ty::InstanceKind::Virtual(_, idx) => {
                        let first = args.first().ok_or_else(Uncovered::any)?;
                        let vtable = match self.operand(&first.node)? {
                            V::Pair(_, vtable) => vtable,
                            _ => {
                                let (Operand::Copy(p) | Operand::Move(p)) = &first.node else { return Err(Uncovered::any()) };
                                let (pv, _) = self.place_pv(*p)?;
                                let (Some(data), Some(vtable)) = (pv.addr, pv.meta) else { return Err(Uncovered::any()) };
                                self_override = Some(V::Pair(data, vtable));
                                vtable
                            }
                        };
                        virtual_self = true;
                        // 同 vtable_slot：虚表第 idx 项
                        let psize = tcx.data_layout.pointer_size().bytes();
                        let a = self.gep_in(self.cur, vtable, idx as u64 * psize);
                        Err(self.val(&LoadOp { addr: a, res: self.cx.ptr(), ..Default::default() }))
                    }
                    _ => {
                        track_caller = inst.def.requires_caller_location(tcx);
                        let sym = tcx.symbol_name(inst).name;
                        // core::arch 经 `link_name = "llvm.…"` 直接调 LLVM 内建函数：就地展开
                        if let Some(intr) = sym.strip_prefix("llvm.") {
                            return self.llvm_intrinsic(intr, args, dest);
                        }
                        Ok(sym.to_string())
                    }
                }
            }
            ty::FnPtr(..) => Err(self.imm(func)?),
            _ => return Err(Uncovered::any()),
        };
        let (daddr, dl) = self.place(dest)?;
        let callee_foreign = foreign_abi(self.cx, fty);
        let narrow = self.narrow_exts(fty)?;
        let vec_ret = callee_foreign && matches!(self.repr(dl), Repr::Mem) && self.c_vec(dl);
        let mut vals = Vec::new();
        let mut tys = Vec::new();
        // 带属性的实参：（在 `vals` 里的位置，属性）
        let mut flags = Vec::new();
        let ret_ty = match self.repr(dl) {
            Repr::Zst => None,
            Repr::Scalar(s) => Some(self.imm_ty(s)?),
            Repr::Pair(a, b, _) => Some(self.cx.pair(self.imm_ty(a)?, self.imm_ty(b)?)),
            Repr::Mem if vec_ret => Some(self.c_vec_ty(dl)?),
            Repr::Mem => {
                // 结果经首个实参的地址返回（同 sret_attrs）
                flags.push((0, (self.cx.sym("llvm.sret"), self.cx.type_attr(self.cx.bytes(dl.size.bytes() as usize)))));
                vals.push(daddr.expect("非 ZST 有地址"));
                tys.push(self.cx.ptr());
                None
            }
        };
        // rust-call：最后一个实参是元组，拆成各字段分别传（同 function.rs）
        let sig = fty.fn_sig(tcx);
        let rust_call = sig.abi() == rustc_abi::ExternAbi::RustCall;
        // 变参函数：固定参数的个数
        let fixed = sig.c_variadic().then(|| sig.inputs().skip_binder().len());
        let mut fixed_tys = None;
        let mut items = Vec::with_capacity(args.len());
        // Move 的整个本地变量（不是目标本身）直接传地址（同 function.rs）
        let mut direct: Vec<bool> = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            let l = self.layout(self.operand_ty(&a.node));
            let v = match self_override.take() {
                Some(sv) if i == 0 => sv,
                _ => self.operand(&a.node)?,
            };
            if rust_call && i + 1 == args.len() {
                let parts = self.untuple(v, l)?;
                direct.extend(parts.iter().map(|_| false));
                items.extend(parts);
            } else {
                direct.push(matches!(&a.node, Operand::Move(p) if p.as_local().is_some_and(|x| x != dest.local)));
                items.push((v, l));
            }
        }
        for (i, (v, l)) in items.into_iter().enumerate() {
            if fixed == Some(i) {
                fixed_tys = Some(tys.len());
            }
            if i == 0 && virtual_self {
                let V::Pair(data, _) = v else { return Err(Uncovered::any()) };
                vals.push(data);
                tys.push(self.cx.ptr());
                continue;
            }
            match (v, self.repr(l)) {
                (V::Zst, _) | (_, Repr::Zst) => {}
                (V::Imm(v), Repr::Scalar(s)) => {
                    flags.extend(narrow.arg(i).map(|a| (vals.len(), a)));
                    vals.push(v);
                    tys.push(self.imm_ty(s)?);
                }
                (V::Pair(x, y), Repr::Pair(sa, sb, _)) => {
                    vals.push(x);
                    vals.push(y);
                    tys.push(self.imm_ty(sa)?);
                    tys.push(self.imm_ty(sb)?);
                }
                (V::Mem(src), _) if callee_foreign && self.c_vec(l) => {
                    let vt = self.c_vec_ty(l)?;
                    let v = self.val(&LoadOp { addr: src, res: vt, ..Default::default() });
                    vals.push(v);
                    tys.push(vt);
                }
                // 按内存传的实参指向本函数的帧，尾调用时帧已拆
                (V::Mem(_), _) if self.tail => return Err(Uncovered::what(String::from("`become` 按内存传的实参"))),
                (V::Mem(src), _) if direct[i] => {
                    vals.push(src);
                    tys.push(self.cx.ptr());
                }
                (V::Mem(src), _) => {
                    // 被调用方拥有实参：传一份拷贝
                    let tmp = self.alloca_of(IrTy::I8, l.size.bytes().max(1), l.align.bytes());
                    self.memcpy(tmp, src, l.size.bytes());
                    vals.push(tmp);
                    tys.push(self.cx.ptr());
                }
                _ => return Err(Uncovered::any()),
            }
        }
        if track_caller {
            vals.push(self.caller_location()?);
            tys.push(self.cx.ptr());
        }
        if let Ok(sym) = &callee {
            self.declare(sym, &tys, ret_ty);
        }
        let arg_attrs = (!flags.is_empty()).then(|| {
            let mut ds = vec![Vec::new(); vals.len()];
            for (at, a) in flags {
                ds[at].push(a);
            }
            self.cx.dicts(ds)
        });
        let var_callee_type = fixed.map(|_| self.cx.type_attr(self.cx.variadic_type(&tys[..fixed_tys.unwrap_or(tys.len())], ret_ty)));
        let (callee_attr, operands) = match callee {
            Ok(sym) => (Some(self.cx.sym_attr(&sym)), vals),
            Err(f) => {
                let mut ops = vec![f];
                ops.extend(vals);
                (None, ops)
            }
        };
        let c = CallOp { callee_operands: operands, callee: callee_attr, var_callee_type, op_bundle_sizes: self.cx.dense_array(32, &[]), arg_attrs, res_attrs: narrow.ret, result: ret_ty.into_iter().collect(), ..Default::default() };
        if std::mem::take(&mut self.tail) {
            let c = CallOp { tail_call_kind: Some(TailCallKind::musttail), ..c };
            let r = self.push(&c);
            self.push(&ReturnOp { arg: r.into_iter().collect(), ..Default::default() });
            return Ok(());
        }
        let r = self.emit_call(c);
        if let Some(rt) = ret_ty {
            let r = r.expect("有结果的调用");
            if vec_ret {
                // 短向量结果在向量寄存器里：直接存到目标
                let addr = daddr.expect("非 ZST 有地址");
                self.push(&StoreOp { value: r, addr, ..Default::default() });
                return Ok(());
            }
            let v = match self.repr(dl) {
                Repr::Pair(a, b, _) => {
                    let (ta, tb) = (self.imm_ty(a)?, self.imm_ty(b)?);
                    let x = self.val(&ExtractValueOp { container: r, position: self.cx.dense_array(64, &[0]), res: ta, ..Default::default() });
                    let y = self.val(&ExtractValueOp { container: r, position: self.cx.dense_array(64, &[1]), res: tb, ..Default::default() });
                    V::Pair(x, y)
                }
                _ => V::Imm(r),
            };
            let _ = rt;
            self.store(v, daddr, dl)?;
        }
        Ok(())
    }

    /// 同 function.rs 的 Drop 终结符（调析构的部分）
    fn drop(&mut self, place: Place<'tcx>, target: BasicBlock) -> C<()> {
        let tcx = self.cx.tcx;
        let ty = self.mono(place.ty(self.mir, tcx).ty);
        let inst = Instance::resolve_drop_glue(tcx, ty);
        if !ty.needs_drop(tcx, self.cx.typing_env()) {
            // 不需要析构：什么也不做
        } else if let ty::Dynamic(..) = ty.kind() {
            // trait 对象：虚表第 0 项是 drop_in_place，空指针表示不需要（判空后才调）
            let (pv, _) = self.place_pv(place)?;
            let (Some(data), Some(vtable)) = (pv.addr, pv.meta) else { return Err(Uncovered::any()) };
            let a = self.gep_in(self.cur, vtable, 0);
            let f = self.val(&LoadOp { addr: a, res: self.cx.ptr(), ..Default::default() });
            let null = self.val(&ZeroOp { res: self.cx.ptr(), ..Default::default() });
            let none = self.icmp(ICmpPredicate::Eq, f, null);
            let call_bb = self.split();
            let t = self.blocks[target.as_usize()];
            self.push(&CondBrOp { condition: none, true_dest: t, false_dest: call_bb, ..Default::default() });
            self.cur = call_bb;
            let c = CallOp { callee_operands: vec![f, data], op_bundle_sizes: self.cx.dense_array(32, &[]), ..Default::default() };
            self.emit_call(c);
        } else if !matches!(inst.def, ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, None))) {
            let (pv, _) = self.place_pv(place)?;
            let (args, tys) = match (pv.addr, pv.meta) {
                (Some(a), Some(m)) => (vec![a, m], vec![self.cx.ptr(), self.cx.isize_ty()]),
                (Some(a), None) => (vec![a], vec![self.cx.ptr()]),
                (None, _) => (vec![], vec![]),
            };
            let sym = tcx.symbol_name(inst).name.to_string();
            self.declare(&sym, &tys, None);
            let c = CallOp { callee_operands: args, callee: Some(self.cx.sym_attr(&sym)), op_bundle_sizes: self.cx.dense_array(32, &[]), ..Default::default() };
            self.emit_call(c);
        }
        Ok(())
    }

    /// 同 function.rs 的 `caller_location`：在 `#[track_caller]` 函数里（含内联进来的）用调用方传进来的
    fn caller_location(&mut self) -> C<ValueId> {
        let tcx = self.cx.tcx;
        let span = match self.mir.caller_location_span(self.si, self.caller_location.map(Ok), tcx, Err::<ValueId, rustc_span::Span>) {
            Ok(p) => return Ok(p),
            Err(span) => span,
        };
        let cv = tcx.span_as_caller_location(span);
        match self.const_value(cv, tcx.caller_location_ty())? {
            V::Imm(p) => Ok(p),
            _ => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `assert_failed`：调 panic 语言项（带调用位置），不返回
    fn assert_failed(&mut self, msg: &mir::AssertMessage<'tcx>) -> C<()> {
        use rustc_attr_ir::LangItem;
        use rustc_middle::mir::AssertKind;
        let isz = self.cx.isize_ty();
        let loc = self.caller_location()?;
        let ptr = self.cx.ptr();
        let (item, vals, tys) = match msg {
            AssertKind::BoundsCheck { len, index } => {
                let (i, n) = (self.imm(index)?, self.imm(len)?);
                (LangItem::PanicBoundsCheck, vec![i, n, loc], vec![isz, isz, ptr])
            }
            AssertKind::MisalignedPointerDereference { required, found } => {
                let (r, f) = (self.imm(required)?, self.imm(found)?);
                (LangItem::PanicMisalignedPointerDereference, vec![r, f, loc], vec![isz, isz, ptr])
            }
            AssertKind::InvalidEnumConstruction(source) => {
                let v = self.imm(source)?;
                (LangItem::PanicInvalidEnumConstruction, vec![v, loc], vec![self.cx.int(128), ptr])
            }
            _ => (msg.panic_function(), vec![loc], vec![ptr]),
        };
        let def_id = self.cx.tcx.require_lang_item(item, rustc_span::DUMMY_SP);
        let sym = self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string();
        self.declare(&sym, &tys, None);
        let c = CallOp { callee_operands: vals, callee: Some(self.cx.sym_attr(&sym)), op_bundle_sizes: self.cx.dense_array(32, &[]), ..Default::default() };
        self.emit_call(c);
        self.push(&UnreachableOp::default());
        Ok(())
    }

    /// 内建函数的整数实参：（值, 类型, 位宽）
    fn int_arg(&mut self, op: &Operand<'tcx>) -> C<(ValueId, IrTy, u32)> {
        let l = self.layout(self.operand_ty(op));
        let Repr::Scalar(s) = self.repr(l) else { return Err(Uncovered::any()) };
        let t = self.imm_ty(s)?;
        let Some(width) = self.cx.int_width(t) else { return Err(Uncovered::any()) };
        Ok((self.imm(op)?, t, width))
    }

    fn trap(&mut self) {
        self.push(&Trap::default());
    }

    /// 同 function.rs 的 `intrinsic`（原子、SIMD、size_of_val / align_of_val 还没覆盖）：认得的算出结果写进 `dest`，
    /// 返回 `true`；不认得返回 `false`（调缺省函数体）
    fn intrinsic(&mut self, def_id: rustc_span::def_id::DefId, gargs: ty::GenericArgs<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<bool> {
        let tcx = self.cx.tcx;
        let name = tcx.item_name(def_id);
        let name = name.as_str();
        let isz = self.cx.isize_ty();
        let ptr = self.cx.ptr();
        let i32_ = IrTy::I32;
        let v = match name {
            "rotate_left" | "rotate_right" | "unchecked_funnel_shl" | "unchecked_funnel_shr" if self.layout(self.operand_ty(&args[0].node)).size.bytes() <= 8 => {
                let funnel = name.starts_with("unchecked_funnel");
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let b = if funnel { self.int_arg(&args[1].node)?.0 } else { a };
                let (n, nt, _) = self.int_arg(&args[if funnel { 2 } else { 1 }].node)?;
                let n = self.int_resize(n, nt, t, false);
                if matches!(name, "rotate_left" | "unchecked_funnel_shl") {
                    self.val(&FshlOp { a, b, c: n, res: t, ..Default::default() })
                } else {
                    self.val(&FshrOp { a, b, c: n, res: t, ..Default::default() })
                }
            }
            // 前提是放得下：直接转（超范围是未定义行为，同 LLVM 的 fptosi / fptoui）
            "float_to_int_unchecked" => {
                let dl = self.place(dest)?.1;
                let Repr::Scalar(ds) = self.repr(dl) else { return Err(Uncovered::any()) };
                let signed = matches!(ds.primitive(), Primitive::Int(_, true));
                let (arg, tt) = (self.imm(&args[0].node)?, self.imm_ty(ds)?);
                let res = tt;
                if signed {
                    self.val(&FPToSIOp { arg, res, ..Default::default() })
                } else {
                    self.val(&FPToUIOp { arg, res, ..Default::default() })
                }
            }
            "rotate_left" | "rotate_right" => {
                let (x, t, w) = self.int_arg(&args[0].node)?;
                let (n, nt, _) = self.int_arg(&args[1].node)?;
                let n = self.int_resize(n, nt, t, false);
                let mask = self.int_const(t, i128::from(w - 1));
                let wc = self.int_const(t, i128::from(w));
                let a = self.bin(Bin::And, n, mask, t);
                let wn = self.bin(Bin::Sub, wc, n, t);
                let b = self.bin(Bin::And, wn, mask, t);
                let (first, second) = if name == "rotate_left" { (Bin::Shl, Bin::LShr) } else { (Bin::LShr, Bin::Shl) };
                let p = self.bin(first, x, a, t);
                let q = self.bin(second, x, b, t);
                self.bin(Bin::Or, p, q, t)
            }
            "unchecked_funnel_shl" | "unchecked_funnel_shr" => {
                let (a, t, w) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                let (n, nt, _) = self.int_arg(&args[2].node)?;
                let n = self.int_resize(n, nt, t, false);
                let one = self.int_const(t, 1);
                let wm1 = self.int_const(t, i128::from(w - 1));
                let rest = self.bin(Bin::Sub, wm1, n, t);
                let (main, other, near, far) = if name == "unchecked_funnel_shl" { (a, b, Bin::Shl, Bin::LShr) } else { (b, a, Bin::LShr, Bin::Shl) };
                let p = self.bin(near, main, n, t);
                let q = self.bin(far, other, one, t);
                let q = self.bin(far, q, rest, t);
                self.bin(Bin::Or, p, q, t)
            }
            "ctpop" => {
                let (x, t, w) = self.int_arg(&args[0].node)?;
                let i64_ = IrTy::I64;
                let (v, vt) = if w > 64 {
                    let lo = self.val(&TruncOp { arg: x, res: i64_, ..Default::default() });
                    let sh = self.int_const(t, 64);
                    let hi = self.bin(Bin::LShr, x, sh, t);
                    let hi = self.val(&TruncOp { arg: hi, res: i64_, ..Default::default() });
                    let a = self.val(&CtPopOp { in_: lo, res: i64_, ..Default::default() });
                    let b = self.val(&CtPopOp { in_: hi, res: i64_, ..Default::default() });
                    (self.bin(Bin::Add, a, b, i64_), i64_)
                } else {
                    (self.val(&CtPopOp { in_: x, res: t, ..Default::default() }), t)
                };
                let (_, dl) = self.place(dest)?;
                let Repr::Scalar(ds) = self.repr(dl) else { return Err(Uncovered::any()) };
                let dt = self.imm_ty(ds)?;
                self.int_resize(v, vt, dt, false)
            }
            "disjoint_bitor" => {
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                self.bin(Bin::Or, a, b, t)
            }
            "catch_unwind" => {
                let f = self.imm(&args[0].node)?;
                let data = self.imm(&args[1].node)?;
                let cx = self.cx;
                let call0 = |callee_operands: Vec<ValueId>| CallOp { callee_operands, op_bundle_sizes: cx.dense_array(32, &[]), ..Default::default() };
                if !self.unwind {
                    self.push(&call0(vec![f, data]));
                    self.int_const(i32_, 0)
                } else {
                    let catch = self.imm(&args[2].node)?;
                    let null = self.val(&ZeroOp { res: ptr, ..Default::default() });
                    // 块次序同文本：^trycatch、^tryok、^tryjoin 依次紧接当前块
                    let start = self.cur;
                    let caught = self.split();
                    self.cur = caught;
                    let ok = self.split();
                    self.cur = ok;
                    let join = self.split();
                    self.cur = start;
                    let inv = InvokeOp { callee_operands: vec![f, data], op_bundle_sizes: self.cx.dense_array(32, &[]), normal_dest: ok, unwind_dest: caught, ..Default::default() };
                    self.push(&inv);
                    self.cur = caught;
                    let e = self.val(&LandingpadOp { operand: vec![null], res: self.eh_ty(), ..Default::default() });
                    let exn = self.val(&ExtractValueOp { container: e, position: self.cx.dense_array(64, &[0]), res: ptr, ..Default::default() });
                    self.push(&call0(vec![catch, data, exn]));
                    let one = self.int_const(i32_, 1);
                    self.push(&BrOp { dest: join, dest_operands: vec![one], ..Default::default() });
                    self.cur = ok;
                    let zero = self.int_const(i32_, 0);
                    self.push(&BrOp { dest: join, dest_operands: vec![zero], ..Default::default() });
                    let h_ty = i32_;
                    let r = self.part.cfg.block_mut(join).insert_arg(0, h_ty, None);
                    self.cur = join;
                    r
                }
            }
            "likely" | "unlikely" => self.imm(&args[0].node)?,
            "cold_path" | "assume" => return Ok(true),
            "copy" | "copy_nonoverlapping" | "write_bytes" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).ok_or_else(Uncovered::any)?;
                let size = self.cx.size_of(pointee);
                let count = self.imm(&args[2].node)?;
                let k = self.int_const(isz, i128::from(size));
                let n = self.bin(Bin::Mul, count, k, isz);
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                // 同 rustc 的 LLVM 后端出 llvm.memmove / llvm.memset 内建（不直接调库函数）：选指令才能把常量长度的小块就地展开
                match name {
                    "copy" => {
                        let m = MemmoveOp { dst: b, src: a, len: n, is_volatile: self.cx.bool_attr(false), ..Default::default() };
                        self.push(&m);
                    }
                    "copy_nonoverlapping" => self.memcpy_n(b, a, n),
                    _ => self.memset_n(a, b, n),
                }
                return Ok(true);
            }
            "typed_swap_nonoverlapping" => {
                let l = self.layout(gargs.type_at(0));
                let size = l.size.bytes();
                let x = self.imm(&args[0].node)?;
                let y = self.imm(&args[1].node)?;
                if let Repr::Scalar(s) = self.repr(l) {
                    let (a, b) = (self.load_scalar(x, s)?, self.load_scalar(y, s)?);
                    self.store_scalar_in(self.cur, b, x, s)?;
                    self.store_scalar_in(self.cur, a, y, s)?;
                } else if size > 0 {
                    let tmp = self.alloca_of(IrTy::I8, size, l.align.bytes());
                    self.memcpy(tmp, x, size);
                    self.memcpy(x, y, size);
                    self.memcpy(y, tmp, size);
                }
                return Ok(true);
            }
            "assert_inhabited" | "assert_zero_valid" | "assert_mem_uninitialized_valid" => {
                if name == "assert_inhabited" && self.layout(gargs.type_at(0)).is_uninhabited() {
                    self.trap();
                }
                return Ok(true);
            }
            "caller_location" => self.caller_location()?,
            "black_box" => {
                let v = self.operand(&args[0].node)?;
                let (daddr, dl) = self.place(dest)?;
                self.store(v, daddr, dl)?;
                return Ok(true);
            }
            "abort_immediate" => {
                self.trap();
                return Ok(true);
            }
            "ptr_offset_from" | "ptr_offset_from_unsigned" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).ok_or_else(Uncovered::any)?;
                let size = self.cx.size_of(pointee);
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let a = self.val(&PtrToIntOp { arg: a, res: isz, ..Default::default() });
                let b = self.val(&PtrToIntOp { arg: b, res: isz, ..Default::default() });
                let d = self.bin(Bin::Sub, a, b, isz);
                if size == 1 {
                    d
                } else {
                    let k = self.int_const(isz, i128::from(size));
                    self.bin(if name == "ptr_offset_from" { Bin::SDiv } else { Bin::UDiv }, d, k, isz)
                }
            }
            "arith_offset" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).ok_or_else(Uncovered::any)?;
                let size = self.cx.size_of(pointee);
                let p = self.imm(&args[0].node)?;
                let n = self.imm(&args[1].node)?;
                self.gep_dyn(p, n, size, 0)
            }
            "raw_eq" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).ok_or_else(Uncovered::any)?;
                let size = self.layout(pointee).size.bytes();
                if size == 0 {
                    self.val(&ConstantOp { value: self.cx.bool_attr(true), res: IrTy::I1, ..Default::default() })
                } else {
                    let a = self.imm(&args[0].node)?;
                    let b = self.imm(&args[1].node)?;
                    let n = self.int_const(isz, i128::from(size));
                    let r = self.memcmp(a, b, n);
                    let zero = self.int_const(i32_, 0);
                    self.icmp(ICmpPredicate::Eq, r, zero)
                }
            }
            "compare_bytes" => {
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let n = self.imm(&args[2].node)?;
                self.memcmp(a, b, n)
            }
            "ctlz" | "ctlz_nonzero" | "cttz" | "cttz_nonzero" => {
                let (x, t, _) = self.int_arg(&args[0].node)?;
                let poison = self.cx.bool_attr(name.ends_with("_nonzero"));
                let n = if name.starts_with("ctlz") {
                    self.val(&CountLeadingZerosOp { in_: x, is_zero_poison: poison, res: t, ..Default::default() })
                } else {
                    self.val(&CountTrailingZerosOp { in_: x, is_zero_poison: poison, res: t, ..Default::default() })
                };
                self.int_resize(n, t, i32_, false)
            }
            "bswap" | "bitreverse" => {
                let (x, t, w) = self.int_arg(&args[0].node)?;
                if w == 8 && name == "bswap" {
                    x
                } else if name == "bswap" {
                    self.val(&ByteSwapOp { in_: x, res: t, ..Default::default() })
                } else {
                    self.val(&BitReverseOp { in_: x, res: t, ..Default::default() })
                }
            }
            "saturating_add" | "saturating_sub" => {
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                let signed = self.operand_ty(&args[0].node).is_signed();
                match (name == "saturating_add", signed) {
                    (true, true) => self.val(&SAddSat { a, b, res: t, ..Default::default() }),
                    (true, false) => self.val(&UAddSat { a, b, res: t, ..Default::default() }),
                    (false, true) => self.val(&SSubSat { a, b, res: t, ..Default::default() }),
                    (false, false) => self.val(&USubSat { a, b, res: t, ..Default::default() }),
                }
            }
            "exact_div" => {
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                self.bin(if self.operand_ty(&args[0].node).is_signed() { Bin::SDiv } else { Bin::UDiv }, a, b, t)
            }
            "volatile_load" | "unaligned_volatile_load" => {
                let p = self.imm(&args[0].node)?;
                let (daddr, dl) = self.place(dest)?;
                let v = match self.repr(dl) {
                    Repr::Scalar(s) => V::Imm(self.volatile_load(p, s)?),
                    _ => self.load(Some(p), dl)?,
                };
                self.store(v, daddr, dl)?;
                return Ok(true);
            }
            "volatile_store" | "unaligned_volatile_store" => {
                let p = self.imm(&args[0].node)?;
                let l = self.layout(self.operand_ty(&args[1].node));
                let v = self.operand(&args[1].node)?;
                match (v, self.repr(l)) {
                    (V::Imm(x), Repr::Scalar(s)) => self.volatile_store(x, p, s)?,
                    (v, _) => self.store(v, Some(p), l)?,
                }
                return Ok(true);
            }
            "size_of_val" | "align_of_val" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).ok_or_else(Uncovered::any)?;
                let l = self.layout(pointee);
                if l.is_sized() {
                    let v = if name == "size_of_val" { l.size.bytes() } else { l.align.bytes() };
                    self.int_const(isz, i128::from(v))
                } else {
                    let V::Pair(_, meta) = self.operand(&args[0].node)? else { return Err(Uncovered::any()) };
                    let (sz, al) = self.size_and_align_of_dst(l, meta)?;
                    if name == "size_of_val" { sz } else { al }
                }
            }
            n if n.starts_with("atomic_") => return self.atomic(n, gargs, args, dest),
            n if n.starts_with("simd_") => return self.simd(n, args, dest),
            _ => return Ok(false),
        };
        let (daddr, dl) = self.place(dest)?;
        self.store(V::Imm(v), daddr, dl)?;
        Ok(true)
    }

    /// (x + a - 1) & -a（同 function.rs 里的写法：one、a-1、加、zero、取负、与，依次）
    fn align_up(&mut self, x: ValueId, a: ValueId) -> ValueId {
        let isz = self.cx.isize_ty();
        let one = self.int_const(isz, 1);
        let am1 = self.bin(Bin::Sub, a, one, isz);
        let up = self.bin(Bin::Add, x, am1, isz);
        let zero = self.int_const(isz, 0);
        let neg = self.bin(Bin::Sub, zero, a, isz);
        self.bin(Bin::And, up, neg, isz)
    }

    /// 同 function.rs 的 `size_and_align_of_dst`：不定长类型（元数据 `meta`）的（大小，对齐）
    fn size_and_align_of_dst(&mut self, l: TyAndLayout<'tcx>, meta: ValueId) -> C<(ValueId, ValueId)> {
        let isz = self.cx.isize_ty();
        match l.ty.kind() {
            ty::Slice(_) | ty::Str => {
                let elem = match l.ty.kind() {
                    ty::Slice(e) => self.layout(*e),
                    _ => self.layout(self.cx.tcx.types.u8),
                };
                let k = self.int_const(isz, i128::from(elem.size.bytes()));
                let s = if elem.size.bytes() == 1 { meta } else { self.bin(Bin::Mul, meta, k, isz) };
                Ok((s, self.int_const(isz, i128::from(elem.align.bytes()))))
            }
            ty::Dynamic(..) => {
                let psize = self.cx.tcx.data_layout.pointer_size().bytes();
                let sa = self.gep_in(self.cur, meta, psize);
                let s = self.val(&LoadOp { addr: sa, res: isz, ..Default::default() });
                let aa = self.gep_in(self.cur, meta, 2 * psize);
                let a = self.val(&LoadOp { addr: aa, res: isz, ..Default::default() });
                Ok((s, a))
            }
            ty::Adt(..) | ty::Tuple(..) => {
                let n = l.fields.count();
                if n == 0 {
                    return Err(Uncovered::any());
                }
                let last = l.field(&self.cx, n - 1);
                let offset = l.fields.offset(n - 1).bytes();
                let (ts, ta) = self.size_and_align_of_dst(last, meta)?;
                let off = self.int_const(isz, i128::from(offset));
                let s = self.bin(Bin::Add, off, ts, isz);
                let a = if matches!(l.ty.kind(), ty::Adt(d, _) if d.repr().packed()) {
                    self.int_const(isz, i128::from(l.align.bytes()))
                } else {
                    let pa = self.int_const(isz, i128::from(l.align.bytes()));
                    let gt = self.icmp(ICmpPredicate::Ugt, ta, pa);
                    self.select(gt, ta, pa, isz)
                };
                let s = self.align_up(s, a);
                Ok((s, a))
            }
            _ => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `atomic`
    fn atomic(&mut self, name: &str, gargs: ty::GenericArgs<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<bool> {
        use mliruno::format::dialects::llvm::{AtomicBinOp as B, AtomicOrdering as O};
        let ord = |i: usize| -> O {
            use rustc_middle::ty::AtomicOrdering as R;
            match gargs.const_at(i).to_value().to_branch()[0].to_leaf().to_atomic_ordering() {
                R::Relaxed => O::Monotonic,
                R::Release => O::Release,
                R::Acquire => O::Acquire,
                R::AcqRel => O::AcqRel,
                R::SeqCst => O::SeqCst,
            }
        };
        if matches!(name, "atomic_fence" | "atomic_singlethreadfence") {
            let syncscope = (name == "atomic_singlethreadfence").then(|| self.cx.str_attr("singlethread"));
            self.push(&FenceOp { ordering: ord(0), syncscope, ..Default::default() });
            return Ok(true);
        }
        let tl = self.layout(gargs.type_at(0));
        let Repr::Scalar(sc) = self.repr(tl) else { return Err(Uncovered::any()) };
        let t = self.imm_ty(sc)?;
        let alignment = Some(self.cx.int_attr(i128::from(tl.size.bytes()), 64));
        let p = self.imm(&args[0].node)?;
        let v = match name {
            "atomic_load" => self.val(&LoadOp { addr: p, ordering: Some(ord(1)), alignment, res: t, ..Default::default() }),
            "atomic_store" => {
                let v = self.imm(&args[1].node)?;
                self.push(&StoreOp { value: v, addr: p, ordering: Some(ord(1)), alignment, ..Default::default() });
                return Ok(true);
            }
            "atomic_cxchg" | "atomic_cxchgweak" => {
                let old = self.imm(&args[1].node)?;
                let new = self.imm(&args[2].node)?;
                let st = self.cx.pair(t, IrTy::I1);
                let x = AtomicCmpXchgOp {
                    ptr: p,
                    cmp: old,
                    val: new,
                    success_ordering: ord(1),
                    failure_ordering: ord(2),
                    alignment,
                    weak: name == "atomic_cxchgweak",
                    res: st,
                    ..Default::default()
                };
                let r = self.val(&x);
                let x = self.val(&ExtractValueOp { container: r, position: self.cx.dense_array(64, &[0]), res: t, ..Default::default() });
                let ok = self.val(&ExtractValueOp { container: r, position: self.cx.dense_array(64, &[1]), res: mliruno::context::Ty::I1, ..Default::default() });
                let (daddr, dl) = self.place(dest)?;
                self.store(V::Pair(x, ok), daddr, dl)?;
                return Ok(true);
            }
            _ => {
                let (op, at) = match name {
                    "atomic_xchg" => (B::Xchg, 1),
                    "atomic_xadd" => (B::Add, 2),
                    "atomic_xsub" => (B::Sub, 2),
                    "atomic_and" => (B::And, 2),
                    "atomic_nand" => (B::Nand, 2),
                    "atomic_or" => (B::Or, 2),
                    "atomic_xor" => (B::Xor, 2),
                    "atomic_max" => (B::Max, 1),
                    "atomic_min" => (B::Min, 1),
                    "atomic_umax" => (B::Umax, 1),
                    "atomic_umin" => (B::Umin, 1),
                    _ => return Ok(false),
                };
                // 指针的算术 / 位运算原子操作：按指针宽度的整数做，结果再转回指针
                if t == self.cx.ptr() && !matches!(op, B::Xchg) {
                    let isz = self.cx.isize_ty();
                    let mut v = self.imm(&args[1].node)?;
                    if self.operand_ty(&args[1].node).is_any_ptr() {
                        v = self.val(&PtrToIntOp { arg: v, res: isz, ..Default::default() });
                    }
                    let r = self.val(&AtomicRMWOp { ptr: p, val: v, bin_op: op, ordering: ord(at), alignment, res: isz, ..Default::default() });
                    let r = self.val(&IntToPtrOp { arg: r, res: self.cx.ptr(), ..Default::default() });
                    let (daddr, dl) = self.place(dest)?;
                    self.store(V::Imm(r), daddr, dl)?;
                    return Ok(true);
                }
                let v = self.imm(&args[1].node)?;
                self.val(&AtomicRMWOp { ptr: p, val: v, bin_op: op, ordering: ord(at), alignment, res: t, ..Default::default() })
            }
        };
        let (daddr, dl) = self.place(dest)?;
        self.store(V::Imm(v), daddr, dl)?;
        Ok(true)
    }

    /// 同 function/llvm_intr.rs 的 `llvm_intrinsic`：core::arch 里 `link_name = "llvm.…"` 的 LLVM 内建函数
    fn llvm_intrinsic(&mut self, name: &str, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<()> {
        use ICmpPredicate as P;
        let tcx = self.cx.tcx;
        let base = name.split('.').take(2).collect::<Vec<_>>().join(".");
        // 结果向量的（元素个数, 元素标量, 目标地址）；不是 SIMD 时没覆盖
        let simd_dest = |me: &mut Self| -> C<(u64, Scalar, Option<ValueId>)> {
            let (daddr, dl) = me.place(dest)?;
            if !dl.ty.is_simd() {
                return Err(Uncovered::any());
            }
            let (n, et) = dl.ty.simd_size_and_type(tcx);
            let Repr::Scalar(s) = me.repr(me.layout(et)) else { return Err(Uncovered::any()) };
            Ok((n, s, daddr))
        };
        let mems = |me: &mut Self| -> C<(ValueId, ValueId)> {
            let (V::Mem(a), V::Mem(b)) = (me.operand(&args[0].node)?, me.operand(&args[1].node)?) else { return Err(Uncovered::any()) };
            Ok((a, b))
        };
        match base.as_str() {
            "fptosi.sat" | "fptoui.sat" => {
                let signed = base == "fptosi.sat";
                let (daddr, dl) = self.place(dest)?;
                let sl = self.layout(self.operand_ty(&args[0].node));
                if let (Repr::Scalar(s), Repr::Scalar(ds)) = (self.repr(sl), self.repr(dl)) {
                    let x = self.imm(&args[0].node)?;
                    let (ft, tt) = (self.mem_ty(s)?, self.mem_ty(ds)?);
                    let v = self.float_to_int(x, ft, tt, signed);
                    return self.store(V::Imm(v), daddr, dl);
                }
                if !sl.ty.is_simd() || !dl.ty.is_simd() {
                    return Err(Uncovered::any());
                }
                let (n, et) = sl.ty.simd_size_and_type(tcx);
                let (_, dt) = dl.ty.simd_size_and_type(tcx);
                let (Repr::Scalar(s), Repr::Scalar(ds)) = (self.repr(self.layout(et)), self.repr(self.layout(dt))) else { return Err(Uncovered::any()) };
                let V::Mem(src) = self.operand(&args[0].node)? else { return Err(Uncovered::any()) };
                let Some(daddr) = daddr else { return Ok(()) };
                let (ft, tt) = (self.mem_ty(s)?, self.mem_ty(ds)?);
                let (ssz, dsz) = (s.size(&self.cx).bytes(), ds.size(&self.cx).bytes());
                let isz = self.cx.isize_ty();
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let k = self.int_const(isz, i128::from(i));
                    let a = self.gep_dyn(src, k, ssz, GEP_INBOUNDS_NUW);
                    let x = self.load_scalar(a, s)?;
                    vals.push(self.float_to_int(x, ft, tt, signed));
                }
                for (i, v) in vals.into_iter().enumerate() {
                    let a = self.gep_in(self.cur, daddr, i as u64 * dsz);
                    self.store_scalar_in(self.cur, v, a, ds)?;
                }
                Ok(())
            }
            "aarch64.isb" | "aarch64.dmb" | "aarch64.dsb" => {
                let insn = &name["aarch64.".len()..];
                let a = InlineAsmOp {
                    asm_string: self.cx.str_attr(&format!("{insn} sy")),
                    constraints: self.cx.str_attr(""),
                    has_side_effects: true,
                    ..Default::default()
                };
                self.push(&a);
                Ok(())
            }
            // 自旋等待提示：内联汇编（同 aarch64 的屏障，有副作用、不能删不能挪）
            "x86.sse2" if name == "x86.sse2.pause" => {
                let a = InlineAsmOp {
                    asm_string: self.cx.str_attr("pause"),
                    constraints: self.cx.str_attr(""),
                    has_side_effects: true,
                    ..Default::default()
                };
                self.push(&a);
                Ok(())
            }
            // `xgetbv`：ecx 选 XCR，结果在 edx:eax（高位清零），拼成 64 位（rdx 只作改写）
            "x86.xgetbv" => {
                let xcr = self.imm(&args[0].node)?;
                let a = InlineAsmOp {
                    operands: vec![xcr],
                    asm_string: self.cx.str_attr("xgetbv
shl rdx, 32
or rax, rdx"),
                    constraints: self.cx.str_attr("={rax},={rdx},{rcx}"),
                    has_side_effects: true,
                    res: vec![mliruno::context::Ty::I64, mliruno::context::Ty::I64],
                    ..Default::default()
                };
                let v = self.push(&a).ok_or_else(Uncovered::any)?;
                let (daddr, dl) = self.place(dest)?;
                self.store(V::Imm(v), daddr, dl)
            }
            _ if name.starts_with("aarch64.crc32") => {
                let insn = &name["aarch64.".len()..];
                if !matches!(insn, "crc32b" | "crc32h" | "crc32w" | "crc32x" | "crc32cb" | "crc32ch" | "crc32cw" | "crc32cx") {
                    return Err(Uncovered::any());
                }
                let crc = self.imm(&args[0].node)?;
                let data = self.imm(&args[1].node)?;
                let c = CallIntrinsicOp {
                    args: vec![crc, data],
                    intrin: self.cx.str_attr(&format!("llvm.aarch64.{insn}")),
                    op_bundle_sizes: self.cx.dense_array(32, &[]),
                    results: vec![mliruno::context::Ty::I32],
                    ..Default::default()
                };
                let v = self.val(&c);
                let (daddr, dl) = self.place(dest)?;
                self.store(V::Imm(v), daddr, dl)
            }
            _ if matches!(name, "aarch64.fjcvtzs" | "aarch64.neon.uaddlv.i32.v16i8" | "aarch64.neon.uaddlv.i32.v8i8") => {
                let a = match self.operand(&args[0].node)? {
                    V::Mem(src) => {
                        let n = if name.ends_with("v8i8") { 8 } else { 16 };
                        let vt = self.cx.vector(&[n], IrTy::I8);
                        self.val(&LoadOp { addr: src, res: vt, ..Default::default() })
                    }
                    V::Imm(x) => x,
                    _ => return Err(Uncovered::any()),
                };
                let c = CallIntrinsicOp {
                    args: vec![a],
                    intrin: self.cx.str_attr(&format!("llvm.{name}")),
                    op_bundle_sizes: self.cx.dense_array(32, &[]),
                    results: vec![mliruno::context::Ty::I32],
                    ..Default::default()
                };
                let v = self.val(&c);
                let (daddr, dl) = self.place(dest)?;
                self.store(V::Imm(v), daddr, dl)
            }
            "aarch64.neon" if name == "aarch64.neon.pmull64" => {
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let c = CallIntrinsicOp {
                    args: vec![a, b],
                    intrin: self.cx.str_attr("llvm.aarch64.neon.pmull64"),
                    op_bundle_sizes: self.cx.dense_array(32, &[]),
                    results: vec![self.cx.int(128)],
                    ..Default::default()
                };
                let v = self.val(&c);
                let (daddr, _) = self.place(dest)?;
                let Some(daddr) = daddr else { return Ok(()) };
                self.push(&StoreOp { value: v, addr: daddr, alignment: Some(self.cx.int_attr(1, 64)), ..Default::default() });
                Ok(())
            }
            "aarch64.neon" if ["umaxp", "smaxp", "uminp", "sminp"].iter().any(|p| name.starts_with(&format!("aarch64.neon.{p}."))) => {
                let pred = match &name["aarch64.neon.".len()..][..5] {
                    "umaxp" => P::Ugt,
                    "smaxp" => P::Sgt,
                    "uminp" => P::Ult,
                    _ => P::Slt,
                };
                let (n, s, daddr) = simd_dest(self)?;
                let (a, b) = mems(self)?;
                let Some(daddr) = daddr else { return Ok(()) };
                let t = self.mem_ty(s)?;
                // umaxp 交成内建、选指令出一条 umaxp（8a69afb67）；
                // smaxp / uminp / sminp 选指令不认，照旧展开
                if name.starts_with("aarch64.neon.umaxp.") {
                    self.neon_call(name, n, t, a, b, daddr);
                    return Ok(());
                }
                let sz = s.size(&self.cx).bytes();
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let (src, j) = if i < n / 2 { (a, 2 * i) } else { (b, 2 * (i - n / 2)) };
                    let (pa, pb) = (self.gep_in(self.cur, src, j * sz), self.gep_in(self.cur, src, (j + 1) * sz));
                    let (x, y) = (self.load_scalar(pa, s)?, self.load_scalar(pb, s)?);
                    let c = self.icmp(pred, x, y);
                    vals.push(self.select(c, x, y, t));
                }
                for (i, v) in vals.into_iter().enumerate() {
                    let p = self.gep_in(self.cur, daddr, i as u64 * sz);
                    self.store_scalar_in(self.cur, v, p, s)?;
                }
                Ok(())
            }
            // sqdmulh / tbl1：交成内建，选指令各出一条（zmij 的定点乘
            // 原来逐道 sext / mul / ashr / 饱和 / trunc 展开）
            "aarch64.neon" if name.starts_with("aarch64.neon.sqdmulh.") => {
                let (n, s, daddr) = simd_dest(self)?;
                let (a, b) = mems(self)?;
                let Some(daddr) = daddr else { return Ok(()) };
                let t = self.mem_ty(s)?;
                self.neon_call(name, n, t, a, b, daddr);
                Ok(())
            }
            "aarch64.neon" if name.starts_with("aarch64.neon.tbl1.") => {
                let (n, s, daddr) = simd_dest(self)?;
                let (tab, idx) = mems(self)?;
                let Some(daddr) = daddr else { return Ok(()) };
                let t = self.mem_ty(s)?;
                self.neon_call(name, n, t, tab, idx, daddr);
                Ok(())
            }
            // x86 目标特性内建：向量操作数读成向量、出 `llvm.call_intrinsic`，由选指令直接选成一条机器指令
            // （llvm_to_x86/intr.rs 的 X86Intrinsic；调用它的函数带 target_feature）。256 / 512 位版（avx2 的 pshufb、pmaddubsw，
            // vpclmulqdq）按定义每 128 位一段独立运算：按目标宽度分段（[`FnB::vloads`]），每段出一次 128 位的内建
            _ if matches!(
                name,
                "x86.ssse3.pshuf.b.128" | "x86.avx2.pshuf.b" | "x86.ssse3.pmadd.ub.sw.128" | "x86.avx2.pmadd.ub.sw" | "x86.sse2.pmulhu.w" | "x86.pclmulqdq" | "x86.pclmulqdq.256" | "x86.pclmulqdq.512" | "x86.sha256msg1" | "x86.sha256msg2" | "x86.sha256rnds2"
            ) =>
            {
                let (n, s, daddr) = simd_dest(self)?;
                let Some(daddr) = daddr else { return Ok(()) };
                let t = self.mem_ty(s)?;
                let bits = n * s.size(&self.cx).bits();
                let wide = matches!(name, "x86.avx2.pshuf.b" | "x86.avx2.pmadd.ub.sw" | "x86.pclmulqdq.256" | "x86.pclmulqdq.512");
                if self.vector_bits() != 128 || !(bits == 128 || wide && matches!(bits, 256 | 512)) {
                    return Err(Uncovered::any());
                }
                let intrin = match name {
                    "x86.avx2.pshuf.b" => "x86.ssse3.pshuf.b.128",
                    "x86.avx2.pmadd.ub.sw" => "x86.ssse3.pmadd.ub.sw.128",
                    "x86.pclmulqdq.256" | "x86.pclmulqdq.512" => "x86.pclmulqdq",
                    _ => name,
                };
                // 各操作数：向量按 128 位分段，标量（立即数）每段都用
                let segs = bits / 128;
                let mut ops: Vec<Result<Vec<ValueId>, ValueId>> = Vec::with_capacity(args.len());
                for a in args.iter() {
                    if self.operand_ty(&a.node).is_simd() {
                        let (p, an, as_, _) = self.simd_arg(&a.node, false)?;
                        let at = self.mem_ty(as_)?;
                        if an * as_.size(&self.cx).bits() != bits {
                            return Err(Uncovered::any());
                        }
                        ops.push(Ok(self.vloads(p, an, as_, at)));
                    } else {
                        ops.push(Err(self.imm(&a.node)?));
                    }
                }
                let seg_ty = self.vec_ty(n / segs, t);
                let mut outs = Vec::with_capacity(segs as usize);
                for k in 0..segs as usize {
                    let c = CallIntrinsicOp {
                        args: ops.iter().map(|o| match o {
                            Ok(v) => v[k],
                            Err(x) => *x,
                        }).collect(),
                        intrin: self.cx.str_attr(&format!("llvm.{intrin}")),
                        op_bundle_sizes: self.cx.dense_array(32, &[]),
                        results: vec![seg_ty],
                        ..Default::default()
                    };
                    outs.push(self.val(&c));
                }
                self.vstores(&outs, daddr, n, s);
                Ok(())
            }
            _ => Err(Uncovered::what(format!("LLVM 内建函数 `llvm.{name}`"))),
        }
    }

    /// 同 function/asm.rs 的 `asm_const`：`const` 操作数的十进制写法
    fn asm_const(&mut self, value: &mir::ConstOperand<'tcx>) -> C<String> {
        let cv = self.mono(value.const_);
        let ty = cv.ty();
        let Ok(val) = cv.eval(self.cx.tcx, self.cx.typing_env(), value.span) else { return Err(Uncovered::any()) };
        let si = val.try_to_scalar().and_then(|s| s.try_to_scalar_int().ok()).ok_or_else(Uncovered::any)?;
        let size = si.size();
        Ok(if ty.is_signed() { si.to_int(size).to_string() } else { si.to_uint(size).to_string() })
    }

    /// 同 function/asm.rs 的 `inline_asm`（只做 aarch64；模板只有注释的任何架构都行）
    fn inline_asm(&mut self, template: &[rustc_ast::InlineAsmTemplatePiece], operands: &[mir::InlineAsmOperand<'tcx>], options: rustc_ast::InlineAsmOptions, targets: &[BasicBlock]) -> C<()> {
        use mir::InlineAsmOperand as O;
        use rustc_ast::{InlineAsmOptions, InlineAsmTemplatePiece};
        use rustc_target::asm::{AArch64InlineAsmRegClass as A, InlineAsmRegClass, InlineAsmRegOrRegClass, X86InlineAsmRegClass as X};
        let finish = |me: &mut Self| match targets.first() {
            Some(&bb) if !options.contains(InlineAsmOptions::NORETURN) => me.br(bb),
            _ => {
                me.push(&UnreachableOp::default());
            }
        };
        if is_empty_template(template) {
            for o in operands {
                if let O::InOut { in_value, out_place: Some(p), .. } = o {
                    let v = self.operand(in_value)?;
                    let (daddr, dl) = self.place(*p)?;
                    self.store(v, daddr, dl)?;
                }
            }
            finish(self);
            return Ok(());
        }
        let Some(arch) = AsmArch::of(&self.cx.tcx.sess.target.arch) else { return Err(Uncovered::any()) };
        // x86 只认 Intel 语法（rustc 的缺省）
        if arch == AsmArch::X86 && options.contains(InlineAsmOptions::ATT_SYNTAX) {
            return Err(Uncovered::any());
        }
        // 已占的寄存器：显式给的，以及按类取过的（x86 的 `reg` 与 `reg_abcd` 会取到同一批）
        let mut used: Vec<Reg> = operands
            .iter()
            .filter_map(|o| match o {
                O::In { reg: InlineAsmRegOrRegClass::Reg(r), .. } | O::Out { reg: InlineAsmRegOrRegClass::Reg(r), .. } | O::InOut { reg: InlineAsmRegOrRegClass::Reg(r), .. } => arch.named(&r.name()),
                _ => None,
            })
            .collect();
        let mut take = |fp: bool, pool: &mut dyn Iterator<Item = u8>| {
            let r = pool.map(|n| (fp, n)).find(|r| !used.contains(r))?;
            used.push(r);
            Some(r)
        };
        let mut regs: Vec<Option<Reg>> = Vec::with_capacity(operands.len());
        // 各操作数的大小（x86 的通用寄存器不写修饰符时按它取宽度）
        let mut sizes: Vec<u64> = Vec::with_capacity(operands.len());
        for o in operands {
            sizes.push(match o {
                O::In { value, .. } | O::InOut { in_value: value, .. } => self.layout(self.operand_ty(value)).size.bytes(),
                O::Out { place: Some(p), .. } => self.layout(self.mono(p.ty(self.mir, self.cx.tcx).ty)).size.bytes(),
                _ => 8,
            });
            let reg = match o {
                O::In { reg, .. } | O::Out { reg, .. } | O::InOut { reg, .. } => reg,
                O::Label { .. } => return Err(Uncovered::any()),
                _ => {
                    regs.push(None);
                    continue;
                }
            };
            let r = match reg {
                InlineAsmRegOrRegClass::Reg(r) => arch.named(&r.name()),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::AArch64(A::reg) | InlineAsmRegClass::X86(X::reg)) => take(false, &mut arch.gp_pool().iter().copied()),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::AArch64(A::vreg)) => take(true, &mut (16u8..32)),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::AArch64(A::vreg_low16)) => take(true, &mut (0u8..8)),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::X86(X::reg_abcd | X::reg_byte)) => take(false, &mut (0u8..4)),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::X86(X::xmm_reg)) => take(true, &mut (0u8..16)),
                InlineAsmRegOrRegClass::RegClass(_) => return Err(Uncovered::any()),
            };
            regs.push(Some(r.ok_or_else(Uncovered::any)?));
        }
        let mut text = String::new();
        for piece in template {
            match piece {
                InlineAsmTemplatePiece::String(s) => text.push_str(s),
                InlineAsmTemplatePiece::Placeholder { operand_idx, modifier, .. } => match (&operands[*operand_idx], regs[*operand_idx]) {
                    (_, Some(r)) => text.push_str(&arch.spell(r, *modifier, sizes[*operand_idx]).ok_or_else(Uncovered::any)?),
                    (O::Const { value }, None) => {
                        let s = self.asm_const(value)?;
                        text.push_str(&s);
                    }
                    (O::SymFn { value }, None) => {
                        let ty = self.mono(value.const_).ty();
                        let ty::FnDef(def_id, gargs) = *ty.kind() else { return Err(Uncovered::any()) };
                        let gargs = gargs.no_bound_vars().ok_or_else(Uncovered::any)?;
                        let inst = Instance::expect_resolve(self.cx.tcx, self.cx.typing_env(), def_id, gargs, rustc_span::DUMMY_SP);
                        text.push_str(self.cx.tcx.symbol_name(inst).name);
                    }
                    (O::SymStatic { def_id }, None) => text.push_str(self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, *def_id)).name),
                    _ => return Err(Uncovered::any()),
                },
            }
        }
        let (mut ins, mut in_cons) = (Vec::new(), Vec::new());
        let (mut outs, mut out_tys, mut out_cons) = (Vec::new(), Vec::new(), Vec::new());
        for (o, r) in operands.iter().zip(&regs) {
            let Some(r) = *r else { continue };
            let (input, output) = match o {
                O::In { value, .. } => (Some(value), None),
                O::Out { place, .. } => (None, Some(*place)),
                O::InOut { in_value, out_place, .. } => (Some(in_value), Some(*out_place)),
                _ => (None, None),
            };
            if let Some(v) = input {
                let l = self.layout(self.operand_ty(v));
                let Repr::Scalar(s) = self.repr(l) else { return Err(Uncovered::any()) };
                self.imm_ty(s)?;
                ins.push(self.imm(v)?);
                in_cons.push(format!("{{{}}}", arch.constraint(r)));
            }
            if let Some(place) = output {
                let ty = match place {
                    Some(p) => {
                        let (_, l) = self.place(p)?;
                        let Repr::Scalar(s) = self.repr(l) else { return Err(Uncovered::any()) };
                        self.imm_ty(s)?
                    }
                    None if r.0 => IrTy::F64,
                    None => IrTy::I64,
                };
                outs.push(place);
                out_tys.push(ty);
                out_cons.push(format!("={{{}}}", arch.constraint(r)));
            }
        }
        let cons: Vec<String> = out_cons.into_iter().chain(in_cons).collect();
        let a = InlineAsmOp {
            operands: ins,
            asm_string: self.cx.str_attr(&text),
            constraints: self.cx.str_attr(&cons.join(",")),
            has_side_effects: true,
            res: out_tys.clone(),
            ..Default::default()
        };
        let op = self.part.at(At::End(self.cur), &a);
        let results: Vec<ValueId> = self.part.cfg.op(op).results().to_vec();
        for (place, v) in outs.into_iter().zip(results) {
            let Some(p) = place else { continue };
            let (daddr, dl) = self.place(p)?;
            self.store(V::Imm(v), daddr, dl)?;
        }
        finish(self);
        Ok(())
    }

    /// `n` 道 `t`（标量 `s`）的向量运算 `op` 出成向量：总宽是目标向量宽度的一半或整数倍（更宽的分段做，见
    /// [`FnB::vloads`]）、读写与 `op` 目标都选得出来（问选指令的
    /// [`vector_op`](mliruno::pass::LlvmToX86)，不列目标名单）；否则逐道展开
    fn vec_op(&self, op: VecOp, n: u64, s: Scalar, t: IrTy) -> bool {
        use mliruno::pass::{LlvmToAarch64, LlvmToRiscv, LlvmToX86};
        use rustc_target::spec::Arch;
        let (lane, float) = match t {
            IrTy::I8 | IrTy::I16 | IrTy::I32 | IrTy::I64 => (self.cx.int_width(t).unwrap_or(0), false),
            IrTy::F32 => (32, true),
            IrTy::F64 => (64, true),
            _ => return false,
        };
        let bits = n * s.size(&self.cx).bits();
        let vb = self.vector_bits();
        if vb == 0 || bits == 0 || !(bits % vb == 0 || (bits * 2 == vb && u64::from(lane) < bits)) {
            return false;
        }
        let has = |op: VecOp, lane: u32| match self.cx.tcx.sess.target.arch {
            Arch::AArch64 => LlvmToAarch64::vector_op(op, lane, float),
            Arch::X86_64 => LlvmToX86::vector_op(op, lane, float),
            Arch::RiscV32 | Arch::RiscV64 => <LlvmToRiscv>::vector_op(op, lane, float),
            _ => false,
        };
        // 移位：这里还看不出移位量各道相同（`_mm_slli_*` 传的是铺满的向量，优化之后才是常量）；有均匀常量移位的目标，
        // 选指令对别的移位量逐道兜底，所以也出向量
        let uniform = match op {
            VecOp::ShlVar => has(VecOp::Shl, lane),
            VecOp::LShrVar => has(VecOp::LShr, lane),
            VecOp::AShrVar => has(VecOp::AShr, lane),
            _ => false,
        };
        // 64 位道的乘：没有整向量乘法、但有 32 位加宽乘的（aarch64 umull / smull）也出向量，由选指令合成
        has(VecOp::Load, lane) && has(VecOp::Store, lane) && (has(op, lane) || uniform || (op == VecOp::Mul && lane == 64 && has(VecOp::MulWide { signed: false }, 32)))
    }

    /// 目标向量寄存器的位宽（没有向量的为 0）
    fn vector_bits(&self) -> u64 {
        use mliruno::pass::{LlvmToAarch64, LlvmToRiscv, LlvmToX86};
        use rustc_target::spec::Arch;
        u64::from(match self.cx.tcx.sess.target.arch {
            Arch::AArch64 => LlvmToAarch64::vector_bits(),
            Arch::X86_64 => LlvmToX86::vector_bits(),
            Arch::RiscV32 | Arch::RiscV64 => <LlvmToRiscv>::vector_bits(),
            _ => 0,
        })
    }

    /// 一个向量寄存器放得下几道 `s`（[`FnB::vec_op`] 答是之后才用）
    fn neon_lanes(&self, s: Scalar) -> u64 {
        self.vector_bits() / s.size(&self.cx).bits()
    }

    /// `n` 道的向量按目标宽度分段读：每段一个整向量，低位的段在前；放得进一个寄存器的就是一段（[`FnB::vload`]）
    fn vloads(&mut self, addr: ValueId, n: u64, s: Scalar, t: IrTy) -> Vec<ValueId> {
        let w = self.neon_lanes(s);
        if n <= w {
            return vec![self.vload(addr, n, s, t)];
        }
        let step = w * s.size(&self.cx).bytes();
        (0..n / w)
            .map(|i| {
                let a = self.gep_in(self.cur, addr, i * step);
                self.vload(a, w, s, t)
            })
            .collect()
    }

    /// 把各段（同 [`FnB::vloads`] 的分法）写回 `addr`
    fn vstores(&mut self, segs: &[ValueId], addr: ValueId, n: u64, s: Scalar) {
        let w = self.neon_lanes(s);
        let step = w * s.size(&self.cx).bytes();
        for (i, &v) in segs.iter().enumerate() {
            let a = self.gep_in(self.cur, addr, i as u64 * step);
            self.vstore(v, a, n.min(w), s);
        }
    }

    fn vec_ty(&self, n: u64, t: IrTy) -> IrTy {
        self.cx.vector(&[n as i64], t)
    }

    /// 同 function.rs 的 `vload`
    fn vload(&mut self, addr: ValueId, n: u64, s: Scalar, t: IrTy) -> ValueId {
        let w = self.neon_lanes(s);
        if n == w {
            return self.val(&LoadOp { addr, res: self.vec_ty(w, t), ..Default::default() });
        }
        let i64_ = IrTy::I64;
        let v2 = self.vec_ty(2, i64_);
        let x = self.val(&LoadOp { addr, res: i64_, ..Default::default() });
        let z = self.val(&ZeroOp { res: v2, ..Default::default() });
        let c = self.int_const(i64_, 0);
        let v = self.val(&InsertElementOp { vector: z, value: x, position: c, res: v2, ..Default::default() });
        self.val(&BitcastOp { arg: v, res: self.vec_ty(w, t), ..Default::default() })
    }

    /// 同 function.rs 的 `vstore`
    fn vstore(&mut self, v: ValueId, addr: ValueId, n: u64, s: Scalar) {
        let w = self.neon_lanes(s);
        if n == w {
            self.push(&StoreOp { value: v, addr, ..Default::default() });
            return;
        }
        let i64_ = IrTy::I64;
        let b = self.val(&BitcastOp { arg: v, res: self.vec_ty(2, i64_), ..Default::default() });
        let c = self.int_const(i64_, 0);
        let x = self.val(&ExtractElementOp { vector: b, position: c, res: i64_, ..Default::default() });
        self.push(&StoreOp { value: x, addr, ..Default::default() });
    }

    /// 同 function.rs 的 `const_u32s`：编译期常量的 `[u32; N]`（`simd_shuffle` 的下标）
    fn const_u32s(&self, op: &Operand<'tcx>) -> Option<Vec<u32>> {
        use rustc_middle::mir::interpret::alloc_range;
        let Operand::Constant(c) = op else { return None };
        let cv = self.mono(c.const_);
        let tcx = self.cx.tcx;
        let n = match cv.ty().kind() {
            ty::Array(_, len) => len.try_to_target_usize(tcx)?,
            ty::Adt(def, args) if def.is_struct() && def.non_enum_variant().fields.len() == 1 => {
                let f = def.non_enum_variant().fields.iter().next()?;
                match f.ty(tcx, *args).skip_norm_wip().kind() {
                    ty::Array(_, len) => len.try_to_target_usize(tcx)?,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let Ok(mir::ConstValue::Indirect { alloc_id, offset }) = cv.eval(tcx, self.cx.typing_env(), c.span) else { return None };
        let alloc = tcx.global_alloc(alloc_id).unwrap_memory();
        (0..n)
            .map(|i| match alloc.inner().read_scalar(&self.cx, alloc_range(offset + Size::from_bytes(4 * i), Size::from_bytes(4)), false) {
                Ok(ConstScalar::Int(x)) => u32::try_from(x.to_bits(Size::from_bytes(4))).ok(),
                _ => None,
            })
            .collect()
    }

    /// 向量实参：（地址，元素个数，元素标量，元素类型）；`int`：只收整数元素（同 function.rs 的 `vector` / `any_vector`）
    fn simd_arg(&mut self, op: &Operand<'tcx>, int: bool) -> C<(ValueId, u64, Scalar, Ty<'tcx>)> {
        let ty = self.operand_ty(op);
        if !ty.is_simd() {
            return Err(Uncovered::any());
        }
        let (n, et) = ty.simd_size_and_type(self.cx.tcx);
        let Repr::Scalar(s) = self.repr(self.layout(et)) else { return Err(Uncovered::any()) };
        if int && !matches!(s.primitive(), Primitive::Int(..)) {
            return Err(Uncovered::any());
        }
        let V::Mem(addr) = self.operand(op)? else { return Err(Uncovered::any()) };
        Ok((addr, n, s, et))
    }

    /// 第 i 个元素
    fn lane(&mut self, addr: ValueId, s: Scalar, i: u64) -> C<ValueId> {
        let a = self.gep_in(self.cur, addr, i * s.size(&self.cx).bytes());
        self.load_scalar(a, s)
    }

    /// 同 function.rs 的 `simd`：SIMD 内建函数（不认得的返回 `false`）
    fn simd(&mut self, name: &str, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<bool> {
        use ICmpPredicate as P;
        let tcx = self.cx.tcx;
        let i1 = IrTy::I1;
        let i64_ = IrTy::I64;
        let (daddr, dl) = self.place(dest)?;
        // 结果向量：逐元素写回
        let out = |me: &mut Self, vals: Vec<ValueId>| -> C<bool> {
            let Some(daddr) = daddr else { return Ok(true) };
            let (_, et) = dl.ty.simd_size_and_type(tcx);
            let Repr::Scalar(s) = me.repr(me.layout(et)) else { return Err(Uncovered::any()) };
            let sz = s.size(&me.cx).bytes();
            for (i, v) in vals.into_iter().enumerate() {
                let a = me.gep_in(me.cur, daddr, i as u64 * sz);
                me.store_scalar_in(me.cur, v, a, s)?;
            }
            Ok(true)
        };
        // 元素下标（u32），零扩展成指针宽度
        let index = |me: &mut Self, op: &Operand<'tcx>| -> C<ValueId> {
            let Repr::Scalar(ks) = me.repr(me.layout(me.operand_ty(op))) else { return Err(Uncovered::any()) };
            let kt = me.imm_ty(ks)?;
            let k = me.imm(op)?;
            let isz = me.cx.isize_ty();
            Ok(me.int_resize(k, kt, isz, false))
        };
        match name {
            "simd_extract" | "simd_extract_dyn" => {
                let (a, _, s, _) = self.simd_arg(&args[0].node, false)?;
                let k = index(self, &args[1].node)?;
                let at = self.gep_dyn(a, k, s.size(&self.cx).bytes(), GEP_INBOUNDS_NUW);
                let v = self.load_scalar(at, s)?;
                self.store(V::Imm(v), daddr, dl)?;
                Ok(true)
            }
            "simd_insert" | "simd_insert_dyn" => {
                let (a, n, s, _) = self.simd_arg(&args[0].node, false)?;
                let x = self.imm(&args[2].node)?;
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    vals.push(self.lane(a, s, i)?);
                }
                out(self, vals)?;
                let Some(d) = daddr else { return Ok(true) };
                let k = index(self, &args[1].node)?;
                let at = self.gep_dyn(d, k, s.size(&self.cx).bytes(), GEP_INBOUNDS_NUW);
                self.store_scalar_in(self.cur, x, at, s)?;
                Ok(true)
            }
            "simd_cast" | "simd_as" => {
                let (a, n, s, et) = self.simd_arg(&args[0].node, false)?;
                let (_, dt) = dl.ty.simd_size_and_type(tcx);
                let Repr::Scalar(ds) = self.repr(self.layout(dt)) else { return Err(Uncovered::any()) };
                let (st, tt) = (self.mem_ty(s)?, self.mem_ty(ds)?);
                let (fi, ti) = (et.is_floating_point(), dt.is_floating_point());
                let cx = self.cx;
                let bits = |t: IrTy| cx.ctx().bit_width(t).map_or(64, u64::from);
                let (sb, db) = (n * bits(st), n * bits(tt));
                let widen = if et.is_signed() { VecOp::SExt } else { VecOp::ZExt };
                let vector = match (sb, db) {
                    (64, 128) => self.vec_op(VecOp::LowHalf, n, s, st) && self.vec_op(widen, n, s, st) && self.vec_op(VecOp::Store, n, ds, tt),
                    (128, 64) => self.vec_op(VecOp::Load, n, s, st) && self.vec_op(VecOp::Trunc, n, ds, tt),
                    _ => false,
                };
                if !fi && !ti && vector {
                    let v = self.vload(a, n, s, st);
                    let r = if sb == 64 {
                        let mask: Vec<i128> = (0..n).map(i128::from).collect();
                        let lo = self.val(&ShuffleVectorOp { v1: v, v2: v, mask: self.cx.dense_array(32, &mask), res: self.vec_ty(n, st), ..Default::default() });
                        let res = self.vec_ty(n, tt);
                        if et.is_signed() {
                            self.val(&SExtOp { arg: lo, res, ..Default::default() })
                        } else {
                            self.val(&ZExtOp { arg: lo, res, ..Default::default() })
                        }
                    } else {
                        self.val(&TruncOp { arg: v, res: self.vec_ty(n, tt), ..Default::default() })
                    };
                    if let Some(d) = daddr {
                        if db == 128 {
                            self.vstore(r, d, n, ds);
                        } else {
                            self.push(&StoreOp { value: r, addr: d, ..Default::default() });
                        }
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let v = match (fi, ti) {
                        (false, false) => self.int_resize(x, st, tt, et.is_signed()),
                        (false, true) if et.is_signed() => self.val(&SIToFPOp { arg: x, res: tt, ..Default::default() }),
                        (false, true) => self.val(&UIToFPOp { arg: x, res: tt, ..Default::default() }),
                        (true, false) => self.float_to_int(x, st, tt, dt.is_signed()),
                        (true, true) if bits(st) < bits(tt) => self.val(&FPExtOp { arg: x, res: tt, ..Default::default() }),
                        (true, true) if bits(st) > bits(tt) => self.val(&FPTruncOp { arg: x, res: tt, ..Default::default() }),
                        (true, true) => x,
                    };
                    vals.push(v);
                }
                out(self, vals)
            }
            "simd_splat" => {
                let (n, et) = dl.ty.simd_size_and_type(tcx);
                let x = self.imm(&args[0].node)?;
                if let Repr::Scalar(s) = self.repr(self.layout(et))
                    && let Ok(t) = self.mem_ty(s)
                    && self.vec_op(VecOp::Splat, n, s, t)
                    && let Some(d) = daddr
                {
                    let w = self.neon_lanes(s);
                    let vt = self.vec_ty(w, t);
                    let p = self.val(&PoisonOp { res: vt, ..Default::default() });
                    let c = self.int_const(i64_, 0);
                    let v = self.val(&InsertElementOp { vector: p, value: x, position: c, res: vt, ..Default::default() });
                    let mask = vec![0; w as usize];
                    let sp = self.val(&ShuffleVectorOp { v1: v, v2: v, mask: self.cx.dense_array(32, &mask), res: vt, ..Default::default() });
                    let k = n.div_ceil(w) as usize;
                    self.vstores(&vec![sp; k], d, n, s);
                    return Ok(true);
                }
                out(self, vec![x; n as usize])
            }
            "simd_add" | "simd_sub" | "simd_mul" | "simd_div" | "simd_rem" | "simd_and" | "simd_or" | "simd_xor" | "simd_shl" | "simd_shr" | "simd_eq" | "simd_ne" | "simd_lt" | "simd_le" | "simd_gt" | "simd_ge" => {
                let (a, n, s, et) = self.simd_arg(&args[0].node, false)?;
                let (b, _, _, _) = self.simd_arg(&args[1].node, false)?;
                let t = self.mem_ty(s)?;
                let (signed, float) = (et.is_signed(), et.is_floating_point());
                // 比较：Ok 是整数谓词，Err 是浮点谓词
                let cmp_of: Option<Result<P, FCmpPredicate>> = match (name, float) {
                    ("simd_eq", false) => Some(Ok(P::Eq)),
                    ("simd_ne", false) => Some(Ok(P::Ne)),
                    ("simd_lt", false) => Some(Ok(if signed { P::Slt } else { P::Ult })),
                    ("simd_le", false) => Some(Ok(if signed { P::Sle } else { P::Ule })),
                    ("simd_gt", false) => Some(Ok(if signed { P::Sgt } else { P::Ugt })),
                    ("simd_ge", false) => Some(Ok(if signed { P::Sge } else { P::Uge })),
                    ("simd_eq", true) => Some(Err(FCmpPredicate::Oeq)),
                    ("simd_ne", true) => Some(Err(FCmpPredicate::Une)),
                    ("simd_lt", true) => Some(Err(FCmpPredicate::Olt)),
                    ("simd_le", true) => Some(Err(FCmpPredicate::Ole)),
                    ("simd_gt", true) => Some(Err(FCmpPredicate::Ogt)),
                    ("simd_ge", true) => Some(Err(FCmpPredicate::Oge)),
                    _ => None,
                };
                // 运算：整数的 Bin，或浮点的（fadd 0 / fsub 1 / fmul 2 / fdiv 3 / frem 4）
                let op: Option<Result<Bin, u8>> = match (name, float) {
                    ("simd_add", false) => Some(Ok(Bin::Add)),
                    ("simd_sub", false) => Some(Ok(Bin::Sub)),
                    ("simd_mul", false) => Some(Ok(Bin::Mul)),
                    ("simd_div", false) => Some(Ok(if signed { Bin::SDiv } else { Bin::UDiv })),
                    ("simd_rem", false) => Some(Ok(if signed { Bin::SRem } else { Bin::URem })),
                    ("simd_and", false) => Some(Ok(Bin::And)),
                    ("simd_or", false) => Some(Ok(Bin::Or)),
                    ("simd_xor", false) => Some(Ok(Bin::Xor)),
                    ("simd_shl", false) => Some(Ok(Bin::Shl)),
                    ("simd_shr", false) => Some(Ok(if signed { Bin::AShr } else { Bin::LShr })),
                    ("simd_add", true) => Some(Err(0)),
                    ("simd_sub", true) => Some(Err(1)),
                    ("simd_mul", true) => Some(Err(2)),
                    ("simd_div", true) => Some(Err(3)),
                    ("simd_rem", true) => Some(Err(4)),
                    _ if cmp_of.is_some() => None,
                    _ => return Err(Uncovered::any()),
                };
                // 移位量是向量：按"各道不同的变量"问
                let vop = match (cmp_of, op) {
                    (Some(Ok(_)), _) => Some(VecOp::ICmp),
                    (Some(Err(_)), _) => Some(VecOp::FCmp),
                    (None, Some(Ok(Bin::Add))) => Some(VecOp::Add),
                    (None, Some(Ok(Bin::Sub))) => Some(VecOp::Sub),
                    (None, Some(Ok(Bin::Mul))) => Some(VecOp::Mul),
                    (None, Some(Ok(Bin::And))) => Some(VecOp::And),
                    (None, Some(Ok(Bin::Or))) => Some(VecOp::Or),
                    (None, Some(Ok(Bin::Xor))) => Some(VecOp::Xor),
                    (None, Some(Ok(Bin::Shl))) => Some(VecOp::ShlVar),
                    (None, Some(Ok(Bin::LShr))) => Some(VecOp::LShrVar),
                    (None, Some(Ok(Bin::AShr))) => Some(VecOp::AShrVar),
                    (None, Some(Err(0))) => Some(VecOp::FAdd),
                    (None, Some(Err(1))) => Some(VecOp::FSub),
                    (None, Some(Err(2))) => Some(VecOp::FMul),
                    (None, Some(Err(3))) => Some(VecOp::FDiv),
                    _ => None,
                };
                let dscalar = match self.repr(self.layout(dl.ty.simd_size_and_type(tcx).1)) {
                    Repr::Scalar(ds) => Some(ds),
                    _ => None,
                };
                let same_width = cmp_of.is_none() || dscalar.is_some_and(|ds| ds.size(&self.cx) == s.size(&self.cx));
                let arith = |me: &mut Self, op: Result<Bin, u8>, x: ValueId, y: ValueId, res: IrTy| -> ValueId {
                    let (lhs, rhs) = (x, y);
                    match op {
                        Ok(k) => me.bin(k, x, y, res),
                        Err(0) => me.val(&FAddOp { lhs, rhs, res, ..Default::default() }),
                        Err(1) => me.val(&FSubOp { lhs, rhs, res, ..Default::default() }),
                        Err(2) => me.val(&FMulOp { lhs, rhs, res, ..Default::default() }),
                        Err(3) => me.val(&FDivOp { lhs, rhs, res, ..Default::default() }),
                        Err(_) => me.val(&FRemOp { lhs, rhs, res, ..Default::default() }),
                    }
                };
                let compare = |me: &mut Self, c: Result<P, FCmpPredicate>, x: ValueId, y: ValueId, res: IrTy| -> ValueId {
                    match c {
                        Ok(p) => me.val(&ICmpOp { lhs: x, rhs: y, predicate: p, res, ..Default::default() }),
                        Err(p) => me.val(&FCmpOp { lhs: x, rhs: y, predicate: p, res, ..Default::default() }),
                    }
                };
                if same_width && vop.is_some_and(|v| self.vec_op(v, n, s, t)) {
                    let w = self.neon_lanes(s);
                    let vt = self.vec_ty(w, t);
                    let (va, vb) = (self.vloads(a, n, s, t), self.vloads(b, n, s, t));
                    let mut segs = Vec::with_capacity(va.len());
                    let mut rs = s;
                    for (va, vb) in va.into_iter().zip(vb) {
                        segs.push(match (cmp_of, dscalar) {
                            (Some(c), Some(ds)) => {
                                rs = ds;
                                let dt = self.mem_ty(ds)?;
                                let c = compare(self, c, va, vb, self.vec_ty(w, i1));
                                self.val(&SExtOp { arg: c, res: self.vec_ty(w, dt), ..Default::default() })
                            }
                            _ => arith(self, op.ok_or_else(Uncovered::any)?, va, vb, vt),
                        });
                    }
                    if let Some(d) = daddr {
                        self.vstores(&segs, d, n, rs);
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let y = self.lane(b, s, i)?;
                    let v = match cmp_of {
                        Some(c) => {
                            let (_, dt) = dl.ty.simd_size_and_type(tcx);
                            let Repr::Scalar(ds) = self.repr(self.layout(dt)) else { return Err(Uncovered::any()) };
                            let dt = self.mem_ty(ds)?;
                            let c = compare(self, c, x, y, i1);
                            self.val(&SExtOp { arg: c, res: dt, ..Default::default() })
                        }
                        None => arith(self, op.ok_or_else(Uncovered::any)?, x, y, t),
                    };
                    vals.push(v);
                }
                out(self, vals)
            }
            "simd_neg" | "simd_fabs" | "simd_fsqrt" => {
                let (a, n, s, et) = self.simd_arg(&args[0].node, false)?;
                let t = self.mem_ty(s)?;
                let float = et.is_floating_point();
                if name == "simd_neg" && self.vec_op(if float { VecOp::FNeg } else { VecOp::Sub }, n, s, t) {
                    let vt = self.vec_ty(self.neon_lanes(s), t);
                    let mut segs = self.vloads(a, n, s, t);
                    for x in &mut segs {
                        *x = if float {
                            self.val(&FNegOp { operand: *x, res: vt, ..Default::default() })
                        } else {
                            let z = self.val(&ZeroOp { res: vt, ..Default::default() });
                            self.bin(Bin::Sub, z, *x, vt)
                        };
                    }
                    if let Some(d) = daddr {
                        self.vstores(&segs, d, n, s);
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    vals.push(match (name, float) {
                        ("simd_neg", true) => self.val(&FNegOp { operand: x, res: t, ..Default::default() }),
                        ("simd_neg", false) => {
                            let z = self.int_const(t, 0);
                            self.bin(Bin::Sub, z, x, t)
                        }
                        ("simd_fabs", true) => self.val(&FAbsOp { in_: x, res: t, ..Default::default() }),
                        ("simd_fsqrt", true) => self.val(&SqrtOp { in_: x, res: t, ..Default::default() }),
                        _ => return Err(Uncovered::any()),
                    });
                }
                out(self, vals)
            }
            "simd_select" => {
                let (m, n, ms, _) = self.simd_arg(&args[0].node, true)?;
                let (a, _, s, _) = self.simd_arg(&args[1].node, false)?;
                let (b, _, _, _) = self.simd_arg(&args[2].node, false)?;
                let mt = self.mem_ty(ms)?;
                let t = self.mem_ty(s)?;
                if self.vec_op(VecOp::ICmp, n, ms, mt) && self.vec_op(VecOp::Select, n, s, t) && ms.size(&self.cx) == s.size(&self.cx) {
                    let w = self.neon_lanes(s);
                    let (mvt, vt) = (self.vec_ty(w, mt), self.vec_ty(w, t));
                    let k = self.vloads(m, n, ms, mt);
                    let x = self.vloads(a, n, s, t);
                    let y = self.vloads(b, n, s, t);
                    let z = self.val(&ZeroOp { res: mvt, ..Default::default() });
                    let mut segs = Vec::with_capacity(k.len());
                    for ((k, x), y) in k.into_iter().zip(x).zip(y) {
                        let c = self.val(&ICmpOp { lhs: k, rhs: z, predicate: P::Ne, res: self.vec_ty(w, i1), ..Default::default() });
                        segs.push(self.select(c, x, y, vt));
                    }
                    if let Some(d) = daddr {
                        self.vstores(&segs, d, n, s);
                    }
                    return Ok(true);
                }
                let zero = self.int_const(mt, 0);
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let k = self.lane(m, ms, i)?;
                    let x = self.lane(a, s, i)?;
                    let y = self.lane(b, s, i)?;
                    let c = self.icmp(P::Ne, k, zero);
                    vals.push(self.select(c, x, y, t));
                }
                out(self, vals)
            }
            "simd_bitmask" => {
                let (a, n, s, _) = self.simd_arg(&args[0].node, true)?;
                let t = self.mem_ty(s)?;
                let Repr::Scalar(ds) = self.repr(dl) else { return Err(Uncovered::any()) };
                let dt = self.mem_ty(ds)?;
                if self.vec_op(VecOp::MaskBits, n, s, t) && self.vec_op(VecOp::Load, n, s, t) && let Some(dw) = self.cx.int_width(dt) {
                    // 各道的符号位：`icmp slt v, 0` 再 `bitcast <w x i1>` 成 `i<w>`（同 LLVM 的 movmsk 形式）；64 位向量读进来
                    // 高半是 0，多出的位也是 0
                    let w = self.neon_lanes(s);
                    let segs = self.vloads(a, n, s, t);
                    let z = self.val(&ZeroOp { res: self.vec_ty(w, t), ..Default::default() });
                    let mt = self.cx.int(w as u32);
                    // 分段的：第 i 段的掩码左移 i·w 位拼起来
                    let mut acc: Option<ValueId> = None;
                    for (i, v) in segs.into_iter().enumerate() {
                        let c = self.val(&ICmpOp { lhs: v, rhs: z, predicate: P::Slt, res: self.vec_ty(w, i1), ..Default::default() });
                        let m = self.val(&BitcastOp { arg: c, res: mt, ..Default::default() });
                        let m = if u64::from(dw) == w { m } else { self.int_resize(m, mt, dt, false) };
                        acc = Some(match acc {
                            None => m,
                            Some(lo) => {
                                let k = self.int_const(dt, i128::from(i as u64 * w));
                                let hi = self.bin(Bin::Shl, m, k, dt);
                                self.bin(Bin::Or, lo, hi, dt)
                            }
                        });
                    }
                    self.store(V::Imm(acc.ok_or_else(Uncovered::any)?), daddr, dl)?;
                    return Ok(true);
                }
                let zero = self.int_const(t, 0);
                let mut acc = self.int_const(dt, 0);
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let c = self.icmp(P::Slt, x, zero);
                    let b = self.val(&ZExtOp { arg: c, res: dt, ..Default::default() });
                    let k = self.int_const(dt, i128::from(i as u32));
                    let b = self.bin(Bin::Shl, b, k, dt);
                    acc = self.bin(Bin::Or, acc, b, dt);
                }
                self.store(V::Imm(acc), daddr, dl)?;
                Ok(true)
            }
            "simd_reduce_and" | "simd_reduce_or" | "simd_reduce_xor" | "simd_reduce_add_ordered" | "simd_reduce_add_unordered" => {
                let (a, n, s, _) = self.simd_arg(&args[0].node, true)?;
                let t = self.mem_ty(s)?;
                let op = match name {
                    "simd_reduce_and" => Bin::And,
                    "simd_reduce_or" => Bin::Or,
                    "simd_reduce_xor" => Bin::Xor,
                    _ => Bin::Add,
                };
                let ordered = name == "simd_reduce_add_ordered";
                let mut acc = if ordered { self.imm(&args[1].node)? } else { self.lane(a, s, 0)? };
                for i in u64::from(!ordered)..n {
                    let x = self.lane(a, s, i)?;
                    acc = self.bin(op, acc, x, t);
                }
                self.store(V::Imm(acc), daddr, dl)?;
                Ok(true)
            }
            "simd_reduce_max" | "simd_reduce_min" | "simd_reduce_mul_ordered" | "simd_reduce_mul_unordered" => {
                let (a, n, s, et) = self.simd_arg(&args[0].node, false)?;
                let t = self.mem_ty(s)?;
                let fl = et.is_floating_point();
                let mul = name.starts_with("simd_reduce_mul");
                let max = name == "simd_reduce_max";
                // 0 mul、1 maxnum、2 minnum、3 smax、4 smin、5 umax、6 umin
                let kind = match (mul, fl, et.is_signed(), max) {
                    (true, ..) => 0,
                    (false, true, _, true) => 1,
                    (false, true, _, false) => 2,
                    (false, false, true, true) => 3,
                    (false, false, true, false) => 4,
                    (false, false, false, true) => 5,
                    (false, false, false, false) => 6,
                };
                let red = match kind {
                    0 => ReduceKind::Mul,
                    3 => ReduceKind::SMax,
                    4 => ReduceKind::SMin,
                    5 => ReduceKind::UMax,
                    _ => ReduceKind::UMin,
                };
                if !fl && self.vec_op(VecOp::Reduce(red), n, s, t) && n == self.neon_lanes(s) {
                    let v = self.vload(a, n, s, t);
                    let r = match kind {
                        0 => self.val(&VectorReduceMulOp { in_: v, res: t, ..Default::default() }),
                        3 => self.val(&VectorReduceSMaxOp { in_: v, res: t, ..Default::default() }),
                        4 => self.val(&VectorReduceSMinOp { in_: v, res: t, ..Default::default() }),
                        5 => self.val(&VectorReduceUMaxOp { in_: v, res: t, ..Default::default() }),
                        _ => self.val(&VectorReduceUMinOp { in_: v, res: t, ..Default::default() }),
                    };
                    self.store(V::Imm(r), daddr, dl)?;
                    return Ok(true);
                }
                let ordered = name == "simd_reduce_mul_ordered";
                let mut acc = if ordered { self.imm(&args[1].node)? } else { self.lane(a, s, 0)? };
                for i in u64::from(!ordered)..n {
                    let x = self.lane(a, s, i)?;
                    let (lhs, rhs, res) = (acc, x, t);
                    acc = match (kind, fl) {
                        (0, true) => self.val(&FMulOp { lhs, rhs, res, ..Default::default() }),
                        (0, false) => self.bin(Bin::Mul, acc, x, res),
                        (1, _) => self.val(&MaxNumOp { a: acc, b: x, res, ..Default::default() }),
                        (2, _) => self.val(&MinNumOp { a: acc, b: x, res, ..Default::default() }),
                        (3, _) => self.val(&SMaxOp { a: acc, b: x, res, ..Default::default() }),
                        (4, _) => self.val(&SMinOp { a: acc, b: x, res, ..Default::default() }),
                        (5, _) => self.val(&UMaxOp { a: acc, b: x, res, ..Default::default() }),
                        _ => self.val(&UMinOp { a: acc, b: x, res, ..Default::default() }),
                    };
                }
                self.store(V::Imm(acc), daddr, dl)?;
                Ok(true)
            }
            "simd_shuffle" => {
                // 浮点道（`__m128` 拼 `__m256` 的 `_mm256_set_m128` 等）：只走常量下标、逐道直接取
                if self.simd_arg(&args[0].node, true).is_err() {
                    let (a, n, s, _) = self.simd_arg(&args[0].node, false)?;
                    let (b, _, _, _) = self.simd_arg(&args[1].node, false)?;
                    let idx = self.const_u32s(&args[2].node).ok_or_else(Uncovered::any)?;
                    let mut vals = Vec::with_capacity(idx.len());
                    for k in idx.into_iter().map(u64::from) {
                        vals.push(if k < n { self.lane(a, s, k)? } else { self.lane(b, s, k - n)? });
                    }
                    return out(self, vals);
                }
                let (a, n, s, _) = self.simd_arg(&args[0].node, true)?;
                let (b, _, _, _) = self.simd_arg(&args[1].node, true)?;
                let t = self.mem_ty(s)?;
                let (m, _) = dl.ty.simd_size_and_type(tcx);
                if n.max(m) <= self.neon_lanes(s).max(1) && self.vec_op(VecOp::Shuffle, n, s, t) && self.vec_op(VecOp::Shuffle, m, s, t) && let Some(idx) = self.const_u32s(&args[2].node) {
                    let w = self.neon_lanes(s);
                    let va = self.vload(a, n, s, t);
                    let vb = self.vload(b, n, s, t);
                    let mut mask: Vec<i128> = idx.iter().map(|&k| u64::from(k)).map(|k| if k < n { k } else { w + k - n }).map(i128::from).collect();
                    let filled = mask.len() as u64;
                    mask.extend((filled..w).map(i128::from));
                    let r = self.val(&ShuffleVectorOp { v1: va, v2: vb, mask: self.cx.dense_array(32, &mask), res: self.vec_ty(w, t), ..Default::default() });
                    if let Some(d) = daddr {
                        self.vstore(r, d, m, s);
                    }
                    return Ok(true);
                }
                // 下标是编译期常量（`_mm256_set_m128` 这类 128 → 256 位的拼接）：逐道直接取 a / b 的那一道
                if let Some(idx) = self.const_u32s(&args[2].node) {
                    let mut vals = Vec::with_capacity(idx.len());
                    for k in idx.into_iter().map(u64::from) {
                        vals.push(if k < n { self.lane(a, s, k)? } else { self.lane(b, s, k - n)? });
                    }
                    return out(self, vals);
                }
                let V::Mem(idx) = self.operand(&args[2].node)? else { return Err(Uncovered::any()) };
                let isz = self.cx.isize_ty();
                let sz = s.size(&self.cx).bytes();
                let nn = self.int_const(isz, i128::from(n));
                let mut vals = Vec::with_capacity(m as usize);
                for i in 0..m {
                    let ka = self.gep_in(self.cur, idx, 4 * i);
                    let k = self.val(&LoadOp { addr: ka, res: mliruno::context::Ty::I32, ..Default::default() });
                    let k = self.int_resize(k, IrTy::I32, isz, false);
                    let c = self.icmp(P::Ult, k, nn);
                    let base = self.select(c, a, b, self.cx.ptr());
                    let k2 = self.bin(Bin::Sub, k, nn, isz);
                    let off = self.select(c, k, k2, isz);
                    let at = self.gep_dyn(base, off, sz, GEP_INBOUNDS_NUW);
                    vals.push(self.load_scalar(at, s)?);
                }
                out(self, vals)
            }
            "simd_reduce_all" | "simd_reduce_any" => {
                let (a, n, s, _) = self.simd_arg(&args[0].node, true)?;
                let t = self.mem_ty(s)?;
                let zero = self.int_const(t, 0);
                let all = name == "simd_reduce_all";
                let mut acc = self.val(&ConstantOp { value: self.cx.bool_attr(all), res: i1, ..Default::default() });
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let c = self.icmp(P::Ne, x, zero);
                    acc = self.bin(if all { Bin::And } else { Bin::Or }, acc, c, i1);
                }
                self.store(V::Imm(acc), daddr, dl)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// memcmp(a, b, n) → i32（同 function.rs 里 raw_eq / compare_bytes 的调用：不展开成 invoke）
    fn memcmp(&mut self, a: ValueId, b: ValueId, n: ValueId) -> ValueId {
        let tys = [self.cx.ptr(), self.cx.ptr(), self.cx.isize_ty()];
        self.declare("memcmp", &tys, Some(IrTy::I32));
        let c = CallOp { callee_operands: vec![a, b, n], callee: Some(self.cx.sym_attr("memcmp")), op_bundle_sizes: self.cx.dense_array(32, &[]), result: vec![mliruno::context::Ty::I32], ..Default::default() };
        self.val(&c)
    }

    /// 同 function.rs 的 `volatile_load`
    fn volatile_load(&mut self, addr: ValueId, s: Scalar) -> C<ValueId> {
        let mt = self.mem_ty(s)?;
        let v = self.val(&LoadOp { addr, volatile_: true, res: mt, ..Default::default() });
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.val(&TruncOp { arg: v, res: mliruno::context::Ty::I1, ..Default::default() }))
        } else {
            Ok(v)
        }
    }

    /// 同 function.rs 的 `volatile_store`
    fn volatile_store(&mut self, v: ValueId, addr: ValueId, s: Scalar) -> C<()> {
        self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) { self.val(&ZExtOp { arg: v, res: mliruno::context::Ty::I8, ..Default::default() }) } else { v };
        self.push(&StoreOp { value: v, addr, volatile_: true, ..Default::default() });
        Ok(())
    }

    /// 同 function.rs 的 `untuple`：元组值拆成各字段的值（rust-call 的实参）
    fn untuple(&mut self, v: V, l: TyAndLayout<'tcx>) -> C<Vec<(V, TyAndLayout<'tcx>)>> {
        let n = l.fields.count();
        if l.is_zst() {
            return Ok((0..n).map(|j| (V::Zst, l.field(&self.cx, j))).collect());
        }
        let addr = match v {
            V::Mem(a) => a,
            other => {
                let t = self.alloca_of(IrTy::I8, l.size.bytes(), l.align.bytes());
                self.store(other, Some(t), l)?;
                t
            }
        };
        let mut out = Vec::with_capacity(n);
        for j in 0..n {
            let fl = l.field(&self.cx, j);
            let at = self.gep_in(self.cur, addr, l.fields.offset(j).bytes());
            out.push((self.load(Some(at), fl)?, fl));
        }
        Ok(out)
    }

    /// 同 function.rs 的 `repeat`：`[x; N]` 写到 `addr`（字节元素用 memset，元素少的逐个写，否则一个循环）
    fn repeat(&mut self, addr: Option<ValueId>, l: TyAndLayout<'tcx>, op: &Operand<'tcx>, count: ty::Const<'tcx>) -> C<()> {
        let Some(addr) = addr else { return Ok(()) };
        let n = count.try_to_target_usize(self.cx.tcx).ok_or_else(Uncovered::any)?;
        let ty::Array(e, _) = l.ty.kind() else { return Err(Uncovered::any()) };
        let el = self.layout(*e);
        if n == 0 || el.is_zst() {
            return Ok(());
        }
        let v = self.operand(op)?;
        let isz = self.cx.isize_ty();
        let esz = el.size.bytes();
        if let (V::Imm(x), Repr::Scalar(s), 1) = (v, self.repr(el), esz) {
            let t = self.imm_ty(s)?;
            let b = if t == IrTy::I1 { self.val(&ZExtOp { arg: x, res: mliruno::context::Ty::I8, ..Default::default() }) } else { x };
            let k = self.int_const(isz, i128::from(n));
            self.memset_n(addr, b, k);
            return Ok(());
        }
        if n <= 8 {
            for i in 0..n {
                let a = self.gep_in(self.cur, addr, i * esz);
                self.store(v, Some(a), el)?;
            }
            return Ok(());
        }
        // 循环：head(i) → body → head(i + 1)，出口 done（三个块依次紧接当前块）
        let zero = self.int_const(isz, 0);
        let end = self.int_const(isz, i128::from(n));
        let one = self.int_const(isz, 1);
        let start = self.cur;
        let head = self.split();
        self.cur = head;
        let body = self.split();
        self.cur = body;
        let done = self.split();
        self.cur = start;
        let h_ty = isz;
        let i = self.part.cfg.block_mut(head).insert_arg(0, h_ty, None);
        self.push(&BrOp { dest: head, dest_operands: vec![zero], ..Default::default() });
        self.cur = head;
        let c = self.icmp(ICmpPredicate::Ult, i, end);
        self.push(&CondBrOp { condition: c, true_dest: body, false_dest: done, ..Default::default() });
        self.cur = body;
        let a = self.gep_dyn(addr, i, esz, GEP_INBOUNDS_NUW);
        self.store(v, Some(a), el)?;
        let i1 = self.bin(Bin::Add, i, one, isz);
        self.push(&BrOp { dest: head, dest_operands: vec![i1], ..Default::default() });
        self.cur = done;
        Ok(())
    }

    fn br(&mut self, bb: BasicBlock) {
        let dest = self.blocks[bb.as_usize()];
        self.push(&BrOp { dest, ..Default::default() });
    }

    /// 同 function.rs 的 `ret`（外部调用约定的短向量除外：那种函数整个没覆盖）
    fn ret(&mut self) -> C<()> {
        let l = self.layout(self.local_ty(mir::RETURN_PLACE));
        match self.repr(l) {
            Repr::Mem if self.foreign && self.c_vec(l) => {
                let addr = self.locals[0].expect("返回值有地址");
                let vt = self.c_vec_ty(l)?;
                let v = self.val(&LoadOp { addr, res: vt, ..Default::default() });
                self.push(&ReturnOp { arg: vec![v], ..Default::default() });
            }
            Repr::Zst | Repr::Mem => {
                self.push(&ReturnOp::default());
            }
            Repr::Scalar(s) => {
                let addr = self.locals[0].expect("返回值有地址");
                let v = self.load_scalar(addr, s)?;
                self.push(&ReturnOp { arg: vec![v], ..Default::default() });
            }
            Repr::Pair(a, b, _) => {
                let addr = self.locals[0];
                let V::Pair(x, y) = self.load(addr, l)? else { return Err(Uncovered::any()) };
                let st = self.cx.pair(self.imm_ty(a)?, self.imm_ty(b)?);
                let u = self.val(&UndefOp { res: st, ..Default::default() });
                let u = self.val(&InsertValueOp { container: u, value: x, position: self.cx.dense_array(64, &[0]), res: st, ..Default::default() });
                let u = self.val(&InsertValueOp { container: u, value: y, position: self.cx.dense_array(64, &[1]), res: st, ..Default::default() });
                self.push(&ReturnOp { arg: vec![u], ..Default::default() });
            }
        }
        Ok(())
    }

    /// 落地块得到的异常：（异常对象指针, 选择子）（同 function.rs 的 `EH_TY`）
    fn eh_ty(&self) -> IrTy {
        self.cx.pair(self.cx.ptr(), IrTy::I32)
    }

    /// 同 function.rs 的 `weights`：两个去向冷热不同时的分支权重
    fn weights(&self, true_cold: bool, false_cold: bool) -> Option<Attr> {
        (true_cold != false_cold).then(|| self.cx.dense_array(32, if true_cold { &[1, 2000] } else { &[2000, 1] }))
    }
}
