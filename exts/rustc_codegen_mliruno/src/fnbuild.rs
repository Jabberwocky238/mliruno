//! MIR → llvm 方言：按函数直接建 op（R39）。op 一律用 `llvm::XxxOp { .. }.state()` 建在这个函数自己的部分
//! （从模块派生的 SsaCfg，见 [`Built`]）里，值是 [`ValueId`]、类型是 [`Type`]；函数间可并行。
//! 注释里的"同 function.rs 的 …"指 R39 之前拼文本的旧实现（已删），产物与它逐字节相同。

use rustc_abi::{BackendRepr, FieldIdx, Primitive, Scalar, Size, TagEncoding, VariantIdx, Variants};
use rustc_middle::mir::interpret::Scalar as ConstScalar;
use rustc_middle::mir::{self, BasicBlock, BinOp, Body, Local, Operand, Place, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::layout::{HasTypingEnv, LayoutOf, TyAndLayout};
use rustc_middle::ty::{self, Instance, Ty, TypeFoldable};

use mliruno::pass::{ReduceKind, VecOp};
use mliruno::context::{ApFloat, ApInt, Attribute, FloatKind, BlockId, Const, NamedAttr, Op as _, OpId, OperationState, RegionId, Scalar as ConstVal, Str, Type, ValueId};
use mliruno::format::dialects::llvm::{
    AShrOp, AddOp, AddressOfOp, AllocaOp, BitcastOp, FAddOp, FCmpOp, FCmpPredicate, FDivOp, FMulOp, FNegOp, FPExtOp, FPToSIOp, FPToUIOp, FPTruncOp,
    FRemOp, FSubOp, PtrToIntOp, SIToFPOp, SelectOp, ThreadlocalAddressOp, UIToFPOp, BitReverseOp, ByteSwapOp, CountLeadingZerosOp,
    CountTrailingZerosOp, CtPopOp, FshlOp, FshrOp, SAddSat, SSubSat, Trap, UAddSat, USubSat, AtomicCmpXchgOp, AtomicRMWOp, FenceOp, CallIntrinsicOp, InlineAsmOp, ExtractElementOp, FAbsOp, InsertElementOp, MaxNumOp,
    MinNumOp, SMaxOp, SMinOp, ShuffleVectorOp, SqrtOp, UMaxOp, UMinOp, VectorReduceMulOp, VectorReduceSMaxOp, VectorReduceSMinOp,
    VectorReduceUMaxOp, VectorReduceUMinOp, AndOp, BrOp, CallOp, CondBrOp, ConstantOp, ExtractValueOp, ICmpOp, ICmpPredicate, InsertValueOp, IntToPtrOp, InvokeOp, LLVMFuncOp,
    LShrOp, LandingpadOp, LifetimeEndOp, PoisonOp, ResumeOp,
    LifetimeStartOp, LoadOp, MemcpyOp, MemmoveOp, MemsetOp, MulOp, OrOp, ReturnOp, SDivOp, SExtOp, SRemOp, ShlOp, StoreOp, SubOp, SwitchOp, TruncOp, UDivOp, URemOp, UndefOp,
    UnreachableOp, XOrOp, ZExtOp, ZeroOp,
};
use mliruno::format::{At, SsaCfg};

use crate::build;
use crate::cx::Cx;
use crate::function::{AsmArch, Reg, cold_blocks, foreign_abi, is_empty_template, unsize_pointees};

/// 不支持的构造：源码位置与说明（报给 rustc 的诊断）
pub(crate) struct Unsupported(pub(crate) rustc_span::Span, pub(crate) String);
use crate::build::Built;
use crate::globals::{FnDecl, Target, Unit, sym_attr};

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
    args: Vec<Option<NamedAttr<'static>>>,
    /// 返回值的属性，写成 `res_attrs`
    ret: Option<Attribute<'static>>,
}

impl NarrowExts {
    /// 第 `i` 个参数的
    fn arg(&self, i: usize) -> Option<NamedAttr<'static>> {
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
    cx: Cx<'tcx>,
    instance: Instance<'tcx>,
    mir: &'tcx Body<'tcx>,
    /// 本函数的局部 Unit（函数声明记在这里；没覆盖时连同它一起丢掉）
    unit: &'u mut Unit<'tcx, 's>,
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
pub(crate) fn translate<'s, 'tcx>(cx: Cx<'tcx>, part: Built<'s>, instance: Instance<'tcx>, unit: &mut Unit<'tcx, 's>, symbol: &str, internal: bool, unwind: bool) -> Result<Built<'s>, Unsupported> {
    let mir = cx.tcx.instance_mir(instance.def);
    let foreign = foreign_abi(cx, instance.ty(cx.tcx, cx.typing_env()));
    // 单态化后按常量分支走不到的块不翻译（其中可能调用没被收集的单态项），只留 `unreachable`
    let reachable = mir::traversal::mono_reachable_as_bitset(mir, cx.tcx, instance);
    let ssa = part.ssa;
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
        Ok(()) => Ok(Built { ssa: b.ssa }),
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

    fn imm_ty(&self, s: Scalar) -> C<Type<'static>> {
        self.cx.imm_ty(s).ok_or_else(Uncovered::any)
    }

    fn mem_ty(&self, s: Scalar) -> C<Type<'static>> {
        self.cx.mem_ty(s).ok_or_else(Uncovered::any)
    }

    fn operand_ty(&self, op: &Operand<'tcx>) -> Ty<'tcx> {
        self.mono(op.ty(self.mir, self.cx.tcx))
    }

    // ---------- 建 op ----------

    /// 在当前块末尾建一个 op，返回它的第一个结果
    /// `dialect` / `name` 是 `XxxOp::DIALECT` / `XxxOp::NAME`（宏给的 `NAME` 不带方言前缀，完整名字是 `方言.短名`）
    fn push(&mut self, dialect: &'static str, name: &'static str, state: OperationState<'s>) -> Option<ValueId> {
        self.push_in(self.cur, dialect, name, state)
    }

    fn push_in(&mut self, block: BlockId, dialect: &'static str, name: &'static str, state: OperationState<'s>) -> Option<ValueId> {
        let op = self.ssa.create(format!("{dialect}.{name}"), state);
        self.ssa.op_mut(op).insert(At::End(block));
        self.ssa.op(op).results().first().copied()
    }

    /// 有结果的 op
    fn val(&mut self, dialect: &'static str, name: &'static str, state: OperationState<'s>) -> ValueId {
        self.push(dialect, name, state).expect("op 有结果")
    }

    fn int_const_in(&mut self, block: BlockId, ty: &Type<'static>, v: i128) -> ValueId {
        let width = match ty {
            Type::Integer { width, .. } => *width,
            _ => unreachable!("整数常量的类型是整数"),
        };
        let c = ConstantOp { value: build::int_attr(v, width), res: self.ssa.interners().legacy_ty(&ty), ..Default::default() };
        self.push_in(block, ConstantOp::DIALECT, ConstantOp::NAME, c.state(self.ssa.interners())).expect("常量有结果")
    }

    /// 浮点类型 `ty`、位型为 `bits`（`width` 位）的常量属性，写成十六进制位型（解析器读十六进制浮点时也是这个形状）。
    /// 只给 ApFloat 装不下的宽浮点（f128）用；mlircontext 给出 128 位位型的构造后换掉
    fn float_bits_attr(bits: u128, width: u64, ty: &Type<'static>) -> Attribute<'static> {
        let _ = width;
        Attribute::float_bits(bits, ty.clone()).expect("浮点类型的位型")
    }

    /// 同 function.rs 的 `int_const`
    fn int_const(&mut self, ty: &Type<'static>, v: i128) -> ValueId {
        self.int_const_in(self.cur, ty, v)
    }

    /// 同 function.rs 的 `alloca_of`：在入口块分配 `count` 个 `elem`
    fn alloca_of(&mut self, elem: Type<'static>, count: u64, align: u64) -> ValueId {
        let isz = self.cx.isize_ty();
        let n = self.int_const_in(self.entry, &isz, i128::from(count));
        let a = AllocaOp { array_size: n, alignment: Some(build::int_attr(i128::from(align), 64)), elem_type: Attribute::Type(elem), res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() };
        self.push_in(self.entry, AllocaOp::DIALECT, AllocaOp::NAME, a.state(self.ssa.interners())).expect("alloca 有结果")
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
            res: self.ssa.interners().legacy_ty(&build::ptr()),
            ..Default::default()
        };
        self.push_in(block, mliruno::format::dialects::llvm::GEPOp::DIALECT, mliruno::format::dialects::llvm::GEPOp::NAME, g.state(self.ssa.interners())).expect("gep 有结果")
    }

    /// 同 function.rs 的 `store_scalar_to`
    fn store_scalar_in(&mut self, block: BlockId, v: ValueId, addr: ValueId, s: Scalar) -> C<()> {
        // 同 `mem_ty`：x87 浮点没有类型（不覆盖）
        self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) {
            self.push_in(block, ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: v, res: mliruno::context::Ty::I8, ..Default::default() }.state(self.ssa.interners())).expect("zext 有结果")
        } else {
            v
        };
        self.push_in(block, StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: v, addr, ..Default::default() }.state(self.ssa.interners()));
        Ok(())
    }

    /// 同 function.rs 的 `load_scalar`
    fn load_scalar(&mut self, addr: ValueId, s: Scalar) -> C<ValueId> {
        let mt = self.mem_ty(s)?;
        let v = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr, res: self.ssa.interners().legacy_ty(&mt), ..Default::default() }.state(self.ssa.interners()));
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: v, res: mliruno::context::Ty::I1, ..Default::default() }.state(self.ssa.interners())))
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
                        let k = self.int_const(&isz, i128::from(off));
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
                Ok(self.int_const(&isz, i128::from(n)))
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
            raw_constant_indices: build::dense_array(32, &[i128::from(i32::MIN)]),
            elem_type: Attribute::Type(build::bytes(esz as usize)),
            no_wrap_flags: Some(build::int_attr(flags, 32)),
            res: self.ssa.interners().legacy_ty(&build::ptr()),
            ..Default::default()
        };
        self.val(mliruno::format::dialects::llvm::GEPOp::DIALECT, mliruno::format::dialects::llvm::GEPOp::NAME, g.state(self.ssa.interners()))
    }

    /// 同 function.rs 的 `memcpy`
    fn memcpy(&mut self, dst: ValueId, src: ValueId, size: u64) {
        if size == 0 {
            return;
        }
        let isz = self.cx.isize_ty();
        let n = self.int_const(&isz, i128::from(size));
        self.memcpy_n(dst, src, n);
    }

    /// 同 function.rs 的 `memcpy_n`：拷贝 `n`（指针宽度的整数值）个字节
    fn memcpy_n(&mut self, dst: ValueId, src: ValueId, n: ValueId) {
        let m = MemcpyOp { dst, src, len: n, is_volatile: Attribute::Bool(false), ..Default::default() };
        self.push(MemcpyOp::DIALECT, MemcpyOp::NAME, m.state(self.ssa.interners()));
    }

    /// `n`（指针宽度的整数值）个字节写成字节 `v`（i8）：llvm.memset 内建（同 rustc 的 LLVM 后端；常量长度的小块由选指令就地展开）
    fn memset_n(&mut self, dst: ValueId, v: ValueId, n: ValueId) {
        let m = MemsetOp { dst, val: v, len: n, is_volatile: Attribute::Bool(false), ..Default::default() };
        self.push(MemsetOp::DIALECT, MemsetOp::NAME, m.state(self.ssa.interners()));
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

    /// 形参类型不是引用、布局却是单个安全指针时（只抓一个引用的闭包、包着引用的新类型、Box），
    /// 照 rustc 的 adjust_for_rust_scalar 从 `pointee_info_at(偏移 0)` 给属性：冻结的共享引用 noalias + readonly，Unpin 的可变引用
    /// 与 Unpin、全局分配器的 Box noalias；nonnull / noundef / align；两种引用另给 dereferenceable（Box 可能在调用中途释放，不给）。
    /// 原来只有形参类型本身是引用（[`Self::ref_attrs`]）才给：hashbrown reserve_rehash 的 hasher 闭包只抓 &RandomState、按值传成
    /// 一个指针，没有属性，环里经它读的哈希种子证不出不被表的写改到，每圈重读（kern::map 的 reserve_rehash 47M 对 LLVM 31M）
    fn pointee_attrs(&self, l: TyAndLayout<'tcx>) -> Option<Vec<NamedAttr<'static>>> {
        use rustc_abi::PointerKind;
        let p = l.pointee_info_at(&self.cx, Size::ZERO)?;
        let kind = p.safe?;
        // 可空（Option<&T> / Option<Box<T>> 这类以 null 为空位的）：pointee_info_at 照样给出被指向者（同 rustc），但值域含 0，
        // rustc 的 adjust_for_rust_scalar 不给 nonnull、dereferenceable 降成 dereferenceable_or_null。原来一律给 nonnull +
        // dereferenceable：std 的 thread_local lazy::Storage::get_or_init_slow 收 Option<&mut Option<T>>，None 被当成可读、
        // 读被提前到判空之前（统筹第十五轮 PTRATTR 全 feature 段错误，RandomState::new 的 KEYS）
        let BackendRepr::Scalar(sc) = l.backend_repr else { return None };
        let nullable = sc.valid_range(&self.cx).contains(0);
        let flag = |name: &'static str| NamedAttr { name: Str::from(name), value: None };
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
        d.push(NamedAttr { name: Str::from("llvm.align"), value: Some(build::int_attr(i128::from(p.align.bytes()), 64)) });
        if !nullable && p.size.bytes() > 0 && matches!(kind, PointerKind::SharedRef { frozen: true } | PointerKind::MutableRef { unpin: true }) {
            d.push(NamedAttr { name: Str::from("llvm.dereferenceable"), value: Some(build::int_attr(i128::from(p.size.bytes()), 64)) });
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
            Some(NamedAttr { name: Str::from(name), value: None })
        };
        Ok(NarrowExts { args: abi.args.iter().map(ext).collect(), ret: ext(&abi.ret).map(|a| Attribute::Array(vec![Attribute::Dict(vec![a])])) })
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
            Repr::Mem if self.foreign && self.c_vec(ret) => Some(self.c_vec_ty(ret)?),
            Repr::Mem => {
                params.push((build::ptr(), Some(vec![NamedAttr { name: Str::from("llvm.sret"), value: Some(Attribute::Type(build::bytes(ret.size.bytes() as usize))) }])));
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
                        Repr::Mem => params.push((build::ptr(), None)),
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
                        let flag = |name: &'static str| NamedAttr { name: Str::from(name), value: None };
                        vec![
                            flag("llvm.noalias"),
                            flag("llvm.nonnull"),
                            flag("llvm.noundef"),
                            NamedAttr { name: Str::from("llvm.align"), value: Some(build::int_attr(i128::from(l.align.bytes()), 64)) },
                            NamedAttr { name: Str::from("llvm.dereferenceable"), value: Some(build::int_attr(i128::from(l.size.bytes()), 64)) },
                        ]
                    });
                    any_attrs |= d.is_some();
                    params.push((build::ptr(), d));
                }
            }
        }
        let track_caller = self.instance.def.requires_caller_location(self.cx.tcx);
        if track_caller {
            params.push((build::ptr(), None));
        }
        let tys: Vec<Type<'static>> = params.iter().map(|p| p.0.clone()).collect();
        let arg_attrs = (sret || any_attrs).then(|| Attribute::Array(params.iter().map(|p| Attribute::Dict(p.1.clone().unwrap_or_default())).collect()));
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
        let personality = personality_sym.as_deref().map(sym_attr);
        let f = LLVMFuncOp {
            sym_name: Attribute::Str { lit: Str::from(symbol.to_string()), ty: None },
            function_type: Attribute::Type(build::func_type(&tys, ret_ty.as_ref())),
            linkage: internal.then(|| build::dialect_attr("llvm.linkage", "internal")),
            arg_attrs,
            res_attrs: narrow.ret,
            no_inline: matches!(inline, rustc_attr_ir::InlineAttr::Never),
            always_inline: matches!(inline, rustc_attr_ir::InlineAttr::Always | rustc_attr_ir::InlineAttr::Force { .. }),
            inline_hint: matches!(inline, rustc_attr_ir::InlineAttr::Hint),
            cold: attrs.flags.contains(rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags::COLD),
            personality,
            ..Default::default()
        };
        let top = self.ssa.top();
        let func: OpId = self.ssa.create(format!("{}.{}", LLVMFuncOp::DIALECT, LLVMFuncOp::NAME), f.state(self.ssa.interners()));
        self.ssa.op_mut(func).insert(At::End(top));
        let region = self.ssa.op(func).region(0);
        self.region = region;
        self.entry = self.ssa.region_mut(region).add_block();
        let args: Vec<ValueId> = tys.iter().enumerate().map(|(i, t)| { let h_ty = self.ssa.interners().legacy_ty(&t); self.ssa.block_mut(self.entry).insert_arg(i, h_ty, None) }).collect();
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
                    self.push_in(self.entry, StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: args[at], addr, ..Default::default() }.state(self.ssa.interners()));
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
                self.push(UnreachableOp::DIALECT, UnreachableOp::NAME, UnreachableOp::default().state(self.ssa.interners()));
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
            self.declare(sym, &[], Some(&Type::int(32)));
        }
        let first = self.blocks[0];
        self.push_in(self.entry, BrOp::DIALECT, BrOp::NAME, BrOp { dest: first, ..Default::default() }.state(self.ssa.interners()));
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
                let k = self.int_const(&isz, i128::from(size));
                let n = self.bin(Bin::Mul, count, k, isz);
                self.memcpy_n(dst, src, n);
                Ok(())
            }
            StatementKind::StorageLive(local) | StatementKind::StorageDead(local) => {
                if local.as_usize() > self.mir.arg_count
                    && let Some(p) = self.locals[local.as_usize()]
                {
                    if matches!(kind, StatementKind::StorageLive(_)) {
                        self.push(LifetimeStartOp::DIALECT, LifetimeStartOp::NAME, LifetimeStartOp { ptr: p, ..Default::default() }.state(self.ssa.interners()));
                    } else {
                        self.push(LifetimeEndOp::DIALECT, LifetimeEndOp::NAME, LifetimeEndOp { ptr: p, ..Default::default() }.state(self.ssa.interners()));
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
                let one = self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: Attribute::Bool(true), res: self.ssa.interners().legacy_ty(&Type::int(1)), ..Default::default() }.state(self.ssa.interners()));
                self.bin(Bin::Xor, x, one, Type::int(1))
            }
            mir::UnOp::Not => {
                let m = self.int_const(&t, -1);
                self.bin(Bin::Xor, x, m, t)
            }
            mir::UnOp::Neg if ty.is_floating_point() => self.val(FNegOp::DIALECT, FNegOp::NAME, FNegOp { operand: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
            mir::UnOp::Neg => {
                let z = self.int_const(&t, 0);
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
            Variants::Empty => Ok(V::Imm(self.val(PoisonOp::DIALECT, PoisonOp::NAME, PoisonOp { res: self.ssa.interners().legacy_ty(&dt), ..Default::default() }.state(self.ssa.interners())))),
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
                        Ok(V::Imm(self.int_resize(t, &tt, &dt, signed)))
                    }
                    TagEncoding::Niche { untagged_variant, ref niche_variants, niche_start } => {
                        // 指针型 niche 按指针宽度的整数比较
                        let (t, tt, tag) = if tt == build::ptr() {
                            let isz = self.cx.isize_ty();
                            let ti = self.val(PtrToIntOp::DIALECT, PtrToIntOp::NAME, PtrToIntOp { arg: t, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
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
                        let rel = self.bin(Bin::Sub, t, start, tt.clone());
                        let span = self.scalar_const(tag, u128::from(hi - lo))?;
                        let in_niche = self.icmp(ICmpPredicate::Ule, rel, span);
                        let rel = self.int_resize(rel, &tt, &dt, false);
                        let base = self.scalar_const(ds, u128::from(lo))?;
                        let niche = self.bin(Bin::Add, rel, base, dt.clone());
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
                Ok(V::Imm(self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: Attribute::Bool(on), res: self.ssa.interners().legacy_ty(&Type::int(1)), ..Default::default() }.state(self.ssa.interners()))))
            }
        }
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
                Ok(self.val(PoisonOp::DIALECT, PoisonOp::NAME, PoisonOp { res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())))
            }
            Err(_) => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `global_ptr`：指向全局分配 `id` 偏移 `off` 处的指针
    fn global_ptr(&mut self, id: rustc_middle::mir::interpret::AllocId, off: u64) -> C<ValueId> {
        match self.unit.target(id) {
            Ok(Target::Symbol(name)) => {
                let base = self.val(AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name: sym_attr(&name), res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
                Ok(self.gep_in(self.cur, base, off))
            }
            Ok(Target::Dangling(align)) => {
                let isz = self.cx.isize_ty();
                let n = self.int_const(&isz, i128::from(align.max(1) + off));
                Ok(self.val(IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: n, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners())))
            }
            Err(_) => Err(Uncovered::any()),
        }
    }

    /// 同 function.rs 的 `scalar_const`（浮点除外）
    fn scalar_const(&mut self, s: Scalar, bits: u128) -> C<ValueId> {
        let t = self.imm_ty(s)?;
        Ok(match s.primitive() {
            Primitive::Bool => self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: Attribute::Bool(bits != 0), res: self.ssa.interners().legacy_ty(&Type::int(1)), ..Default::default() }.state(self.ssa.interners())),
            Primitive::Int(i, _) => {
                let w = i.size().bits() as u32;
                let v = ((bits << (128 - w)) as i128) >> (128 - w);
                self.int_const(&t, v)
            }
            Primitive::Float(f) => {
                // 按位建浮点常量（≤ 64 位经 ApFloat；f128 的位 ApFloat 装不下，暂按十六进制位型写，等 mlircontext 给出 128 位构造）
                let value = match (&t, u64::try_from(bits)) {
                    (Type::Float(kind), Ok(b)) if f.size().bits() <= 64 => match ApFloat::from_bits(*kind, b) {
                        Some(v) => Attribute::from_float(v, t.clone()),
                        None => Self::float_bits_attr(bits, f.size().bits(), &t),
                    },
                    _ => Self::float_bits_attr(bits, f.size().bits(), &t),
                };
                self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
            }
            Primitive::Pointer(_) if bits == 0 => self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners())),
            Primitive::Pointer(_) => {
                let isz = self.cx.isize_ty();
                let n = self.int_const(&isz, bits as i128);
                self.val(IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: n, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()))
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
                        let n = self.int_const(&isz, dest.align.bytes().max(1) as i128);
                        self.val(IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: n, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()))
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
                let a = self.val(AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name: sym_attr(&sym), res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
                Ok(V::Imm(self.val(ThreadlocalAddressOp::DIALECT, ThreadlocalAddressOp::NAME, ThreadlocalAddressOp { global: a, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()))))
            }
            Rvalue::Discriminant(p) => self.discriminant(*p, dest),
            _ => Err(Uncovered::any()),
        }
    }

    fn bin(&mut self, op: Bin, lhs: ValueId, rhs: ValueId, res: Type<'static>) -> ValueId {
        let (dialect, name, state) = match op {
            Bin::Add => (AddOp::DIALECT, AddOp::NAME, AddOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::Sub => (SubOp::DIALECT, SubOp::NAME, SubOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::Mul => (MulOp::DIALECT, MulOp::NAME, MulOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::SDiv => (SDivOp::DIALECT, SDivOp::NAME, SDivOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::UDiv => (UDivOp::DIALECT, UDivOp::NAME, UDivOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::SRem => (SRemOp::DIALECT, SRemOp::NAME, SRemOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::URem => (URemOp::DIALECT, URemOp::NAME, URemOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::And => (AndOp::DIALECT, AndOp::NAME, AndOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::Or => (OrOp::DIALECT, OrOp::NAME, OrOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::Xor => (XOrOp::DIALECT, XOrOp::NAME, XOrOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::Shl => (ShlOp::DIALECT, ShlOp::NAME, ShlOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::AShr => (AShrOp::DIALECT, AShrOp::NAME, AShrOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Bin::LShr => (LShrOp::DIALECT, LShrOp::NAME, LShrOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
        };
        self.val(dialect, name, state)
    }

    fn icmp(&mut self, predicate: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.val(ICmpOp::DIALECT, ICmpOp::NAME, ICmpOp { lhs, rhs, predicate, res: mliruno::context::Ty::I1, ..Default::default() }.state(self.ssa.interners()))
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
            self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: v, res: self.ssa.interners().legacy_ty(&to), ..Default::default() }.state(self.ssa.interners()))
        } else if signed {
            self.val(SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: v, res: self.ssa.interners().legacy_ty(&to), ..Default::default() }.state(self.ssa.interners()))
        } else {
            self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: v, res: self.ssa.interners().legacy_ty(&to), ..Default::default() }.state(self.ssa.interners()))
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
                let Repr::Scalar(ds) = self.repr(dest) else { return Err(Uncovered::any()) };
                let rt = self.imm_ty(ds)?;
                let (gt, lt) = if signed { (ICmpPredicate::Sgt, ICmpPredicate::Slt) } else { (ICmpPredicate::Ugt, ICmpPredicate::Ult) };
                let g = self.icmp(gt, x, y);
                let l = self.icmp(lt, x, y);
                let g = self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: g, res: self.ssa.interners().legacy_ty(&rt), ..Default::default() }.state(self.ssa.interners()));
                let l = self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: l, res: self.ssa.interners().legacy_ty(&rt), ..Default::default() }.state(self.ssa.interners()));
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
        let i1 = Type::int(1);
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
                let y = self.bin(Bin::And, e, y, i1.clone());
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
    fn neon_call(&mut self, name: &str, n: u64, t: Type<'static>, a: ValueId, b: ValueId, daddr: ValueId) {
        let vt = Type::vector(&[n as i64], &[false], t);
        let vty = self.ssa.interners().legacy_ty(&vt);
        let one = || Some(build::int_attr(1, 64));
        let va = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: a, alignment: one(), res: vty, ..Default::default() }.state(self.ssa.interners()));
        let vb = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: b, alignment: one(), res: vty, ..Default::default() }.state(self.ssa.interners()));
        let c = CallIntrinsicOp {
            args: vec![va, vb],
            intrin: Attribute::Str { lit: Str::from(format!("llvm.{name}")), ty: None },
            op_bundle_sizes: build::dense_array(32, &[]),
            results: vec![vty],
            ..Default::default()
        };
        let v = self.val(CallIntrinsicOp::DIALECT, CallIntrinsicOp::NAME, c.state(self.ssa.interners()));
        self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: v, addr: daddr, alignment: one(), ..Default::default() }.state(self.ssa.interners()));
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId, res: Type<'static>) -> ValueId {
        self.val(SelectOp::DIALECT, SelectOp::NAME, SelectOp { condition, true_value, false_value, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners()))
    }

    /// 同 function.rs 的 `with_overflow`：（结果, 是否溢出）
    fn with_overflow(&mut self, op: BinOp, signed: bool, x: ValueId, y: ValueId, t: Type<'static>, w: u64) -> V {
        use ICmpPredicate as P;
        let i1 = Type::int(1);
        let (r, o) = match op {
            BinOp::AddWithOverflow | BinOp::SubWithOverflow => {
                let add = matches!(op, BinOp::AddWithOverflow);
                let r = self.bin(if add { Bin::Add } else { Bin::Sub }, x, y, t.clone());
                let o = if !signed {
                    // 无符号：加法结果比 x 小；减法 x < y
                    if add { self.icmp(P::Ult, r, x) } else { self.icmp(P::Ult, x, y) }
                } else {
                    // 有符号：加法 ((x^r) & (y^r)) < 0；减法 ((x^y) & (x^r)) < 0
                    let a = self.bin(Bin::Xor, x, r, t.clone());
                    let b = if add { self.bin(Bin::Xor, y, r, t.clone()) } else { self.bin(Bin::Xor, x, y, t.clone()) };
                    let m = self.bin(Bin::And, a, b, t.clone());
                    let z = self.int_const(&t, 0);
                    self.icmp(P::Slt, m, z)
                };
                (r, o)
            }
            _ if w <= 32 => {
                // 乘法：在两倍宽度里算，看高半部分
                let wt = Type::int((w * 2) as u32);
                let ext = |this: &mut Self, v: ValueId, res: Type<'static>| {
                    if signed {
                        this.val(SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: v, res: this.ssa.interners().legacy_ty(&res), ..Default::default() }.state(this.ssa.interners()))
                    } else {
                        this.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: v, res: this.ssa.interners().legacy_ty(&res), ..Default::default() }.state(this.ssa.interners()))
                    }
                };
                let xa = ext(self, x, wt.clone());
                let ya = ext(self, y, wt.clone());
                let p = self.bin(Bin::Mul, xa, ya, wt.clone());
                let r = self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: p, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()));
                let back = ext(self, r, wt);
                let o = self.icmp(P::Ne, back, p);
                (r, o)
            }
            _ if w == 64 => {
                // 64 位乘法：在 128 位里算，看高 64 位（同 LLVM：选指令成 mul + umulh / smulh，原来用除法验算 r / y == x，
                // 每次一条 udiv；乘数是常量 1 时（Layout::array::<u8>）整个判断折成假——json 合并后的 Value::deserialize 里两处、
                // 各 30 万次约 20 条）。无符号：高 64 位非零；有符号：高 64 位不等于低 64 位的符号扩展
                let wt = Type::int(128);
                let ext = |this: &mut Self, v: ValueId| {
                    let res = this.ssa.interners().legacy_ty(&Type::int(128));
                    if signed {
                        this.val(SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: v, res, ..Default::default() }.state(this.ssa.interners()))
                    } else {
                        this.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: v, res, ..Default::default() }.state(this.ssa.interners()))
                    }
                };
                let xa = ext(self, x);
                let ya = ext(self, y);
                let p = self.bin(Bin::Mul, xa, ya, wt.clone());
                let r = self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: p, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()));
                let c64 = self.int_const(&wt, 64);
                let hw = self.bin(if signed { Bin::AShr } else { Bin::LShr }, p, c64, wt);
                let hi = self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: hw, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()));
                let o = if signed {
                    let c63 = self.int_const(&t, 63);
                    let sign = self.bin(Bin::AShr, r, c63, t.clone());
                    self.icmp(P::Ne, hi, sign)
                } else {
                    let zero = self.int_const(&t, 0);
                    self.icmp(P::Ne, hi, zero)
                };
                (r, o)
            }
            _ => {
                // 128 位乘法：y ≠ 0 时用除法验算 r / y == x；有符号另判 MIN * -1
                let r = self.bin(Bin::Mul, x, y, t.clone());
                let zero = self.int_const(&t, 0);
                let one = self.int_const(&t, 1);
                let y0 = self.icmp(P::Eq, y, zero);
                let o = if !signed {
                    let d = self.select(y0, one, y, t.clone());
                    let q = self.bin(Bin::UDiv, r, d, t.clone());
                    let ne = self.icmp(P::Ne, q, x);
                    let nz = self.icmp(P::Ne, y, zero);
                    self.bin(Bin::And, ne, nz, i1)
                } else {
                    let m1 = self.int_const(&t, -1);
                    let min = self.int_const(&t, if w == 128 { i128::MIN } else { i128::from(i64::MIN) >> (64 - w) });
                    let ym1 = self.icmp(P::Eq, y, m1);
                    let bad = self.bin(Bin::Or, y0, ym1, i1.clone());
                    let d = self.select(bad, one, y, t.clone());
                    let q = self.bin(Bin::SDiv, r, d, t.clone());
                    let ne = self.icmp(P::Ne, q, x);
                    let nz = self.icmp(P::Ne, y, zero);
                    let general = self.bin(Bin::And, ne, nz, i1.clone());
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
                let slot = self.alloca_of(Type::int(8), size, align);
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
        let ptr = build::ptr();
        Ok(V::Imm(match kind {
            K::IntToInt => self.int_resize(x, &ft, &tt, from.is_signed()),
            K::FloatToInt => self.float_to_int(x, &ft, &tt, to.is_signed()),
            K::IntToFloat if from.is_signed() => self.val(SIToFPOp::DIALECT, SIToFPOp::NAME, SIToFPOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::IntToFloat => self.val(UIToFPOp::DIALECT, UIToFPOp::NAME, UIToFPOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::FloatToFloat => {
                let (fb, tb) = (self.layout(from).size.bits(), dest.size.bits());
                if fb < tb {
                    self.val(FPExtOp::DIALECT, FPExtOp::NAME, FPExtOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners()))
                } else if fb > tb {
                    self.val(FPTruncOp::DIALECT, FPTruncOp::NAME, FPTruncOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners()))
                } else {
                    x
                }
            }
            K::PointerExposeProvenance => self.val(PtrToIntOp::DIALECT, PtrToIntOp::NAME, PtrToIntOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::PointerWithExposedProvenance => self.val(IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::PtrToPtr | K::FnPtrToPtr | K::Subtype | K::BoxDerefTransmute => x,
            K::Transmute if ft == tt => x,
            K::Transmute if ft == ptr => self.val(PtrToIntOp::DIALECT, PtrToIntOp::NAME, PtrToIntOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::Transmute if tt == ptr => self.val(IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::Transmute => self.val(BitcastOp::DIALECT, BitcastOp::NAME, BitcastOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
            K::PointerCoercion(..) => unreachable!("前面已处理"),
        }))
    }

    /// 同 function.rs 的 `binary` 的浮点部分
    fn float_binary(&mut self, op: BinOp, x: ValueId, y: ValueId, t: Type<'static>) -> C<V> {
        use BinOp::*;
        use FCmpPredicate as P;
        let (lhs, rhs, res) = (x, y, t);
        Ok(V::Imm(match op {
            Add | AddUnchecked => self.val(FAddOp::DIALECT, FAddOp::NAME, FAddOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Sub | SubUnchecked => self.val(FSubOp::DIALECT, FSubOp::NAME, FSubOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Mul | MulUnchecked => self.val(FMulOp::DIALECT, FMulOp::NAME, FMulOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Div => self.val(FDivOp::DIALECT, FDivOp::NAME, FDivOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
            Rem => self.val(FRemOp::DIALECT, FRemOp::NAME, FRemOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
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
        self.val(FCmpOp::DIALECT, FCmpOp::NAME, FCmpOp { lhs, rhs, predicate, res: mliruno::context::Ty::I1, ..Default::default() }.state(self.ssa.interners()))
    }

    /// 同 function.rs 的 `float_to_int`：饱和、NaN 为 0
    fn float_to_int(&mut self, x: ValueId, ft: &Type<'static>, tt: &Type<'static>, signed: bool) -> ValueId {
        let Type::Integer { width: w, .. } = *tt else { unreachable!("整数类型") };
        let f32_ = *ft == Type::Float(mliruno::context::FloatKind::F32);
        let pow2 = |me: &mut Self, e: i32, neg: bool| -> ValueId {
            let v = if neg { -(2f64.powi(e)) } else { 2f64.powi(e) };
            let bits = if f32_ { ApFloat { kind: FloatKind::F32, bits: u64::from((v as f32).to_bits()) } } else { ApFloat { kind: FloatKind::F64, bits: v.to_bits() } };
            let value = Attribute::from_float(bits, ft.clone());
            me.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value, res: me.ssa.interners().legacy_ty(&ft), ..Default::default() }.state(me.ssa.interners()))
        };
        let r = if signed {
            self.val(FPToSIOp::DIALECT, FPToSIOp::NAME, FPToSIOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners()))
        } else {
            self.val(FPToUIOp::DIALECT, FPToUIOp::NAME, FPToUIOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners()))
        };
        let (lo, hi, min, max) = if signed {
            (pow2(self, w as i32 - 1, true), pow2(self, w as i32 - 1, false), i128::MIN >> (128 - w), i128::MAX >> (128 - w))
        } else {
            let value = ConstVal::parse("0.0", ft).expect("浮点类型").into_attr(ft.clone());
            let z = self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value, res: self.ssa.interners().legacy_ty(&ft), ..Default::default() }.state(self.ssa.interners()));
            (z, pow2(self, w as i32, false), 0, -1)
        };
        let under = self.fcmp(FCmpPredicate::Olt, x, lo);
        let over = self.fcmp(FCmpPredicate::Oge, x, hi);
        let nan = self.fcmp(FCmpPredicate::Uno, x, x);
        let (kmin, kmax, zero) = (self.int_const(tt, min), self.int_const(tt, max), self.int_const(tt, 0));
        let r = self.select(under, kmin, r, tt.clone());
        let r = self.select(over, kmax, r, tt.clone());
        self.select(nan, zero, r, tt.clone())
    }

    /// 同 function.rs 的 `coerce`：函数项 / 闭包取地址、数组与 trait 对象的 unsize、只改类型的几种
    fn coerce(&mut self, c: rustc_middle::ty::adjustment::PointerCoercion, op: &Operand<'tcx>, from: Ty<'tcx>, to: Ty<'tcx>) -> C<V> {
        use rustc_middle::ty::adjustment::PointerCoercion as PC;
        let tcx = self.cx.tcx;
        let fn_addr = |this: &mut Self, inst: Instance<'tcx>| -> C<V> {
            let sym = this.unit.fn_addr(inst).map_err(|_| Uncovered::any())?;
            Ok(V::Imm(this.val(AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name: sym_attr(&sym), res: this.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(this.ssa.interners()))))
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
                        self.int_const(&isz, i128::from(n))
                    }
                    (ty::Dynamic(a, _), ty::Dynamic(b, _)) => {
                        let m = old.ok_or_else(Uncovered::any)?;
                        if a.principal_def_id() == b.principal_def_id() || b.principal_def_id().is_none() {
                            m
                        } else if let Some(idx) = tcx.supertrait_vtable_slot((src, dst)) {
                            // 同 vtable_slot：虚表第 idx 项
                            let psize = tcx.data_layout.pointer_size().bytes();
                            let a = self.gep_in(self.cur, m, idx as u64 * psize);
                            self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: a, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()))
                        } else {
                            m
                        }
                    }
                    (_, ty::Dynamic(data, _)) => {
                        let principal = data.principal().map(|p| tcx.instantiate_bound_regions_with_erased(p));
                        let name = self.unit.vtable(src, principal);
                        self.val(AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name: sym_attr(&name), res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()))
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
                let eh = eh_ty();
                let p = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: ps, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
                let sel = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: ss, res: mliruno::context::Ty::I32, ..Default::default() }.state(self.ssa.interners()));
                let u = self.val(PoisonOp::DIALECT, PoisonOp::NAME, PoisonOp { res: self.ssa.interners().legacy_ty(&eh), ..Default::default() }.state(self.ssa.interners()));
                let e = self.val(InsertValueOp::DIALECT, InsertValueOp::NAME, InsertValueOp { container: u, value: p, position: build::dense_array(64, &[0]), res: self.ssa.interners().legacy_ty(&eh), ..Default::default() }.state(self.ssa.interners()));
                let e = self.val(InsertValueOp::DIALECT, InsertValueOp::NAME, InsertValueOp { container: e, value: sel, position: build::dense_array(64, &[1]), res: self.ssa.interners().legacy_ty(&eh), ..Default::default() }.state(self.ssa.interners()));
                self.push(ResumeOp::DIALECT, ResumeOp::NAME, ResumeOp { value: e, ..Default::default() }.state(self.ssa.interners()));
            }
            TerminatorKind::UnwindTerminate(reason) if self.unwind => self.terminate(matches!(reason, mir::UnwindTerminateReason::InCleanup)),
            TerminatorKind::Unreachable | TerminatorKind::UnwindResume | TerminatorKind::UnwindTerminate(_) | TerminatorKind::CoroutineDrop => {
                self.push(UnreachableOp::DIALECT, UnreachableOp::NAME, UnreachableOp::default().state(self.ssa.interners()));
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
                let br = CondBrOp { condition: c, branch_weights: weights(!*expected, *expected), true_dest: yes, false_dest: no, ..Default::default() };
                self.push(CondBrOp::DIALECT, CondBrOp::NAME, br.state(self.ssa.interners()));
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
                        self.push(UnreachableOp::DIALECT, UnreachableOp::NAME, UnreachableOp::default().state(self.ssa.interners()));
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
                        branch_weights: weights(self.cold[t1], self.cold[t0]),
                        true_dest: self.blocks[t1],
                        false_dest: self.blocks[t0],
                        ..Default::default()
                    };
                    self.push(CondBrOp::DIALECT, CondBrOp::NAME, c.state(self.ssa.interners()));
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
                    let case_values = (n > 0).then(|| Const { ty: Type::vector(&[n as i64], &[false], t), values, elements: true }.into());
                    let sw = SwitchOp {
                        value: d,
                        case_values,
                        case_operand_segments: build::dense_array(32, &vec![0; n]),
                        default_destination: self.blocks[targets.otherwise().as_usize()],
                        case_destinations: dests,
                        ..Default::default()
                    };
                    self.push(SwitchOp::DIALECT, SwitchOp::NAME, sw.state(self.ssa.interners()));
                }
            }
            _ => return Err(Uncovered::any()),
        }
        Ok(())
    }

    // ---------- 调用与展开（同 function.rs 的 call / emit_call / landing / landing_pads） ----------

    /// 本函数用到的外部函数的声明（先记先得）
    fn declare(&mut self, sym: &str, params: &[Type<'static>], ret: Option<&Type<'static>>) {
        if !self.unit.decls.contains_key(sym) {
            self.unit.decls.insert(sym.to_string(), FnDecl { params: params.to_vec(), ret: ret.cloned() });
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
        self.push(CallOp::DIALECT, CallOp::NAME, c.state(self.ssa.interners()));
        self.push(UnreachableOp::DIALECT, UnreachableOp::NAME, UnreachableOp::default().state(self.ssa.interners()));
    }

    /// 同 function.rs 的 `landing_pads`
    fn landing_pads(&mut self) {
        for (b, to) in core::mem::take(&mut self.pads) {
            self.cur = b;
            let eh = eh_ty();
            let e = self.val(LandingpadOp::DIALECT, LandingpadOp::NAME, LandingpadOp { cleanup: true, res: self.ssa.interners().legacy_ty(&eh), ..Default::default() }.state(self.ssa.interners()));
            match to {
                Ok(bb) => {
                    let (ps, ss) = self.eh_slot();
                    let p = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: e, position: build::dense_array(64, &[0]), res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
                    let sel = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: e, position: build::dense_array(64, &[1]), res: mliruno::context::Ty::I32, ..Default::default() }.state(self.ssa.interners()));
                    self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: p, addr: ps, ..Default::default() }.state(self.ssa.interners()));
                    self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: sel, addr: ss, ..Default::default() }.state(self.ssa.interners()));
                    let dest = self.blocks[bb];
                    self.push(BrOp::DIALECT, BrOp::NAME, BrOp { dest, ..Default::default() }.state(self.ssa.interners()));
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
    fn c_vec_ty(&self, l: TyAndLayout<'tcx>) -> C<Type<'static>> {
        let BackendRepr::SimdVector { element, count } = l.backend_repr else { return Err(Uncovered::any()) };
        let t = self.imm_ty(element)?;
        Ok(Type::vector(&[count.as_u64() as i64], &[false], t))
    }

    /// 紧接着当前块插一个新块（文本路径里写在当前位置的标签：`^cont` / `^assert` / `^dropcall`）
    fn split(&mut self) -> BlockId {
        let at = self.ssa.region(self.region).blocks().iter().position(|b| *b == self.cur).expect("当前块在函数体里");
        self.ssa.region_mut(self.region).insert_block(at + 1)
    }

    /// 同 function.rs 的 `emit_call`：有落地块时发 `llvm.invoke`，正常出口是紧接着当前块的新块
    fn emit_call(&mut self, c: CallOp) -> Option<ValueId> {
        let Some(lp) = self.pad.take() else {
            return self.push(CallOp::DIALECT, CallOp::NAME, c.state(self.ssa.interners()));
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
        let r = self.push(InvokeOp::DIALECT, InvokeOp::NAME, inv.state(self.ssa.interners()));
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
                        Err(self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: a, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners())))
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
            Repr::Pair(a, b, _) => Some(build::pair(&self.imm_ty(a)?, &self.imm_ty(b)?)),
            Repr::Mem if vec_ret => Some(self.c_vec_ty(dl)?),
            Repr::Mem => {
                // 结果经首个实参的地址返回（同 sret_attrs）
                flags.push((0, NamedAttr { name: Str::from("llvm.sret"), value: Some(Attribute::Type(build::bytes(dl.size.bytes() as usize))) }));
                vals.push(daddr.expect("非 ZST 有地址"));
                tys.push(build::ptr());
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
                tys.push(build::ptr());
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
                    let v = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: src, res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()));
                    vals.push(v);
                    tys.push(vt);
                }
                // 按内存传的实参指向本函数的帧，尾调用时帧已拆
                (V::Mem(_), _) if self.tail => return Err(Uncovered::what(String::from("`become` 按内存传的实参"))),
                (V::Mem(src), _) if direct[i] => {
                    vals.push(src);
                    tys.push(build::ptr());
                }
                (V::Mem(src), _) => {
                    // 被调用方拥有实参：传一份拷贝
                    let tmp = self.alloca_of(Type::int(8), l.size.bytes().max(1), l.align.bytes());
                    self.memcpy(tmp, src, l.size.bytes());
                    vals.push(tmp);
                    tys.push(build::ptr());
                }
                _ => return Err(Uncovered::any()),
            }
        }
        if track_caller {
            vals.push(self.caller_location()?);
            tys.push(build::ptr());
        }
        if let Ok(sym) = &callee {
            self.declare(sym, &tys, ret_ty.as_ref());
        }
        let arg_attrs = (!flags.is_empty()).then(|| {
            let mut ds = vec![Vec::new(); vals.len()];
            for (at, a) in flags {
                ds[at].push(a);
            }
            Attribute::Array(ds.into_iter().map(Attribute::Dict).collect())
        });
        let var_callee_type = fixed.map(|_| Attribute::Type(build::variadic_type(&tys[..fixed_tys.unwrap_or(tys.len())], ret_ty.as_ref())));
        let (callee_attr, operands) = match callee {
            Ok(sym) => (Some(sym_attr(&sym)), vals),
            Err(f) => {
                let mut ops = vec![f];
                ops.extend(vals);
                (None, ops)
            }
        };
        let c = CallOp { callee_operands: operands, callee: callee_attr, var_callee_type, op_bundle_sizes: build::dense_array(32, &[]), arg_attrs, res_attrs: narrow.ret, result: ret_ty.iter().map(|t| self.ssa.interners().legacy_ty(t)).collect(), ..Default::default() };
        if std::mem::take(&mut self.tail) {
            let c = CallOp { tail_call_kind: Some(CallOp::musttail()), ..c };
            let r = self.push(CallOp::DIALECT, CallOp::NAME, c.state(self.ssa.interners()));
            self.push(ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: r.into_iter().collect(), ..Default::default() }.state(self.ssa.interners()));
            return Ok(());
        }
        let r = self.emit_call(c);
        if let Some(rt) = ret_ty {
            let r = r.expect("有结果的调用");
            if vec_ret {
                // 短向量结果在向量寄存器里：直接存到目标
                let addr = daddr.expect("非 ZST 有地址");
                self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: r, addr, ..Default::default() }.state(self.ssa.interners()));
                return Ok(());
            }
            let v = match self.repr(dl) {
                Repr::Pair(a, b, _) => {
                    let (ta, tb) = (self.imm_ty(a)?, self.imm_ty(b)?);
                    let x = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: r, position: build::dense_array(64, &[0]), res: self.ssa.interners().legacy_ty(&ta), ..Default::default() }.state(self.ssa.interners()));
                    let y = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: r, position: build::dense_array(64, &[1]), res: self.ssa.interners().legacy_ty(&tb), ..Default::default() }.state(self.ssa.interners()));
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
            let f = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: a, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
            let null = self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
            let none = self.icmp(ICmpPredicate::Eq, f, null);
            let call_bb = self.split();
            let t = self.blocks[target.as_usize()];
            self.push(CondBrOp::DIALECT, CondBrOp::NAME, CondBrOp { condition: none, true_dest: t, false_dest: call_bb, ..Default::default() }.state(self.ssa.interners()));
            self.cur = call_bb;
            let c = CallOp { callee_operands: vec![f, data], op_bundle_sizes: build::dense_array(32, &[]), ..Default::default() };
            self.emit_call(c);
        } else if !matches!(inst.def, ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, None))) {
            let (pv, _) = self.place_pv(place)?;
            let (args, tys) = match (pv.addr, pv.meta) {
                (Some(a), Some(m)) => (vec![a, m], vec![build::ptr(), self.cx.isize_ty()]),
                (Some(a), None) => (vec![a], vec![build::ptr()]),
                (None, _) => (vec![], vec![]),
            };
            let sym = tcx.symbol_name(inst).name.to_string();
            self.declare(&sym, &tys, None);
            let c = CallOp { callee_operands: args, callee: Some(sym_attr(&sym)), op_bundle_sizes: build::dense_array(32, &[]), ..Default::default() };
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
        let ptr = build::ptr();
        let (item, vals, tys) = match msg {
            AssertKind::BoundsCheck { len, index } => {
                let (i, n) = (self.imm(index)?, self.imm(len)?);
                (LangItem::PanicBoundsCheck, vec![i, n, loc], vec![isz.clone(), isz, ptr])
            }
            AssertKind::MisalignedPointerDereference { required, found } => {
                let (r, f) = (self.imm(required)?, self.imm(found)?);
                (LangItem::PanicMisalignedPointerDereference, vec![r, f, loc], vec![isz.clone(), isz, ptr])
            }
            AssertKind::InvalidEnumConstruction(source) => {
                let v = self.imm(source)?;
                (LangItem::PanicInvalidEnumConstruction, vec![v, loc], vec![Type::int(128), ptr])
            }
            _ => (msg.panic_function(), vec![loc], vec![ptr]),
        };
        let def_id = self.cx.tcx.require_lang_item(item, rustc_span::DUMMY_SP);
        let sym = self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string();
        self.declare(&sym, &tys, None);
        let c = CallOp { callee_operands: vals, callee: Some(sym_attr(&sym)), op_bundle_sizes: build::dense_array(32, &[]), ..Default::default() };
        self.emit_call(c);
        self.push(UnreachableOp::DIALECT, UnreachableOp::NAME, UnreachableOp::default().state(self.ssa.interners()));
        Ok(())
    }

    /// 内建函数的整数实参：（值, 类型, 位宽）
    fn int_arg(&mut self, op: &Operand<'tcx>) -> C<(ValueId, Type<'static>, u32)> {
        let l = self.layout(self.operand_ty(op));
        let Repr::Scalar(s) = self.repr(l) else { return Err(Uncovered::any()) };
        let t = self.imm_ty(s)?;
        let Type::Integer { width, .. } = t else { return Err(Uncovered::any()) };
        Ok((self.imm(op)?, t, width))
    }

    fn trap(&mut self) {
        self.push(Trap::DIALECT, Trap::NAME, Trap::default().state(self.ssa.interners()));
    }

    /// 同 function.rs 的 `intrinsic`（原子、SIMD、size_of_val / align_of_val 还没覆盖）：认得的算出结果写进 `dest`，
    /// 返回 `true`；不认得返回 `false`（调缺省函数体）
    fn intrinsic(&mut self, def_id: rustc_span::def_id::DefId, gargs: ty::GenericArgs<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> C<bool> {
        let tcx = self.cx.tcx;
        let name = tcx.item_name(def_id);
        let name = name.as_str();
        let isz = self.cx.isize_ty();
        let ptr = build::ptr();
        let i32_ = Type::int(32);
        let v = match name {
            "rotate_left" | "rotate_right" | "unchecked_funnel_shl" | "unchecked_funnel_shr" if self.layout(self.operand_ty(&args[0].node)).size.bytes() <= 8 => {
                let funnel = name.starts_with("unchecked_funnel");
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let b = if funnel { self.int_arg(&args[1].node)?.0 } else { a };
                let (n, nt, _) = self.int_arg(&args[if funnel { 2 } else { 1 }].node)?;
                let n = self.int_resize(n, &nt, &t, false);
                if matches!(name, "rotate_left" | "unchecked_funnel_shl") {
                    self.val(FshlOp::DIALECT, FshlOp::NAME, FshlOp { a, b, c: n, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
                } else {
                    self.val(FshrOp::DIALECT, FshrOp::NAME, FshrOp { a, b, c: n, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
                }
            }
            // 前提是放得下：直接转（超范围是未定义行为，同 LLVM 的 fptosi / fptoui）
            "float_to_int_unchecked" => {
                let dl = self.place(dest)?.1;
                let Repr::Scalar(ds) = self.repr(dl) else { return Err(Uncovered::any()) };
                let signed = matches!(ds.primitive(), Primitive::Int(_, true));
                let (arg, tt) = (self.imm(&args[0].node)?, self.imm_ty(ds)?);
                let res = self.ssa.interners().legacy_ty(&tt);
                if signed {
                    self.val(FPToSIOp::DIALECT, FPToSIOp::NAME, FPToSIOp { arg, res, ..Default::default() }.state(self.ssa.interners()))
                } else {
                    self.val(FPToUIOp::DIALECT, FPToUIOp::NAME, FPToUIOp { arg, res, ..Default::default() }.state(self.ssa.interners()))
                }
            }
            "rotate_left" | "rotate_right" => {
                let (x, t, w) = self.int_arg(&args[0].node)?;
                let (n, nt, _) = self.int_arg(&args[1].node)?;
                let n = self.int_resize(n, &nt, &t, false);
                let mask = self.int_const(&t, i128::from(w - 1));
                let wc = self.int_const(&t, i128::from(w));
                let a = self.bin(Bin::And, n, mask, t.clone());
                let wn = self.bin(Bin::Sub, wc, n, t.clone());
                let b = self.bin(Bin::And, wn, mask, t.clone());
                let (first, second) = if name == "rotate_left" { (Bin::Shl, Bin::LShr) } else { (Bin::LShr, Bin::Shl) };
                let p = self.bin(first, x, a, t.clone());
                let q = self.bin(second, x, b, t.clone());
                self.bin(Bin::Or, p, q, t)
            }
            "unchecked_funnel_shl" | "unchecked_funnel_shr" => {
                let (a, t, w) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                let (n, nt, _) = self.int_arg(&args[2].node)?;
                let n = self.int_resize(n, &nt, &t, false);
                let one = self.int_const(&t, 1);
                let wm1 = self.int_const(&t, i128::from(w - 1));
                let rest = self.bin(Bin::Sub, wm1, n, t.clone());
                let (main, other, near, far) = if name == "unchecked_funnel_shl" { (a, b, Bin::Shl, Bin::LShr) } else { (b, a, Bin::LShr, Bin::Shl) };
                let p = self.bin(near, main, n, t.clone());
                let q = self.bin(far, other, one, t.clone());
                let q = self.bin(far, q, rest, t.clone());
                self.bin(Bin::Or, p, q, t)
            }
            "ctpop" => {
                let (x, t, w) = self.int_arg(&args[0].node)?;
                let i64_ = Type::int(64);
                let (v, vt) = if w > 64 {
                    let lo = self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: x, res: self.ssa.interners().legacy_ty(&i64_), ..Default::default() }.state(self.ssa.interners()));
                    let sh = self.int_const(&t, 64);
                    let hi = self.bin(Bin::LShr, x, sh, t.clone());
                    let hi = self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: hi, res: self.ssa.interners().legacy_ty(&i64_), ..Default::default() }.state(self.ssa.interners()));
                    let a = self.val(CtPopOp::DIALECT, CtPopOp::NAME, CtPopOp { in_: lo, res: self.ssa.interners().legacy_ty(&i64_), ..Default::default() }.state(self.ssa.interners()));
                    let b = self.val(CtPopOp::DIALECT, CtPopOp::NAME, CtPopOp { in_: hi, res: self.ssa.interners().legacy_ty(&i64_), ..Default::default() }.state(self.ssa.interners()));
                    (self.bin(Bin::Add, a, b, i64_.clone()), i64_)
                } else {
                    (self.val(CtPopOp::DIALECT, CtPopOp::NAME, CtPopOp { in_: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())), t)
                };
                let (_, dl) = self.place(dest)?;
                let Repr::Scalar(ds) = self.repr(dl) else { return Err(Uncovered::any()) };
                let dt = self.imm_ty(ds)?;
                self.int_resize(v, &vt, &dt, false)
            }
            "disjoint_bitor" => {
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                self.bin(Bin::Or, a, b, t)
            }
            "catch_unwind" => {
                let f = self.imm(&args[0].node)?;
                let data = self.imm(&args[1].node)?;
                let call0 = |callee_operands: Vec<ValueId>| CallOp { callee_operands, op_bundle_sizes: build::dense_array(32, &[]), ..Default::default() };
                if !self.unwind {
                    self.push(CallOp::DIALECT, CallOp::NAME, call0(vec![f, data]).state(self.ssa.interners()));
                    self.int_const(&i32_, 0)
                } else {
                    let catch = self.imm(&args[2].node)?;
                    let null = self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&ptr), ..Default::default() }.state(self.ssa.interners()));
                    // 块次序同文本：^trycatch、^tryok、^tryjoin 依次紧接当前块
                    let start = self.cur;
                    let caught = self.split();
                    self.cur = caught;
                    let ok = self.split();
                    self.cur = ok;
                    let join = self.split();
                    self.cur = start;
                    let inv = InvokeOp { callee_operands: vec![f, data], op_bundle_sizes: build::dense_array(32, &[]), normal_dest: ok, unwind_dest: caught, ..Default::default() };
                    self.push(InvokeOp::DIALECT, InvokeOp::NAME, inv.state(self.ssa.interners()));
                    self.cur = caught;
                    let e = self.val(LandingpadOp::DIALECT, LandingpadOp::NAME, LandingpadOp { operand: vec![null], res: self.ssa.interners().legacy_ty(&eh_ty()), ..Default::default() }.state(self.ssa.interners()));
                    let exn = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: e, position: build::dense_array(64, &[0]), res: self.ssa.interners().legacy_ty(&ptr), ..Default::default() }.state(self.ssa.interners()));
                    self.push(CallOp::DIALECT, CallOp::NAME, call0(vec![catch, data, exn]).state(self.ssa.interners()));
                    let one = self.int_const(&i32_, 1);
                    self.push(BrOp::DIALECT, BrOp::NAME, BrOp { dest: join, dest_operands: vec![one], ..Default::default() }.state(self.ssa.interners()));
                    self.cur = ok;
                    let zero = self.int_const(&i32_, 0);
                    self.push(BrOp::DIALECT, BrOp::NAME, BrOp { dest: join, dest_operands: vec![zero], ..Default::default() }.state(self.ssa.interners()));
                    let h_ty = self.ssa.interners().legacy_ty(&i32_);
                    let r = self.ssa.block_mut(join).insert_arg(0, h_ty, None);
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
                let k = self.int_const(&isz, i128::from(size));
                let n = self.bin(Bin::Mul, count, k, isz.clone());
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                // 同 rustc 的 LLVM 后端出 llvm.memmove / llvm.memset 内建（不直接调库函数）：选指令才能把常量长度的小块就地展开
                match name {
                    "copy" => {
                        let m = MemmoveOp { dst: b, src: a, len: n, is_volatile: Attribute::Bool(false), ..Default::default() };
                        self.push(MemmoveOp::DIALECT, MemmoveOp::NAME, m.state(self.ssa.interners()));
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
                    let tmp = self.alloca_of(Type::int(8), size, l.align.bytes());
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
                let a = self.val(PtrToIntOp::DIALECT, PtrToIntOp::NAME, PtrToIntOp { arg: a, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
                let b = self.val(PtrToIntOp::DIALECT, PtrToIntOp::NAME, PtrToIntOp { arg: b, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
                let d = self.bin(Bin::Sub, a, b, isz.clone());
                if size == 1 {
                    d
                } else {
                    let k = self.int_const(&isz, i128::from(size));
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
                    self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: Attribute::Bool(true), res: self.ssa.interners().legacy_ty(&Type::int(1)), ..Default::default() }.state(self.ssa.interners()))
                } else {
                    let a = self.imm(&args[0].node)?;
                    let b = self.imm(&args[1].node)?;
                    let n = self.int_const(&isz, i128::from(size));
                    let r = self.memcmp(a, b, n);
                    let zero = self.int_const(&i32_, 0);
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
                let poison = Attribute::Bool(name.ends_with("_nonzero"));
                let n = if name.starts_with("ctlz") {
                    self.val(CountLeadingZerosOp::DIALECT, CountLeadingZerosOp::NAME, CountLeadingZerosOp { in_: x, is_zero_poison: poison, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
                } else {
                    self.val(CountTrailingZerosOp::DIALECT, CountTrailingZerosOp::NAME, CountTrailingZerosOp { in_: x, is_zero_poison: poison, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
                };
                self.int_resize(n, &t, &i32_, false)
            }
            "bswap" | "bitreverse" => {
                let (x, t, w) = self.int_arg(&args[0].node)?;
                if w == 8 && name == "bswap" {
                    x
                } else if name == "bswap" {
                    self.val(ByteSwapOp::DIALECT, ByteSwapOp::NAME, ByteSwapOp { in_: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
                } else {
                    self.val(BitReverseOp::DIALECT, BitReverseOp::NAME, BitReverseOp { in_: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
                }
            }
            "saturating_add" | "saturating_sub" => {
                let (a, t, _) = self.int_arg(&args[0].node)?;
                let (b, _, _) = self.int_arg(&args[1].node)?;
                let signed = self.operand_ty(&args[0].node).is_signed();
                match (name == "saturating_add", signed) {
                    (true, true) => self.val(SAddSat::DIALECT, SAddSat::NAME, SAddSat { a, b, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                    (true, false) => self.val(UAddSat::DIALECT, UAddSat::NAME, UAddSat { a, b, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                    (false, true) => self.val(SSubSat::DIALECT, SSubSat::NAME, SSubSat { a, b, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                    (false, false) => self.val(USubSat::DIALECT, USubSat::NAME, USubSat { a, b, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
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
                    self.int_const(&isz, i128::from(v))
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
        let one = self.int_const(&isz, 1);
        let am1 = self.bin(Bin::Sub, a, one, isz.clone());
        let up = self.bin(Bin::Add, x, am1, isz.clone());
        let zero = self.int_const(&isz, 0);
        let neg = self.bin(Bin::Sub, zero, a, isz.clone());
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
                let k = self.int_const(&isz, i128::from(elem.size.bytes()));
                let s = if elem.size.bytes() == 1 { meta } else { self.bin(Bin::Mul, meta, k, isz.clone()) };
                Ok((s, self.int_const(&isz, i128::from(elem.align.bytes()))))
            }
            ty::Dynamic(..) => {
                let psize = self.cx.tcx.data_layout.pointer_size().bytes();
                let sa = self.gep_in(self.cur, meta, psize);
                let s = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: sa, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
                let aa = self.gep_in(self.cur, meta, 2 * psize);
                let a = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: aa, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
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
                let off = self.int_const(&isz, i128::from(offset));
                let s = self.bin(Bin::Add, off, ts, isz.clone());
                let a = if matches!(l.ty.kind(), ty::Adt(d, _) if d.repr().packed()) {
                    self.int_const(&isz, i128::from(l.align.bytes()))
                } else {
                    let pa = self.int_const(&isz, i128::from(l.align.bytes()));
                    let gt = self.icmp(ICmpPredicate::Ugt, ta, pa);
                    self.select(gt, ta, pa, isz.clone())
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
            let syncscope = (name == "atomic_singlethreadfence").then(|| Attribute::Str { lit: Str::from("singlethread"), ty: None });
            self.push(FenceOp::DIALECT, FenceOp::NAME, FenceOp { ordering: ord(0), syncscope, ..Default::default() }.state(self.ssa.interners()));
            return Ok(true);
        }
        let tl = self.layout(gargs.type_at(0));
        let Repr::Scalar(sc) = self.repr(tl) else { return Err(Uncovered::any()) };
        let t = self.imm_ty(sc)?;
        let alignment = Some(build::int_attr(i128::from(tl.size.bytes()), 64));
        let p = self.imm(&args[0].node)?;
        let v = match name {
            "atomic_load" => self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: p, ordering: Some(ord(1)), alignment, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
            "atomic_store" => {
                let v = self.imm(&args[1].node)?;
                self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: v, addr: p, ordering: Some(ord(1)), alignment, ..Default::default() }.state(self.ssa.interners()));
                return Ok(true);
            }
            "atomic_cxchg" | "atomic_cxchgweak" => {
                let old = self.imm(&args[1].node)?;
                let new = self.imm(&args[2].node)?;
                let st = build::pair(&t, &Type::int(1));
                let x = AtomicCmpXchgOp {
                    ptr: p,
                    cmp: old,
                    val: new,
                    success_ordering: ord(1),
                    failure_ordering: ord(2),
                    alignment,
                    weak: name == "atomic_cxchgweak",
                    res: self.ssa.interners().legacy_ty(&st),
                    ..Default::default()
                };
                let r = self.val(AtomicCmpXchgOp::DIALECT, AtomicCmpXchgOp::NAME, x.state(self.ssa.interners()));
                let x = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: r, position: build::dense_array(64, &[0]), res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()));
                let ok = self.val(ExtractValueOp::DIALECT, ExtractValueOp::NAME, ExtractValueOp { container: r, position: build::dense_array(64, &[1]), res: mliruno::context::Ty::I1, ..Default::default() }.state(self.ssa.interners()));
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
                if t == build::ptr() && !matches!(op, B::Xchg) {
                    let isz = self.cx.isize_ty();
                    let mut v = self.imm(&args[1].node)?;
                    if self.operand_ty(&args[1].node).is_any_ptr() {
                        v = self.val(PtrToIntOp::DIALECT, PtrToIntOp::NAME, PtrToIntOp { arg: v, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
                    }
                    let r = self.val(AtomicRMWOp::DIALECT, AtomicRMWOp::NAME, AtomicRMWOp { ptr: p, val: v, bin_op: op, ordering: ord(at), alignment, res: self.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(self.ssa.interners()));
                    let r = self.val(IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: r, res: self.ssa.interners().legacy_ty(&build::ptr()), ..Default::default() }.state(self.ssa.interners()));
                    let (daddr, dl) = self.place(dest)?;
                    self.store(V::Imm(r), daddr, dl)?;
                    return Ok(true);
                }
                let v = self.imm(&args[1].node)?;
                self.val(AtomicRMWOp::DIALECT, AtomicRMWOp::NAME, AtomicRMWOp { ptr: p, val: v, bin_op: op, ordering: ord(at), alignment, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners()))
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
                    let v = self.float_to_int(x, &ft, &tt, signed);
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
                    let k = self.int_const(&isz, i128::from(i));
                    let a = self.gep_dyn(src, k, ssz, GEP_INBOUNDS_NUW);
                    let x = self.load_scalar(a, s)?;
                    vals.push(self.float_to_int(x, &ft, &tt, signed));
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
                    asm_string: Attribute::Str { lit: Str::from(format!("{insn} sy")), ty: None },
                    constraints: Attribute::Str { lit: Str::from(""), ty: None },
                    has_side_effects: true,
                    ..Default::default()
                };
                self.push(InlineAsmOp::DIALECT, InlineAsmOp::NAME, a.state(self.ssa.interners()));
                Ok(())
            }
            // 自旋等待提示：内联汇编（同 aarch64 的屏障，有副作用、不能删不能挪）
            "x86.sse2" if name == "x86.sse2.pause" => {
                let a = InlineAsmOp {
                    asm_string: Attribute::Str { lit: Str::from("pause"), ty: None },
                    constraints: Attribute::Str { lit: Str::from(""), ty: None },
                    has_side_effects: true,
                    ..Default::default()
                };
                self.push(InlineAsmOp::DIALECT, InlineAsmOp::NAME, a.state(self.ssa.interners()));
                Ok(())
            }
            // `xgetbv`：ecx 选 XCR，结果在 edx:eax（高位清零），拼成 64 位（rdx 只作改写）
            "x86.xgetbv" => {
                let xcr = self.imm(&args[0].node)?;
                let a = InlineAsmOp {
                    operands: vec![xcr],
                    asm_string: Attribute::Str { lit: Str::from("xgetbv
shl rdx, 32
or rax, rdx"), ty: None },
                    constraints: Attribute::Str { lit: Str::from("={rax},={rdx},{rcx}"), ty: None },
                    has_side_effects: true,
                    res: vec![mliruno::context::Ty::I64, mliruno::context::Ty::I64],
                    ..Default::default()
                };
                let v = self.push(InlineAsmOp::DIALECT, InlineAsmOp::NAME, a.state(self.ssa.interners())).ok_or_else(Uncovered::any)?;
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
                    intrin: Attribute::Str { lit: Str::from(format!("llvm.aarch64.{insn}")), ty: None },
                    op_bundle_sizes: build::dense_array(32, &[]),
                    results: vec![mliruno::context::Ty::I32],
                    ..Default::default()
                };
                let v = self.val(CallIntrinsicOp::DIALECT, CallIntrinsicOp::NAME, c.state(self.ssa.interners()));
                let (daddr, dl) = self.place(dest)?;
                self.store(V::Imm(v), daddr, dl)
            }
            _ if matches!(name, "aarch64.fjcvtzs" | "aarch64.neon.uaddlv.i32.v16i8" | "aarch64.neon.uaddlv.i32.v8i8") => {
                let a = match self.operand(&args[0].node)? {
                    V::Mem(src) => {
                        let n = if name.ends_with("v8i8") { 8 } else { 16 };
                        let vt = Type::vector(&[n], &[false], Type::int(8));
                        self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: src, res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()))
                    }
                    V::Imm(x) => x,
                    _ => return Err(Uncovered::any()),
                };
                let c = CallIntrinsicOp {
                    args: vec![a],
                    intrin: Attribute::Str { lit: Str::from(format!("llvm.{name}")), ty: None },
                    op_bundle_sizes: build::dense_array(32, &[]),
                    results: vec![mliruno::context::Ty::I32],
                    ..Default::default()
                };
                let v = self.val(CallIntrinsicOp::DIALECT, CallIntrinsicOp::NAME, c.state(self.ssa.interners()));
                let (daddr, dl) = self.place(dest)?;
                self.store(V::Imm(v), daddr, dl)
            }
            "aarch64.neon" if name == "aarch64.neon.pmull64" => {
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let c = CallIntrinsicOp {
                    args: vec![a, b],
                    intrin: Attribute::Str { lit: Str::from("llvm.aarch64.neon.pmull64"), ty: None },
                    op_bundle_sizes: build::dense_array(32, &[]),
                    results: vec![self.ssa.interners().legacy_ty(&Type::int(128))],
                    ..Default::default()
                };
                let v = self.val(CallIntrinsicOp::DIALECT, CallIntrinsicOp::NAME, c.state(self.ssa.interners()));
                let (daddr, _) = self.place(dest)?;
                let Some(daddr) = daddr else { return Ok(()) };
                self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: v, addr: daddr, alignment: Some(build::int_attr(1, 64)), ..Default::default() }.state(self.ssa.interners()));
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
                    self.neon_call(&name, n, t, a, b, daddr);
                    return Ok(());
                }
                let sz = s.size(&self.cx).bytes();
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let (src, j) = if i < n / 2 { (a, 2 * i) } else { (b, 2 * (i - n / 2)) };
                    let (pa, pb) = (self.gep_in(self.cur, src, j * sz), self.gep_in(self.cur, src, (j + 1) * sz));
                    let (x, y) = (self.load_scalar(pa, s)?, self.load_scalar(pb, s)?);
                    let c = self.icmp(pred, x, y);
                    vals.push(self.select(c, x, y, t.clone()));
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
                self.neon_call(&name, n, t, a, b, daddr);
                Ok(())
            }
            "aarch64.neon" if name.starts_with("aarch64.neon.tbl1.") => {
                let (n, s, daddr) = simd_dest(self)?;
                let (tab, idx) = mems(self)?;
                let Some(daddr) = daddr else { return Ok(()) };
                let t = self.mem_ty(s)?;
                self.neon_call(&name, n, t, tab, idx, daddr);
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
                        ops.push(Ok(self.vloads(p, an, as_, &at)));
                    } else {
                        ops.push(Err(self.imm(&a.node)?));
                    }
                }
                let seg_ty = self.ssa.interners().legacy_ty(&Self::vec_ty(n / segs, &t));
                let mut outs = Vec::with_capacity(segs as usize);
                for k in 0..segs as usize {
                    let c = CallIntrinsicOp {
                        args: ops.iter().map(|o| match o {
                            Ok(v) => v[k],
                            Err(x) => *x,
                        }).collect(),
                        intrin: Attribute::Str { lit: Str::from(format!("llvm.{intrin}")), ty: None },
                        op_bundle_sizes: build::dense_array(32, &[]),
                        results: vec![seg_ty],
                        ..Default::default()
                    };
                    outs.push(self.val(CallIntrinsicOp::DIALECT, CallIntrinsicOp::NAME, c.state(self.ssa.interners())));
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
                me.push(UnreachableOp::DIALECT, UnreachableOp::NAME, UnreachableOp::default().state(me.ssa.interners()));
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
                    None if r.0 => Type::Float(mliruno::context::FloatKind::F64),
                    None => Type::int(64),
                };
                outs.push(place);
                out_tys.push(ty);
                out_cons.push(format!("={{{}}}", arch.constraint(r)));
            }
        }
        let cons: Vec<String> = out_cons.into_iter().chain(in_cons).collect();
        let a = InlineAsmOp {
            operands: ins,
            asm_string: Attribute::Str { lit: Str::from(text), ty: None },
            constraints: Attribute::Str { lit: Str::from(cons.join(",")), ty: None },
            has_side_effects: true,
            res: out_tys.iter().map(|t| self.ssa.interners().legacy_ty(t)).collect(),
            ..Default::default()
        };
        let op = self.ssa.create(format!("{}.{}", InlineAsmOp::DIALECT, InlineAsmOp::NAME), a.state(self.ssa.interners()));
        self.ssa.op_mut(op).insert(At::End(self.cur));
        let results: Vec<ValueId> = self.ssa.op(op).results().to_vec();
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
    fn vec_op(&self, op: VecOp, n: u64, s: Scalar, t: &Type<'static>) -> bool {
        use mliruno::context::FloatKind as F;
        use mliruno::pass::{LlvmToAarch64, LlvmToRiscv, LlvmToX86};
        use rustc_target::spec::Arch;
        let (lane, float) = match t {
            Type::Integer { width: w @ (8 | 16 | 32 | 64), .. } => (*w, false),
            Type::Float(F::F32) => (32, true),
            Type::Float(F::F64) => (64, true),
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
    fn vloads(&mut self, addr: ValueId, n: u64, s: Scalar, t: &Type<'static>) -> Vec<ValueId> {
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

    fn vec_ty(n: u64, t: &Type<'static>) -> Type<'static> {
        Type::vector(&[n as i64], &[false], t.clone())
    }

    /// 同 function.rs 的 `vload`
    fn vload(&mut self, addr: ValueId, n: u64, s: Scalar, t: &Type<'static>) -> ValueId {
        let w = self.neon_lanes(s);
        if n == w {
            return self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr, res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, t)), ..Default::default() }.state(self.ssa.interners()));
        }
        let i64_ = Type::int(64);
        let v2 = Self::vec_ty(2, &i64_);
        let x = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr, res: self.ssa.interners().legacy_ty(&i64_), ..Default::default() }.state(self.ssa.interners()));
        let z = self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&v2), ..Default::default() }.state(self.ssa.interners()));
        let c = self.int_const(&i64_, 0);
        let v = self.val(InsertElementOp::DIALECT, InsertElementOp::NAME, InsertElementOp { vector: z, value: x, position: c, res: self.ssa.interners().legacy_ty(&v2), ..Default::default() }.state(self.ssa.interners()));
        self.val(BitcastOp::DIALECT, BitcastOp::NAME, BitcastOp { arg: v, res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, t)), ..Default::default() }.state(self.ssa.interners()))
    }

    /// 同 function.rs 的 `vstore`
    fn vstore(&mut self, v: ValueId, addr: ValueId, n: u64, s: Scalar) {
        let w = self.neon_lanes(s);
        if n == w {
            self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: v, addr, ..Default::default() }.state(self.ssa.interners()));
            return;
        }
        let i64_ = Type::int(64);
        let b = self.val(BitcastOp::DIALECT, BitcastOp::NAME, BitcastOp { arg: v, res: self.ssa.interners().legacy_ty(&Self::vec_ty(2, &i64_)), ..Default::default() }.state(self.ssa.interners()));
        let c = self.int_const(&i64_, 0);
        let x = self.val(ExtractElementOp::DIALECT, ExtractElementOp::NAME, ExtractElementOp { vector: b, position: c, res: self.ssa.interners().legacy_ty(&i64_), ..Default::default() }.state(self.ssa.interners()));
        self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: x, addr, ..Default::default() }.state(self.ssa.interners()));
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
        let i1 = Type::int(1);
        let i64_ = Type::int(64);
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
            Ok(me.int_resize(k, &kt, &isz, false))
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
                let bits = |t: &Type<'static>| -> u64 {
                    use mliruno::context::FloatKind as F;
                    match t {
                        Type::Float(F::F32) => 32,
                        Type::Float(F::F64) => 64,
                        Type::Float(F::F16) => 16,
                        Type::Float(F::F128) => 128,
                        Type::Integer { width, .. } => u64::from(*width),
                        _ => 64,
                    }
                };
                let (sb, db) = (n * bits(&st), n * bits(&tt));
                let widen = if et.is_signed() { VecOp::SExt } else { VecOp::ZExt };
                let vector = match (sb, db) {
                    (64, 128) => self.vec_op(VecOp::LowHalf, n, s, &st) && self.vec_op(widen, n, s, &st) && self.vec_op(VecOp::Store, n, ds, &tt),
                    (128, 64) => self.vec_op(VecOp::Load, n, s, &st) && self.vec_op(VecOp::Trunc, n, ds, &tt),
                    _ => false,
                };
                if !fi && !ti && vector {
                    let v = self.vload(a, n, s, &st);
                    let r = if sb == 64 {
                        let mask: Vec<i128> = (0..n).map(i128::from).collect();
                        let lo = self.val(ShuffleVectorOp::DIALECT, ShuffleVectorOp::NAME, ShuffleVectorOp { v1: v, v2: v, mask: build::dense_array(32, &mask), res: self.ssa.interners().legacy_ty(&Self::vec_ty(n, &st)), ..Default::default() }.state(self.ssa.interners()));
                        let res = Self::vec_ty(n, &tt);
                        if et.is_signed() {
                            self.val(SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: lo, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners()))
                        } else {
                            self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: lo, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners()))
                        }
                    } else {
                        self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: v, res: self.ssa.interners().legacy_ty(&Self::vec_ty(n, &tt)), ..Default::default() }.state(self.ssa.interners()))
                    };
                    if let Some(d) = daddr {
                        if db == 128 {
                            self.vstore(r, d, n, ds);
                        } else {
                            self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: r, addr: d, ..Default::default() }.state(self.ssa.interners()));
                        }
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let v = match (fi, ti) {
                        (false, false) => self.int_resize(x, &st, &tt, et.is_signed()),
                        (false, true) if et.is_signed() => self.val(SIToFPOp::DIALECT, SIToFPOp::NAME, SIToFPOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
                        (false, true) => self.val(UIToFPOp::DIALECT, UIToFPOp::NAME, UIToFPOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
                        (true, false) => self.float_to_int(x, &st, &tt, dt.is_signed()),
                        (true, true) if bits(&st) < bits(&tt) => self.val(FPExtOp::DIALECT, FPExtOp::NAME, FPExtOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
                        (true, true) if bits(&st) > bits(&tt) => self.val(FPTruncOp::DIALECT, FPTruncOp::NAME, FPTruncOp { arg: x, res: self.ssa.interners().legacy_ty(&tt), ..Default::default() }.state(self.ssa.interners())),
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
                    && self.vec_op(VecOp::Splat, n, s, &t)
                    && let Some(d) = daddr
                {
                    let w = self.neon_lanes(s);
                    let vt = Self::vec_ty(w, &t);
                    let p = self.val(PoisonOp::DIALECT, PoisonOp::NAME, PoisonOp { res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()));
                    let c = self.int_const(&i64_, 0);
                    let v = self.val(InsertElementOp::DIALECT, InsertElementOp::NAME, InsertElementOp { vector: p, value: x, position: c, res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()));
                    let mask = vec![0; w as usize];
                    let sp = self.val(ShuffleVectorOp::DIALECT, ShuffleVectorOp::NAME, ShuffleVectorOp { v1: v, v2: v, mask: build::dense_array(32, &mask), res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()));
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
                let arith = |me: &mut Self, op: Result<Bin, u8>, x: ValueId, y: ValueId, res: Type<'static>| -> ValueId {
                    let (lhs, rhs) = (x, y);
                    match op {
                        Ok(k) => me.bin(k, x, y, res),
                        Err(0) => me.val(FAddOp::DIALECT, FAddOp::NAME, FAddOp { lhs, rhs, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                        Err(1) => me.val(FSubOp::DIALECT, FSubOp::NAME, FSubOp { lhs, rhs, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                        Err(2) => me.val(FMulOp::DIALECT, FMulOp::NAME, FMulOp { lhs, rhs, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                        Err(3) => me.val(FDivOp::DIALECT, FDivOp::NAME, FDivOp { lhs, rhs, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                        Err(_) => me.val(FRemOp::DIALECT, FRemOp::NAME, FRemOp { lhs, rhs, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                    }
                };
                let compare = |me: &mut Self, c: Result<P, FCmpPredicate>, x: ValueId, y: ValueId, res: Type<'static>| -> ValueId {
                    match c {
                        Ok(p) => me.val(ICmpOp::DIALECT, ICmpOp::NAME, ICmpOp { lhs: x, rhs: y, predicate: p, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                        Err(p) => me.val(FCmpOp::DIALECT, FCmpOp::NAME, FCmpOp { lhs: x, rhs: y, predicate: p, res: me.ssa.interners().legacy_ty(&res), ..Default::default() }.state(me.ssa.interners())),
                    }
                };
                if same_width && vop.is_some_and(|v| self.vec_op(v, n, s, &t)) {
                    let w = self.neon_lanes(s);
                    let vt = Self::vec_ty(w, &t);
                    let (va, vb) = (self.vloads(a, n, s, &t), self.vloads(b, n, s, &t));
                    let mut segs = Vec::with_capacity(va.len());
                    let mut rs = s;
                    for (va, vb) in va.into_iter().zip(vb) {
                        segs.push(match (cmp_of, dscalar) {
                            (Some(c), Some(ds)) => {
                                rs = ds;
                                let dt = self.mem_ty(ds)?;
                                let c = compare(self, c, va, vb, Self::vec_ty(w, &i1));
                                self.val(SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: c, res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, &dt)), ..Default::default() }.state(self.ssa.interners()))
                            }
                            _ => arith(self, op.ok_or_else(Uncovered::any)?, va, vb, vt.clone()),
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
                            let c = compare(self, c, x, y, i1.clone());
                            self.val(SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: c, res: self.ssa.interners().legacy_ty(&dt), ..Default::default() }.state(self.ssa.interners()))
                        }
                        None => arith(self, op.ok_or_else(Uncovered::any)?, x, y, t.clone()),
                    };
                    vals.push(v);
                }
                out(self, vals)
            }
            "simd_neg" | "simd_fabs" | "simd_fsqrt" => {
                let (a, n, s, et) = self.simd_arg(&args[0].node, false)?;
                let t = self.mem_ty(s)?;
                let float = et.is_floating_point();
                if name == "simd_neg" && self.vec_op(if float { VecOp::FNeg } else { VecOp::Sub }, n, s, &t) {
                    let vt = Self::vec_ty(self.neon_lanes(s), &t);
                    let mut segs = self.vloads(a, n, s, &t);
                    for x in &mut segs {
                        *x = if float {
                            self.val(FNegOp::DIALECT, FNegOp::NAME, FNegOp { operand: *x, res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()))
                        } else {
                            let z = self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()));
                            self.bin(Bin::Sub, z, *x, vt.clone())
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
                        ("simd_neg", true) => self.val(FNegOp::DIALECT, FNegOp::NAME, FNegOp { operand: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                        ("simd_neg", false) => {
                            let z = self.int_const(&t, 0);
                            self.bin(Bin::Sub, z, x, t.clone())
                        }
                        ("simd_fabs", true) => self.val(FAbsOp::DIALECT, FAbsOp::NAME, FAbsOp { in_: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                        ("simd_fsqrt", true) => self.val(SqrtOp::DIALECT, SqrtOp::NAME, SqrtOp { in_: x, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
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
                if self.vec_op(VecOp::ICmp, n, ms, &mt) && self.vec_op(VecOp::Select, n, s, &t) && ms.size(&self.cx) == s.size(&self.cx) {
                    let w = self.neon_lanes(s);
                    let (mvt, vt) = (Self::vec_ty(w, &mt), Self::vec_ty(w, &t));
                    let k = self.vloads(m, n, ms, &mt);
                    let x = self.vloads(a, n, s, &t);
                    let y = self.vloads(b, n, s, &t);
                    let z = self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&mvt), ..Default::default() }.state(self.ssa.interners()));
                    let mut segs = Vec::with_capacity(k.len());
                    for ((k, x), y) in k.into_iter().zip(x).zip(y) {
                        let c = self.val(ICmpOp::DIALECT, ICmpOp::NAME, ICmpOp { lhs: k, rhs: z, predicate: P::Ne, res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, &i1)), ..Default::default() }.state(self.ssa.interners()));
                        segs.push(self.select(c, x, y, vt.clone()));
                    }
                    if let Some(d) = daddr {
                        self.vstores(&segs, d, n, s);
                    }
                    return Ok(true);
                }
                let zero = self.int_const(&mt, 0);
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let k = self.lane(m, ms, i)?;
                    let x = self.lane(a, s, i)?;
                    let y = self.lane(b, s, i)?;
                    let c = self.icmp(P::Ne, k, zero);
                    vals.push(self.select(c, x, y, t.clone()));
                }
                out(self, vals)
            }
            "simd_bitmask" => {
                let (a, n, s, _) = self.simd_arg(&args[0].node, true)?;
                let t = self.mem_ty(s)?;
                let Repr::Scalar(ds) = self.repr(dl) else { return Err(Uncovered::any()) };
                let dt = self.mem_ty(ds)?;
                if self.vec_op(VecOp::MaskBits, n, s, &t) && self.vec_op(VecOp::Load, n, s, &t) && let Type::Integer { width: dw, .. } = dt {
                    // 各道的符号位：`icmp slt v, 0` 再 `bitcast <w x i1>` 成 `i<w>`（同 LLVM 的 movmsk 形式）；64 位向量读进来
                    // 高半是 0，多出的位也是 0
                    let w = self.neon_lanes(s);
                    let segs = self.vloads(a, n, s, &t);
                    let z = self.val(ZeroOp::DIALECT, ZeroOp::NAME, ZeroOp { res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, &t)), ..Default::default() }.state(self.ssa.interners()));
                    let mt = Type::int(w as u32);
                    // 分段的：第 i 段的掩码左移 i·w 位拼起来
                    let mut acc: Option<ValueId> = None;
                    for (i, v) in segs.into_iter().enumerate() {
                        let c = self.val(ICmpOp::DIALECT, ICmpOp::NAME, ICmpOp { lhs: v, rhs: z, predicate: P::Slt, res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, &i1)), ..Default::default() }.state(self.ssa.interners()));
                        let m = self.val(BitcastOp::DIALECT, BitcastOp::NAME, BitcastOp { arg: c, res: self.ssa.interners().legacy_ty(&mt), ..Default::default() }.state(self.ssa.interners()));
                        let m = if u64::from(dw) == w { m } else { self.int_resize(m, &mt, &dt, false) };
                        acc = Some(match acc {
                            None => m,
                            Some(lo) => {
                                let k = self.int_const(&dt, i128::from(i as u64 * w));
                                let hi = self.bin(Bin::Shl, m, k, dt.clone());
                                self.bin(Bin::Or, lo, hi, dt.clone())
                            }
                        });
                    }
                    self.store(V::Imm(acc.ok_or_else(Uncovered::any)?), daddr, dl)?;
                    return Ok(true);
                }
                let zero = self.int_const(&t, 0);
                let mut acc = self.int_const(&dt, 0);
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let c = self.icmp(P::Slt, x, zero);
                    let b = self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: c, res: self.ssa.interners().legacy_ty(&dt), ..Default::default() }.state(self.ssa.interners()));
                    let k = self.int_const(&dt, i128::from(i as u32));
                    let b = self.bin(Bin::Shl, b, k, dt.clone());
                    acc = self.bin(Bin::Or, acc, b, dt.clone());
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
                    acc = self.bin(op, acc, x, t.clone());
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
                if !fl && self.vec_op(VecOp::Reduce(red), n, s, &t) && n == self.neon_lanes(s) {
                    let v = self.vload(a, n, s, &t);
                    let r = match kind {
                        0 => self.val(VectorReduceMulOp::DIALECT, VectorReduceMulOp::NAME, VectorReduceMulOp { in_: v, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                        3 => self.val(VectorReduceSMaxOp::DIALECT, VectorReduceSMaxOp::NAME, VectorReduceSMaxOp { in_: v, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                        4 => self.val(VectorReduceSMinOp::DIALECT, VectorReduceSMinOp::NAME, VectorReduceSMinOp { in_: v, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                        5 => self.val(VectorReduceUMaxOp::DIALECT, VectorReduceUMaxOp::NAME, VectorReduceUMaxOp { in_: v, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                        _ => self.val(VectorReduceUMinOp::DIALECT, VectorReduceUMinOp::NAME, VectorReduceUMinOp { in_: v, res: self.ssa.interners().legacy_ty(&t), ..Default::default() }.state(self.ssa.interners())),
                    };
                    self.store(V::Imm(r), daddr, dl)?;
                    return Ok(true);
                }
                let ordered = name == "simd_reduce_mul_ordered";
                let mut acc = if ordered { self.imm(&args[1].node)? } else { self.lane(a, s, 0)? };
                for i in u64::from(!ordered)..n {
                    let x = self.lane(a, s, i)?;
                    let (lhs, rhs, res) = (acc, x, t.clone());
                    acc = match (kind, fl) {
                        (0, true) => self.val(FMulOp::DIALECT, FMulOp::NAME, FMulOp { lhs, rhs, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
                        (0, false) => self.bin(Bin::Mul, acc, x, res),
                        (1, _) => self.val(MaxNumOp::DIALECT, MaxNumOp::NAME, MaxNumOp { a: acc, b: x, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
                        (2, _) => self.val(MinNumOp::DIALECT, MinNumOp::NAME, MinNumOp { a: acc, b: x, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
                        (3, _) => self.val(SMaxOp::DIALECT, SMaxOp::NAME, SMaxOp { a: acc, b: x, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
                        (4, _) => self.val(SMinOp::DIALECT, SMinOp::NAME, SMinOp { a: acc, b: x, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
                        (5, _) => self.val(UMaxOp::DIALECT, UMaxOp::NAME, UMaxOp { a: acc, b: x, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
                        _ => self.val(UMinOp::DIALECT, UMinOp::NAME, UMinOp { a: acc, b: x, res: self.ssa.interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.interners())),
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
                if n.max(m) <= self.neon_lanes(s).max(1) && self.vec_op(VecOp::Shuffle, n, s, &t) && self.vec_op(VecOp::Shuffle, m, s, &t) && let Some(idx) = self.const_u32s(&args[2].node) {
                    let w = self.neon_lanes(s);
                    let va = self.vload(a, n, s, &t);
                    let vb = self.vload(b, n, s, &t);
                    let mut mask: Vec<i128> = idx.iter().map(|&k| u64::from(k)).map(|k| if k < n { k } else { w + k - n }).map(i128::from).collect();
                    let filled = mask.len() as u64;
                    mask.extend((filled..w).map(i128::from));
                    let r = self.val(ShuffleVectorOp::DIALECT, ShuffleVectorOp::NAME, ShuffleVectorOp { v1: va, v2: vb, mask: build::dense_array(32, &mask), res: self.ssa.interners().legacy_ty(&Self::vec_ty(w, &t)), ..Default::default() }.state(self.ssa.interners()));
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
                let nn = self.int_const(&isz, i128::from(n));
                let mut vals = Vec::with_capacity(m as usize);
                for i in 0..m {
                    let ka = self.gep_in(self.cur, idx, 4 * i);
                    let k = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr: ka, res: mliruno::context::Ty::I32, ..Default::default() }.state(self.ssa.interners()));
                    let k = self.int_resize(k, &Type::int(32), &isz, false);
                    let c = self.icmp(P::Ult, k, nn);
                    let base = self.select(c, a, b, build::ptr());
                    let k2 = self.bin(Bin::Sub, k, nn, isz.clone());
                    let off = self.select(c, k, k2, isz.clone());
                    let at = self.gep_dyn(base, off, sz, GEP_INBOUNDS_NUW);
                    vals.push(self.load_scalar(at, s)?);
                }
                out(self, vals)
            }
            "simd_reduce_all" | "simd_reduce_any" => {
                let (a, n, s, _) = self.simd_arg(&args[0].node, true)?;
                let t = self.mem_ty(s)?;
                let zero = self.int_const(&t, 0);
                let all = name == "simd_reduce_all";
                let mut acc = self.val(ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: Attribute::Bool(all), res: self.ssa.interners().legacy_ty(&i1), ..Default::default() }.state(self.ssa.interners()));
                for i in 0..n {
                    let x = self.lane(a, s, i)?;
                    let c = self.icmp(P::Ne, x, zero);
                    acc = self.bin(if all { Bin::And } else { Bin::Or }, acc, c, i1.clone());
                }
                self.store(V::Imm(acc), daddr, dl)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// memcmp(a, b, n) → i32（同 function.rs 里 raw_eq / compare_bytes 的调用：不展开成 invoke）
    fn memcmp(&mut self, a: ValueId, b: ValueId, n: ValueId) -> ValueId {
        let tys = [build::ptr(), build::ptr(), self.cx.isize_ty()];
        self.declare("memcmp", &tys, Some(&Type::int(32)));
        let c = CallOp { callee_operands: vec![a, b, n], callee: Some(sym_attr("memcmp")), op_bundle_sizes: build::dense_array(32, &[]), result: vec![mliruno::context::Ty::I32], ..Default::default() };
        self.val(CallOp::DIALECT, CallOp::NAME, c.state(self.ssa.interners()))
    }

    /// 同 function.rs 的 `volatile_load`
    fn volatile_load(&mut self, addr: ValueId, s: Scalar) -> C<ValueId> {
        let mt = self.mem_ty(s)?;
        let v = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr, volatile_: true, res: self.ssa.interners().legacy_ty(&mt), ..Default::default() }.state(self.ssa.interners()));
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.val(TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: v, res: mliruno::context::Ty::I1, ..Default::default() }.state(self.ssa.interners())))
        } else {
            Ok(v)
        }
    }

    /// 同 function.rs 的 `volatile_store`
    fn volatile_store(&mut self, v: ValueId, addr: ValueId, s: Scalar) -> C<()> {
        self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) { self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: v, res: mliruno::context::Ty::I8, ..Default::default() }.state(self.ssa.interners())) } else { v };
        self.push(StoreOp::DIALECT, StoreOp::NAME, StoreOp { value: v, addr, volatile_: true, ..Default::default() }.state(self.ssa.interners()));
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
                let t = self.alloca_of(Type::int(8), l.size.bytes(), l.align.bytes());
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
            let b = if t == Type::int(1) { self.val(ZExtOp::DIALECT, ZExtOp::NAME, ZExtOp { arg: x, res: mliruno::context::Ty::I8, ..Default::default() }.state(self.ssa.interners())) } else { x };
            let k = self.int_const(&isz, i128::from(n));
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
        let zero = self.int_const(&isz, 0);
        let end = self.int_const(&isz, i128::from(n));
        let one = self.int_const(&isz, 1);
        let start = self.cur;
        let head = self.split();
        self.cur = head;
        let body = self.split();
        self.cur = body;
        let done = self.split();
        self.cur = start;
        let h_ty = self.ssa.interners().legacy_ty(&isz);
        let i = self.ssa.block_mut(head).insert_arg(0, h_ty, None);
        self.push(BrOp::DIALECT, BrOp::NAME, BrOp { dest: head, dest_operands: vec![zero], ..Default::default() }.state(self.ssa.interners()));
        self.cur = head;
        let c = self.icmp(ICmpPredicate::Ult, i, end);
        self.push(CondBrOp::DIALECT, CondBrOp::NAME, CondBrOp { condition: c, true_dest: body, false_dest: done, ..Default::default() }.state(self.ssa.interners()));
        self.cur = body;
        let a = self.gep_dyn(addr, i, esz, GEP_INBOUNDS_NUW);
        self.store(v, Some(a), el)?;
        let i1 = self.bin(Bin::Add, i, one, isz);
        self.push(BrOp::DIALECT, BrOp::NAME, BrOp { dest: head, dest_operands: vec![i1], ..Default::default() }.state(self.ssa.interners()));
        self.cur = done;
        Ok(())
    }

    fn br(&mut self, bb: BasicBlock) {
        let dest = self.blocks[bb.as_usize()];
        self.push(BrOp::DIALECT, BrOp::NAME, BrOp { dest, ..Default::default() }.state(self.ssa.interners()));
    }

    /// 同 function.rs 的 `ret`（外部调用约定的短向量除外：那种函数整个没覆盖）
    fn ret(&mut self) -> C<()> {
        let l = self.layout(self.local_ty(mir::RETURN_PLACE));
        match self.repr(l) {
            Repr::Mem if self.foreign && self.c_vec(l) => {
                let addr = self.locals[0].expect("返回值有地址");
                let vt = self.c_vec_ty(l)?;
                let v = self.val(LoadOp::DIALECT, LoadOp::NAME, LoadOp { addr, res: self.ssa.interners().legacy_ty(&vt), ..Default::default() }.state(self.ssa.interners()));
                self.push(ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: vec![v], ..Default::default() }.state(self.ssa.interners()));
            }
            Repr::Zst | Repr::Mem => {
                self.push(ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp::default().state(self.ssa.interners()));
            }
            Repr::Scalar(s) => {
                let addr = self.locals[0].expect("返回值有地址");
                let v = self.load_scalar(addr, s)?;
                self.push(ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: vec![v], ..Default::default() }.state(self.ssa.interners()));
            }
            Repr::Pair(a, b, _) => {
                let addr = self.locals[0];
                let V::Pair(x, y) = self.load(addr, l)? else { return Err(Uncovered::any()) };
                let st = build::pair(&self.imm_ty(a)?, &self.imm_ty(b)?);
                let u = self.val(UndefOp::DIALECT, UndefOp::NAME, UndefOp { res: self.ssa.interners().legacy_ty(&st), ..Default::default() }.state(self.ssa.interners()));
                let u = self.val(InsertValueOp::DIALECT, InsertValueOp::NAME, InsertValueOp { container: u, value: x, position: build::dense_array(64, &[0]), res: self.ssa.interners().legacy_ty(&st), ..Default::default() }.state(self.ssa.interners()));
                let u = self.val(InsertValueOp::DIALECT, InsertValueOp::NAME, InsertValueOp { container: u, value: y, position: build::dense_array(64, &[1]), res: self.ssa.interners().legacy_ty(&st), ..Default::default() }.state(self.ssa.interners()));
                self.push(ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: vec![u], ..Default::default() }.state(self.ssa.interners()));
            }
        }
        Ok(())
    }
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
