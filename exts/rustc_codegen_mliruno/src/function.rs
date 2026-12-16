//! 单个函数：MIR → llvm 方言文本。
//!
//! 做法尽量简单、先求对：
//! - 每个非 ZST 的局部变量在入口块 alloca 一块字节内存（按布局的大小、对齐），读写都走 load/store；
//!   块之间不传值，所以 MIR 的基本块直接对应 llvm 方言的块、没有块参数。
//! - 投影按字节偏移 `getelementptr`；聚合值的拷贝用 `llvm.intr.memcpy`。
//! - 调用约定（只在本后端内部自洽）：ZST 参数不传；标量传一个值；标量对传两个值；
//!   其余按指针传。返回值：标量直接返回；标量对返回 `!llvm.struct<(a, b)>`；其余经首个指针参数（sret）返回。
//! - `Assert` 失败同 cg_ssa 调 panic 语言项（带调用位置）；`#[track_caller]` 函数多一个隐式的最后形参（调用位置）。

use std::fmt::Write as _;

use rustc_abi::{BackendRepr, FieldIdx, Primitive, Scalar, Size, TagEncoding, VariantIdx, Variants};
use rustc_middle::mir::interpret::{AllocError, AllocId, Scalar as ConstScalar, alloc_range};
use rustc_middle::mir::ConstValue;
use rustc_middle::mir::{
    self, AggregateKind, BasicBlock, BinOp, Body, CastKind, Local, NonDivergingIntrinsic, Operand, Place, PlaceElem, ProjectionElem, Rvalue,
    StatementKind, TerminatorKind, UnOp,
};
use rustc_middle::ty::layout::{HasTypingEnv, LayoutOf, TyAndLayout};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{self, Instance, InstanceKind, Ty, TypeFoldable};
use rustc_span::Span;

mod asm;
mod llvm_intr;

pub(crate) use asm::{GP_POOL, Reg, constraint, is_empty_template, named, spell};

use crate::cx::Cx;
use crate::globals::{Target, Unit, func_decl, func_head_with, sret_attrs, symbol_ref};

/// 遇到还没支持的 MIR 构造：报错位置与说明
pub(crate) struct Unsupported(pub(crate) Span, pub(crate) String);

type R<T> = Result<T, Unsupported>;

/// 一个值：按布局分成四种
#[derive(Clone)]
enum Val {
    Zst,
    Imm(String),
    Pair(String, String),
    /// 内存里的值（布局既非标量也非标量对），记它的地址
    Mem(String),
}

/// 布局的表示方式
#[derive(Clone, Copy)]
enum Repr {
    Zst,
    Scalar(Scalar),
    Pair(Scalar, Scalar, Size),
    Mem,
}

/// 一个位置：地址（ZST 没有地址）与不定长类型的元数据（切片长度等）
struct PlaceVal {
    addr: Option<String>,
    meta: Option<String>,
}

pub(crate) struct FnCx<'a, 'tcx> {
    cx: Cx<'tcx>,
    instance: Instance<'tcx>,
    mir: &'tcx Body<'tcx>,
    unit: &'a mut Unit<'tcx>,
    /// 入口块（alloca 与形参落地）
    entry: String,
    /// MIR 基本块
    body: String,
    next: usize,
    locals: Vec<Option<String>>,
    span: Span,
    /// 当前语句 / 终结符的源信息（求 `#[track_caller]` 的调用位置用）
    si: mir::SourceInfo,
    /// `#[track_caller]` 函数的隐式最后一个形参：调用位置 `&'static Location`
    caller_location: Option<String>,
    /// 生成展开：可能展开且要清理的调用发成 `llvm.invoke`，落地块里 `llvm.landingpad`（SPEC 12.22）
    unwind: bool,
    /// 当前终结符的调用展开到的落地块标签（[`Self::emit_call`] 取走）
    pad: Option<String>,
    /// 要生成的落地块（每个调用点一个：落地块只有那一个 invoke 作前驱，SPEC 12.22 与后端的约定）：
    /// （标签, 去的 MIR 清理块编号；`None` 为"展开到这里就中止"，`Some(true)` 表示清理中又展开）
    pads: Vec<(String, Result<usize, bool>)>,
    /// 落地块拿到的异常的存放处：（异常对象指针, 选择子）分两个标量槽存，`UnwindResume` 取回再拼成
    /// `!llvm.struct<(ptr, i32)>`（整个结构体一个槽时 mem2reg 会提升出结构体的块参数，后端放不进寄存器）
    eh_slot: Option<(String, String)>,
    /// 用到了展开（落地块或 catch_unwind）：函数带 personality
    personality: bool,
    /// 冷的 MIR 块（[`cold_blocks`]）：两个去向冷热不同的条件跳转带 branch_weights
    cold: Vec<bool>,
}

/// 冷的 MIR 块（同 cg_ssa 的 `find_cold_blocks`）：以调用 `#[cold]` 函数（含 `core::hint::cold_path` / `intrinsics::cold_path`，
/// likely / unlikely 由它写成）或 `unreachable` 结束的块，以及后继都冷（至少一个）的块；按后序从后往前推
pub(crate) fn cold_blocks<'tcx>(tcx: ty::TyCtxt<'tcx>, mir: &'tcx Body<'tcx>) -> Vec<bool> {
    let mut cold = vec![false; mir.basic_blocks.len()];
    for (bb, data) in mir::traversal::postorder(mir) {
        let t = &data.terminator;
        match &t.kind {
            TerminatorKind::Call { func, .. } | TerminatorKind::TailCall { func, .. }
                if let ty::FnDef(def_id, _) = *func.ty(&mir.local_decls, tcx).kind()
                    && tcx.codegen_fn_attrs(def_id).flags.contains(rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags::COLD) =>
            {
                cold[bb.as_usize()] = true;
                continue;
            }
            TerminatorKind::Unreachable => {
                cold[bb.as_usize()] = true;
                continue;
            }
            _ => {}
        }
        let mut succ = t.successors();
        if let Some(first) = succ.next()
            && cold[first.as_usize()]
            && succ.all(|s| cold[s.as_usize()])
        {
            cold[bb.as_usize()] = true;
        }
    }
    cold
}

/// unsize 的源与目标的被指向类型（同 cg_ssa 的 `unsize_ptr`）：指针（`&T`、`*T`、`Box<T>`）直接取；
/// 同一个结构体（`Arc<T>` → `Arc<dyn Tr>`、`NonNull<T>` …）沿唯一的非 ZST 字段往下找，它的值的表示与那个字段相同；
/// 模式类型剥掉模式
pub(crate) fn unsize_pointees<'tcx>(cx: Cx<'tcx>, from: Ty<'tcx>, to: Ty<'tcx>) -> Option<(Ty<'tcx>, Ty<'tcx>)> {
    if let (Some(src), Some(dst)) = (from.builtin_deref(true), to.builtin_deref(true)) {
        return Some((src, dst));
    }
    // 模式类型（`NonNull` 的字段 `pattern_type!(*const T is !null)`）：值的表示同里面的类型
    if let (ty::Pat(a, _), ty::Pat(b, _)) = (from.kind(), to.kind()) {
        return unsize_pointees(cx, *a, *b);
    }
    let (ty::Adt(a, args_a), ty::Adt(b, args_b)) = (from.kind(), to.kind()) else { return None };
    if a != b || !a.is_struct() {
        return None;
    }
    let tcx = cx.tcx;
let env = cx.typing_env();
    let mut found = None;
    for f in a.non_enum_variant().fields.iter() {
        let fa = tcx.normalize_erasing_regions(env, f.ty(tcx, *args_a));
        if cx.layout_of(fa).is_zst() {
            continue;
        }
        // 只能有一个非 ZST 字段（CoerceUnsized 的要求）
        if found.is_some() {
            return None;
        }
        found = Some((fa, tcx.normalize_erasing_regions(env, f.ty(tcx, *args_b))));
    }
    let (fa, fb) = found?;
    unsize_pointees(cx, fa, fb)
}

/// 函数类型 `fty` 的调用约定不是 Rust 内部的（`extern "C"` 等）
pub(crate) fn foreign_abi<'tcx>(cx: Cx<'tcx>, fty: Ty<'tcx>) -> bool {
    use rustc_abi::ExternAbi;
    matches!(fty.kind(), ty::FnDef(..) | ty::FnPtr(..)) && !matches!(fty.fn_sig(cx.tcx).abi(), ExternAbi::Rust | ExternAbi::RustCall | ExternAbi::RustCold)
}

/// 两个去向冷热不同时的 `weights([真去向, 假去向])`（同 cg_llvm 的 llvm.expect，LLVM 降成 2000 : 1；
/// 73 的选指令带到机器跳转、BlockFreq 读它）
fn weights(true_cold: bool, false_cold: bool) -> &'static str {
    if true_cold == false_cold {
        return "";
    }
    if true_cold { " weights([1, 2000])" } else { " weights([2000, 1])" }
}

impl<'a, 'tcx> FnCx<'a, 'tcx> {
    /// `unwind`：生成展开（后端认得、panic 策略是展开）；不生成时调用都是 `llvm.call`、catch_unwind 恒返回 0
    pub(crate) fn new(cx: Cx<'tcx>, instance: Instance<'tcx>, unit: &'a mut Unit<'tcx>, unwind: bool) -> Self {
        let mir = cx.tcx.instance_mir(instance.def);
        FnCx {
            cx,
            instance,
            mir,
            unit,
            entry: String::new(),
            body: String::new(),
            next: 0,
            locals: vec![None; mir.local_decls.len()],
            span: mir.span,
            si: mir::SourceInfo::outermost(mir.span),
            caller_location: None,
            unwind,
            pad: None,
            pads: Vec::new(),
            eh_slot: None,
            personality: false,
            cold: cold_blocks(cx.tcx, mir),
        }
    }

    /// 翻译整个函数，返回 `llvm.func` 文本
    pub(crate) fn translate(mut self, symbol: &str, internal: bool) -> R<String> {
        let ret = self.layout(self.local_ty(mir::RETURN_PLACE));
        let mut params: Vec<(String, String)> = Vec::new();
        // 形参名 → 它的 `arg_attrs` 字典（引用类型的形参，见 `ref_attrs`）
        let mut attrs: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let foreign = self.self_foreign();
        let ret_ty = match self.repr(ret) {
            Repr::Zst => None,
            Repr::Scalar(s) => Some(self.imm_ty(s)?),
            Repr::Pair(a, b, _) => Some(format!("!llvm.struct<({}, {})>", self.imm_ty(a)?, self.imm_ty(b)?)),
            Repr::Mem if foreign && self.c_vec(ret).is_some() => self.c_vec(ret),
            Repr::Mem => {
                params.push(("%sret".to_string(), "!llvm.ptr".to_string()));
                self.locals[mir::RETURN_PLACE.as_usize()] = Some("%sret".into());
                None
            }
        };
        if ret_ty.is_some() {
            self.alloca_local(mir::RETURN_PLACE, ret);
        }
        for (i, local) in self.mir.args_iter().enumerate() {
            let l = self.layout(self.local_ty(local));
            // rust-call（如 `FnOnce::call_once` 的 shim）：调用方把最后的元组拆成各字段传，这里拼回局部变量
            if self.mir.spread_arg == Some(local) {
                let addr = self.alloca_local(local, l);
                let saved = std::mem::take(&mut self.body);
                for j in 0..l.fields.count() {
                    let fl = l.field(&self.cx, j);
                    let at = self.gep(&addr, l.fields.offset(j).bytes());
                    let v = self.param(&mut params, format!("%arg{i}_{j}"), fl)?;
                    self.store(v, Some(&at), fl)?;
                }
                let code = std::mem::replace(&mut self.body, saved);
                self.entry.push_str(&code);
                continue;
            }
            match self.repr(l) {
                Repr::Zst => {}
                Repr::Scalar(s) => {
                    let p = format!("%arg{i}");
                    if let Some(d) = self.ref_attrs(self.local_ty(local), true) {
                        attrs.insert(p.clone(), d);
                    }
                    params.push((p.clone(), self.imm_ty(s)?));
                    let addr = self.alloca_local(local, l);
                    let mut entry = std::mem::take(&mut self.entry);
                    self.store_scalar_to(&mut entry, &p, &addr, s)?;
                    self.entry = entry;
                }
                Repr::Pair(a, b, off) => {
                    let (p0, p1) = (format!("%arg{i}a"), format!("%arg{i}b"));
                    // 宽引用（`&[T]` / `&str` / `&dyn Tr`）：数据指针同细引用，只是没有 dereferenceable
                    if let Some(d) = self.ref_attrs(self.local_ty(local), false) {
                        attrs.insert(p0.clone(), d);
                    }
                    params.push((p0.clone(), self.imm_ty(a)?));
                    params.push((p1.clone(), self.imm_ty(b)?));
                    let addr = self.alloca_local(local, l);
                    let mut entry = std::mem::take(&mut self.entry);
                    self.store_scalar_to(&mut entry, &p0, &addr, a)?;
                    let hi = self.gep_to(&mut entry, &addr, off.bytes());
                    self.store_scalar_to(&mut entry, &p1, &hi, b)?;
                    self.entry = entry;
                }
                Repr::Mem if foreign && let Some(vt) = self.c_vec(l) => {
                    // 外部调用约定的短向量：按值在向量寄存器里传进来，存进本地变量
                    let p = format!("%arg{i}");
                    params.push((p.clone(), vt.clone()));
                    let addr = self.alloca_local(local, l);
                    let _ = writeln!(self.entry, "  llvm.store {p}, {addr} : {vt}, !llvm.ptr");
                }
                Repr::Mem => {
                    let p = format!("%arg{i}");
                    // 试验开关 MLIRUNO_EXP_INDNOALIAS（默认关）：按内存传的形参标 noalias（同 cg_llvm）。调用方传的总是只给这次调用的
                    // 内存：call() 里 Val::Mem 实参一律先复制进新的临时槽；MLIRUNO_EXP_MOVEARG 下 Move 的本地变量直接传地址，
                    // MIR 保证之后不再用它，同样只归被调方
                    if std::env::var_os("MLIRUNO_EXP_INDNOALIAS").is_some() && l.size.bytes() > 0 {
                        attrs.insert(p.clone(), format!("{{llvm.noalias, llvm.nonnull, llvm.noundef, llvm.align = {} : i64, llvm.dereferenceable = {} : i64}}", l.align.bytes(), l.size.bytes()));
                    }
                    params.push((p.clone(), "!llvm.ptr".to_string()));
                    self.locals[local.as_usize()] = Some(p);
                }
            }
        }
        if self.instance.def.requires_caller_location(self.cx.tcx) {
            params.push(("%caller_location".to_string(), "!llvm.ptr".to_string()));
            self.caller_location = Some("%caller_location".into());
        }
        for local in self.mir.vars_and_temps_iter() {
            let l = self.layout(self.local_ty(local));
            if !l.is_zst() {
                self.alloca_local(local, l);
            }
        }
        // 同 rustc 自己的代码生成：单态化后按常量分支走不到的块不翻译（其中可能调用没被收集的单态项），只留 `unreachable`
        let reachable = mir::traversal::mono_reachable_as_bitset(self.mir, self.cx.tcx, self.instance);
        for (bb, data) in self.mir.basic_blocks.iter_enumerated() {
            let _ = writeln!(self.body, "^bb{}:", bb.as_usize());
            if !reachable.contains(bb) {
                self.body.push_str("  llvm.unreachable\n");
                continue;
            }
            for stmt in &data.statements {
                self.span = stmt.source_info.span;
                self.si = stmt.source_info;
                self.statement(&stmt.kind).map_err(|Unsupported(sp, m)| Unsupported(sp, format!("{m}（MIR：`{:?}`）", stmt.kind)))?;
            }
            let term = &data.terminator;
            self.span = term.source_info.span;
            self.si = term.source_info;
            self.terminator(&term.kind)?;
        }
        self.landing_pads()?;

        let args: Vec<String> = params.iter().map(|(n, t)| format!("{n}: {t}")).collect();
        // 外部调用约定的短向量在寄存器里返回（`ret_ty` 有值），不经 sret
        let sret = (matches!(self.repr(ret), Repr::Mem) && ret_ty.is_none()).then(|| ret.size.bytes());
        let arg_attrs = if attrs.is_empty() {
            String::new()
        } else {
            let ds: Vec<String> = params
                .iter()
                .map(|(n, _)| match (n.as_str(), sret) {
                    ("%sret", Some(size)) => format!("{{llvm.sret = !llvm.array<{size} x i8>}}"),
                    _ => attrs.get(n).cloned().unwrap_or_else(|| "{}".to_string()),
                })
                .collect();
            format!("arg_attrs = [{}], ", ds.join(", "))
        };
        let tys: Vec<String> = params.into_iter().map(|(_, t)| t).collect();
        // `#[inline(never)]` / `#[inline(always)]` / `#[inline]`：给内联 pass 看（同 rustc_codegen_llvm 的 noinline / alwaysinline / inlinehint）
        let inline = match self.cx.tcx.codegen_instance_attrs(self.instance.def).inline {
            rustc_attr_ir::InlineAttr::Never => "no_inline, ",
            rustc_attr_ir::InlineAttr::Always | rustc_attr_ir::InlineAttr::Force { .. } => "always_inline, ",
            rustc_attr_ir::InlineAttr::Hint => "inline_hint, ",
            rustc_attr_ir::InlineAttr::None => "",
        };
        // `#[cold]`：同 rustc_codegen_llvm 给函数加 cold；内联 pass 对它的调用点用低阈值（LLVM InlineCost 的 ColdThreshold）
        let cold = if self.cx.tcx.codegen_instance_attrs(self.instance.def).flags.contains(rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags::COLD) { "cold, " } else { "" };
        // 同 cg_ssa 的 `eh_personality`：有 eh_personality 语言项用它的符号，没有（std 不在本 crate 里标它）时 gnu 目标用
        // 外部的 `rust_eh_personality`
        let personality = if self.personality {
            let sym = match self.cx.tcx.lang_items().eh_personality() {
                Some(def_id) => self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string(),
                None => String::from("rust_eh_personality"),
            };
            self.declare(&sym, &[], Some("i32"));
            format!("personality = {}, ", symbol_ref(&sym))
        } else {
            String::new()
        };
        Ok(format!(
            "{} ({{\n^entry({}):\n{}  llvm.br ^bb0\n{}}}) : () -> ()\n",
            func_head_with(symbol, &tys, ret_ty.as_deref(), internal, if arg_attrs.is_empty() { sret } else { None }, &format!("{arg_attrs}{inline}{cold}{personality}")),
            args.join(", "),
            self.entry,
            self.body
        ))
    }

    // ---------- 展开（SPEC 12.22，同 rustc_codegen_ssa） ----------

    /// 调用展开时去的落地块（每个调用点新建一个）：要清理的存下异常进 MIR 清理块，要中止的调语言项函数；
    /// 不生成展开、或展开直接穿过本帧（`Continue`）、不会展开（`Unreachable`）时为 `None`
    fn landing(&mut self, a: &mir::UnwindAction) -> Option<String> {
        if !self.unwind {
            return None;
        }
        let to = match a {
            mir::UnwindAction::Cleanup(bb) => Ok(bb.as_usize()),
            mir::UnwindAction::Terminate(reason) => Err(matches!(reason, mir::UnwindTerminateReason::InCleanup)),
            mir::UnwindAction::Continue | mir::UnwindAction::Unreachable => return None,
        };
        let label = format!("^lp{}", self.pads.len());
        self.pads.push((label.clone(), to));
        Some(label)
    }

    /// 发出调用 `text`（[`call`] 给出的 `llvm.call` 通用形式）：当前终结符有落地块时改成 `llvm.invoke`，
    /// 正常出口是紧接着的新块。`ret`：有结果，返回它
    fn emit_call(&mut self, text: String, ret: bool) -> Option<String> {
        let Some(lp) = self.pad.take() else {
            return if ret {
                Some(self.emit(text))
            } else {
                self.emit_void(text);
                None
            };
        };
        let cont = format!("^cont{}", self.next);
        self.next += 1;
        let inv = to_invoke(&text, &cont, &lp);
        let r = if ret {
            Some(self.emit(inv))
        } else {
            self.emit_void(inv);
            None
        };
        let _ = writeln!(self.body, "{cont}:");
        r
    }

    /// 落地块拿到的异常的存放处：（指针槽, 选择子槽），入口块里分配，用到时才分配
    fn eh_slot(&mut self) -> (String, String) {
        if let Some(s) = &self.eh_slot {
            return s.clone();
        }
        let s = (self.alloca_of("!llvm.ptr", 1, 8), self.alloca_of("i32", 1, 4));
        self.eh_slot = Some(s.clone());
        s
    }

    /// 调展开中止的语言项函数（不会再展开），后面不可达
    fn terminate(&mut self, in_cleanup: bool) {
        use rustc_attr_ir::LangItem;
        let item = if in_cleanup { LangItem::PanicInCleanup } else { LangItem::PanicCannotUnwind };
        let def_id = self.cx.tcx.require_lang_item(item, self.span);
        let sym = self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string();
        self.declare(&sym, &[], None);
        self.emit_void(call(&Callee::Symbol(sym), &[], &[], None));
        self.emit_void("llvm.unreachable".into());
    }

    /// 生成用到的落地块：清理的存下异常再进 MIR 清理块，中止的调语言项函数
    fn landing_pads(&mut self) -> R<()> {
        if self.pads.is_empty() {
            return Ok(());
        }
        self.personality = true;
        for (label, to) in core::mem::take(&mut self.pads) {
            let _ = writeln!(self.body, "{label}:");
            let e = self.emit(format!("llvm.landingpad cleanup : {EH_TY}"));
            match to {
                Ok(bb) => {
                    let (ps, ss) = self.eh_slot();
                    let p = self.emit(extract(&e, 0, EH_TY));
                    let sel = self.emit(extract(&e, 1, EH_TY));
                    self.emit_void(format!("llvm.store {p}, {ps} : !llvm.ptr, !llvm.ptr"));
                    self.emit_void(format!("llvm.store {sel}, {ss} : i32, !llvm.ptr"));
                    self.emit_void(format!("llvm.br ^bb{bb}"));
                }
                Err(in_cleanup) => self.terminate(in_cleanup),
            }
        }
        Ok(())
    }

    // ---------- 基础设施 ----------

    /// 引用类型形参的 `arg_attrs` 字典（同 rustc 给 LLVM 的：`&T` 且 `T: Freeze` 为 noalias + readonly，`&mut T` 且
    /// `T: Unpin` 为 noalias；都有 nonnull、noundef、
    /// align，`sized` 时另有 dereferenceable）。
    /// 不是引用（含 `Box`、裸指针）返回 `None`。按内存传的形参不标：调用方可能直接传自己变量的地址
    fn ref_attrs(&self, ty: Ty<'tcx>, sized: bool) -> Option<String> {
        let ty::Ref(_, inner, m) = *ty.kind() else { return None };
        let tcx = self.cx.tcx;
        let env = self.cx.typing_env();
        let mut d: Vec<String> = Vec::new();
        // noalias 同 rustc：`&T` 且 `T: Freeze`（另有 readonly）、`&mut T` 且 `T: Unpin`。内联插的
        // `llvm.intr.experimental.noalias.scope.decl` 登记为无副作用，别名层（GVN / LICM）不把它当写
        match m {
            ty::Mutability::Not if inner.is_freeze(tcx, env) => d.extend(["llvm.noalias".into(), "llvm.readonly".into()]),
            ty::Mutability::Mut if inner.is_unpin(tcx, env) => d.push("llvm.noalias".into()),
            _ => {}
        }
        d.extend(["llvm.nonnull".into(), "llvm.noundef".into()]);
        // `dyn Tr` 的对齐在虚表里，布局给的 1 不算数，不标
        if !matches!(inner.kind(), ty::Dynamic(..)) {
            let l = self.layout(inner);
            d.push(format!("llvm.align = {} : i64", l.align.bytes()));
            if sized && l.is_sized() && l.size.bytes() > 0 {
                d.push(format!("llvm.dereferenceable = {} : i64", l.size.bytes()));
            }
        }
        Some(format!("{{{}}}", d.join(", ")))
    }

    /// 按调用约定为布局 `l` 的一个值添形参（名字以 `name` 开头），返回形参组成的值
    fn param(&mut self, params: &mut Vec<(String, String)>, name: String, l: TyAndLayout<'tcx>) -> R<Val> {
        Ok(match self.repr(l) {
            Repr::Zst => Val::Zst,
            Repr::Scalar(s) => {
                params.push((name.clone(), self.imm_ty(s)?));
                Val::Imm(name)
            }
            Repr::Pair(a, b, _) => {
                let (x, y) = (format!("{name}a"), format!("{name}b"));
                params.push((x.clone(), self.imm_ty(a)?));
                params.push((y.clone(), self.imm_ty(b)?));
                Val::Pair(x, y)
            }
            Repr::Mem => {
                params.push((name.clone(), "!llvm.ptr".to_string()));
                Val::Mem(name)
            }
        })
    }

    /// 元组值拆成各字段的值（rust-call 的实参）
    fn untuple(&mut self, v: Val, l: TyAndLayout<'tcx>) -> R<Vec<(Val, TyAndLayout<'tcx>)>> {
        let n = l.fields.count();
        if l.is_zst() {
            return Ok((0..n).map(|j| (Val::Zst, l.field(&self.cx, j))).collect());
        }
        let addr = match v {
            Val::Mem(a) => a,
            other => {
                let t = self.alloca(l.size.bytes(), l.align.bytes());
                self.store(other, Some(&t), l)?;
                t
            }
        };
        let mut out = Vec::with_capacity(n);
        for j in 0..n {
            let fl = l.field(&self.cx, j);
            let at = self.gep(&addr, l.fields.offset(j).bytes());
            out.push((self.load(Some(&at), fl)?, fl));
        }
        Ok(out)
    }

    fn unsupported<T>(&self, what: impl Into<String>) -> R<T> {
        Err(Unsupported(self.span, what.into()))
    }

    fn mono<T: TypeFoldable<ty::TyCtxt<'tcx>> + Copy>(&self, v: T) -> T {
        self.instance.instantiate_mir_and_normalize_erasing_regions(
            self.cx.tcx,
            self.cx.typing_env(),
            ty::EarlyBinder::bind(self.cx.tcx, v),
        )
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

    /// 按外部调用约定（非 Rust ABI）直接放在向量寄存器里传的值：aarch64 上 64 / 128 位的 SIMD 向量（AAPCS64 的短向量，
    /// `uint32x4_t` 之类在 v0–v7 / 返回在 v0），给出 llvm 向量类型。Rust ABI 内部照旧按内存传
    fn c_vec(&self, l: TyAndLayout<'tcx>) -> Option<String> {
        let BackendRepr::SimdVector { element, count } = l.backend_repr else { return None };
        if self.cx.tcx.sess.target.arch != rustc_target::spec::Arch::AArch64 || !matches!(l.size.bytes(), 8 | 16) {
            return None;
        }
        let t = self.cx.imm_ty(element)?;
        Some(format!("vector<{}x{t}>", count.as_u64()))
    }

    /// 函数类型 `fty` 的调用约定不是 Rust 内部的（`extern "C"` 等）
    fn foreign_abi(&self, fty: Ty<'tcx>) -> bool {
        foreign_abi(self.cx, fty)
    }

    /// 本函数是外部调用约定
    fn self_foreign(&self) -> bool {
        self.foreign_abi(self.instance.ty(self.cx.tcx, self.cx.typing_env()))
    }

    fn imm_ty(&self, s: Scalar) -> R<String> {
        // R39 过渡：函数体还是手拼文本，类型在这里转成文字；各段改成建 op 时直接用 Type
        match self.cx.imm_ty(s) {
            Some(t) => Ok(t.to_string()),
            None => self.unsupported("x87 浮点类型"),
        }
    }

    fn mem_ty(&self, s: Scalar) -> R<String> {
        match self.cx.mem_ty(s) {
            Some(t) => Ok(t.to_string()),
            None => self.unsupported("x87 浮点类型"),
        }
    }

    fn fresh(&mut self) -> String {
        self.next += 1;
        format!("%v{}", self.next)
    }

    /// 在函数体里发一条带结果的指令，返回结果名
    fn emit(&mut self, rhs: String) -> String {
        let v = self.fresh();
        let _ = writeln!(self.body, "  {v} = {rhs}");
        v
    }

    fn emit_void(&mut self, line: String) {
        let _ = writeln!(self.body, "  {line}");
    }

    /// 在入口块分配一块内存
    /// 在入口块分配 `count` 个 `elem`
    fn alloca_of(&mut self, elem: &str, count: u64, align: u64) -> String {
        let n = self.fresh();
        let p = self.fresh();
        let isz = self.cx.isize_ty().to_string();
        let _ = writeln!(self.entry, "  {n} = llvm.mlir.constant({count} : {isz}) : {isz}");
        let _ = writeln!(
            self.entry,
            "  {p} = \"llvm.alloca\"({n}) <{{alignment = {align} : i64, elem_type = {elem}}}> : ({isz}) -> !llvm.ptr"
        );
        p
    }

    /// 在入口块分配一块字节内存
    fn alloca(&mut self, size: u64, align: u64) -> String {
        self.alloca_of("i8", size, align)
    }

    /// 局部变量的内存：标量布局的按它在内存里的类型分配一个元素（mem2reg 能把它提升成 SSA 值），其余按字节
    fn alloca_local(&mut self, local: Local, l: TyAndLayout<'tcx>) -> String {
        let p = match self.repr(l) {
            Repr::Scalar(s) if let Some(t) = self.cx.mem_ty(s) => self.alloca_of(&t.to_string(), 1, l.align.bytes()),
            _ => self.alloca(l.size.bytes().max(1), l.align.bytes()),
        };
        self.locals[local.as_usize()] = Some(p.clone());
        p
    }

    fn int_const(&mut self, ty: &str, v: i128) -> String {
        self.emit(format!("llvm.mlir.constant({v} : {ty}) : {ty}"))
    }

    fn gep_to(&mut self, out: &mut String, addr: &str, off: u64) -> String {
        if off == 0 {
            return addr.to_string();
        }
        let v = self.fresh();
        let _ = writeln!(out, "  {v} = {}", gep_const(addr, off));
        v
    }

    fn gep(&mut self, addr: &str, off: u64) -> String {
        let mut body = std::mem::take(&mut self.body);
        let v = self.gep_to(&mut body, addr, off);
        self.body = body;
        v
    }

    fn store_scalar_to(&mut self, out: &mut String, v: &str, addr: &str, s: Scalar) -> R<()> {
        let mt = self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) {
            let w = self.fresh();
            let _ = writeln!(out, "  {w} = llvm.zext {v} : i1 to i8");
            w
        } else {
            v.to_string()
        };
        let _ = writeln!(out, "  llvm.store {v}, {addr} : {mt}, !llvm.ptr");
        Ok(())
    }

    fn store_scalar(&mut self, v: &str, addr: &str, s: Scalar) -> R<()> {
        let mut body = std::mem::take(&mut self.body);
        let r = self.store_scalar_to(&mut body, v, addr, s);
        self.body = body;
        r
    }

    fn load_scalar(&mut self, addr: &str, s: Scalar) -> R<String> {
        let mt = self.mem_ty(s)?;
        let v = self.emit(format!("llvm.load {addr} : !llvm.ptr -> {mt}"));
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.emit(format!("llvm.trunc {v} : i8 to i1")))
        } else {
            Ok(v)
        }
    }

    /// `volatile` 读一个标量（`bool` 在内存里是 `i8`）
    fn volatile_load(&mut self, addr: &str, s: Scalar) -> R<String> {
        let mt = self.mem_ty(s)?;
        let v = self.emit(format!("llvm.load volatile {addr} : !llvm.ptr -> {mt}"));
        if matches!(s.primitive(), Primitive::Bool) {
            Ok(self.emit(format!("llvm.trunc {v} : i8 to i1")))
        } else {
            Ok(v)
        }
    }

    /// `volatile` 写一个标量
    fn volatile_store(&mut self, v: &str, addr: &str, s: Scalar) -> R<()> {
        let mt = self.mem_ty(s)?;
        let v = if matches!(s.primitive(), Primitive::Bool) { self.emit(format!("llvm.zext {v} : i1 to i8")) } else { v.to_string() };
        self.emit_void(format!("llvm.store volatile {v}, {addr} : {mt}, !llvm.ptr"));
        Ok(())
    }

    fn memcpy(&mut self, dst: &str, src: &str, size: u64) {
        if size == 0 {
            return;
        }
        let isz = self.cx.isize_ty().to_string();
        let n = self.int_const(&isz, size as i128);
        self.memcpy_n(dst, src, &n);
    }

    /// 拷贝 `n`（指针宽度的整数值）个字节：`llvm.intr.memcpy`（同 cg_llvm 的 memcpy 内建）——中端（SROA、读写合并、别名层）
    /// 按内建认得它，选指令把常量长度的小复制展开成读写、其余下降成库调用 `memcpy`。原来直接发库调用，中端看不透：
    /// serde_json 的 BTreeMap<String, Value>::insert 每搬一个 32 字节的 Value 都是一次 bl memcpy（45 次，LLVM 0 次）
    fn memcpy_n(&mut self, dst: &str, src: &str, n: &str) {
        let isz = self.cx.isize_ty().to_string();
        self.emit_void(format!("\"llvm.intr.memcpy\"({dst}, {src}, {n}) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, {isz}) -> ()"));
    }

    /// 按布局从地址读出一个值
    fn load(&mut self, addr: Option<&str>, l: TyAndLayout<'tcx>) -> R<Val> {
        let Some(addr) = addr else { return Ok(Val::Zst) };
        Ok(match self.repr(l) {
            Repr::Zst => Val::Zst,
            Repr::Scalar(s) => Val::Imm(self.load_scalar(addr, s)?),
            Repr::Pair(a, b, off) => {
                let x = self.load_scalar(addr, a)?;
                let hi = self.gep(addr, off.bytes());
                let y = self.load_scalar(&hi, b)?;
                Val::Pair(x, y)
            }
            Repr::Mem => Val::Mem(addr.to_string()),
        })
    }

    /// 按布局把一个值写到地址
    fn store(&mut self, v: Val, addr: Option<&str>, l: TyAndLayout<'tcx>) -> R<()> {
        let Some(addr) = addr else { return Ok(()) };
        match (v, self.repr(l)) {
            (Val::Zst, _) | (_, Repr::Zst) => Ok(()),
            (Val::Imm(x), Repr::Scalar(s)) => self.store_scalar(&x, addr, s),
            (Val::Pair(x, y), Repr::Pair(a, b, off)) => {
                self.store_scalar(&x, addr, a)?;
                let hi = self.gep(addr, off.bytes());
                self.store_scalar(&y, &hi, b)
            }
            (Val::Mem(src), _) => {
                self.memcpy(addr, &src, l.size.bytes());
                Ok(())
            }
            _ => self.unsupported(format!("值的表示与 `{}` 的布局不符", l.ty)),
        }
    }

    // ---------- 位置 ----------

    fn place(&mut self, place: Place<'tcx>) -> R<(PlaceVal, TyAndLayout<'tcx>)> {
        let (mut pv, l) = self.place_addr(place)?;
        if l.is_zst() {
            pv.addr = None;
        }
        Ok((pv, l))
    }

    /// 位置的地址，ZST 也保留（取地址用：`addr_of_mut!((*p).slice)` 的尾字段是 `[T; 0]`，地址是分配 + 偏移，不能换成悬空指针——
    /// rowan 的 ThinArc::from_header_and_iter 往那里逐字节写，换成对齐值 8 就写到地址 8）
    fn place_addr(&mut self, place: Place<'tcx>) -> R<(PlaceVal, TyAndLayout<'tcx>)> {
        let mut pty = mir::PlaceTy::from_ty(self.local_ty(place.local));
        let mut pv = PlaceVal { addr: self.locals[place.local.as_usize()].clone(), meta: None };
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

    fn project(&mut self, pv: PlaceVal, l: TyAndLayout<'tcx>, elem: PlaceElem<'tcx>) -> R<PlaceVal> {
        Ok(match elem {
            ProjectionElem::Deref => match self.load(pv.addr.as_deref(), l)? {
                Val::Imm(p) => PlaceVal { addr: Some(p), meta: None },
                Val::Pair(p, m) => PlaceVal { addr: Some(p), meta: Some(m) },
                _ => return self.unsupported(format!("解引用 `{}`", l.ty)),
            },
            ProjectionElem::Field(f, fty) => {
                let off = l.fields.offset(f.as_usize()).bytes();
                let fl = self.layout(self.mono(fty));
                // 不定长的尾字段沿用整体的元数据（切片长度 / 虚表）
                let unsized_tail = !fl.is_sized();
                // 尾里有 trait 对象时对齐只在运行时知道（读虚表）：偏移按它向上取整（同 rustc_codegen_ssa 的 project_field；packed 的不取整）
                let dyn_align = unsized_tail && !matches!(fl.ty.kind(), ty::Slice(_) | ty::Str) && !matches!(l.ty.kind(), ty::Adt(d, _) if d.repr().packed());
                let addr = match (pv.addr, &pv.meta) {
                    (Some(a), Some(meta)) if dyn_align => {
                        let isz = self.cx.isize_ty().to_string();
                        let (_, align) = self.size_and_align_of_dst(fl, meta)?;
                        let k = self.int_const(&isz, off as i128);
                        let one = self.int_const(&isz, 1);
                        let am1 = self.emit(format!("llvm.sub {align}, {one} : {isz}"));
                        let up = self.emit(format!("llvm.add {k}, {am1} : {isz}"));
                        let zero = self.int_const(&isz, 0);
                        let neg = self.emit(format!("llvm.sub {zero}, {align} : {isz}"));
                        let aligned = self.emit(format!("llvm.and {up}, {neg} : {isz}"));
                        Some(self.emit(gep_dyn(&a, &aligned, &isz, 1, GEP_INBOUNDS)))
                    }
                    (a, _) => a.map(|a| self.gep(&a, off)),
                };
                PlaceVal { addr, meta: if unsized_tail { pv.meta } else { None } }
            }
            ProjectionElem::Index(i) => {
                let il = self.layout(self.local_ty(i));
                let Val::Imm(idx) = self.load(self.locals[i.as_usize()].clone().as_deref(), il)? else {
                    return self.unsupported("下标不是标量");
                };
                self.index(pv, l, &idx)?
            }
            ProjectionElem::ConstantIndex { offset, from_end: false, .. } => {
                let isz = self.cx.isize_ty().to_string();
                let idx = self.int_const(&isz, offset as i128);
                self.index(pv, l, &idx)?
            }
            // 倒数第 offset 个：长度 - offset
            ProjectionElem::ConstantIndex { offset, from_end: true, .. } => {
                let isz = self.cx.isize_ty().to_string();
                let len = self.len_of(&pv, l)?;
                let k = self.int_const(&isz, offset as i128);
                let idx = self.emit(format!("llvm.sub {len}, {k} : {isz}"));
                self.index(pv, l, &idx)?
            }
            // 数组的 [from..to]（定长）；切片的 [from..len - to]（长度另算）
            ProjectionElem::Subslice { from, to, from_end } => {
                let isz = self.cx.isize_ty().to_string();
                let meta = if from_end {
                    let len = self.len_of(&pv, l)?;
                    let k = self.int_const(&isz, (from + to) as i128);
                    Some(self.emit(format!("llvm.sub {len}, {k} : {isz}")))
                } else {
                    None
                };
                let idx = self.int_const(&isz, from as i128);
                let p = self.index(pv, l, &idx)?;
                PlaceVal { addr: p.addr, meta }
            }
            ProjectionElem::Downcast(..) | ProjectionElem::OpaqueCast(_) | ProjectionElem::UnwrapUnsafeBinder(_) => pv,
            _ => return self.unsupported(format!("投影 {elem:?}")),
        })
    }

    /// 数组 / 切片位置的长度
    fn len_of(&mut self, pv: &PlaceVal, l: TyAndLayout<'tcx>) -> R<String> {
        match (l.ty.kind(), &pv.meta) {
            (ty::Slice(_), Some(m)) => Ok(m.clone()),
            (ty::Array(_, n), _) => {
                let n = self.mono(*n).try_to_target_usize(self.cx.tcx).expect("单态化后数组长度已知");
                let isz = self.cx.isize_ty().to_string();
                Ok(self.int_const(&isz, n as i128))
            }
            _ => self.unsupported(format!("`{}` 的长度", l.ty)),
        }
    }

    /// `[x; N]` 写到 `addr`：字节元素用 memset，元素少的逐个写，否则一个循环
    fn repeat(&mut self, addr: Option<&str>, l: TyAndLayout<'tcx>, op: &Operand<'tcx>, count: ty::Const<'tcx>) -> R<()> {
        let Some(addr) = addr else { return Ok(()) };
        let n = count.try_to_target_usize(self.cx.tcx).expect("单态化后重复次数已知");
        let ty::Array(e, _) = l.ty.kind() else { return self.unsupported(format!("`{}` 的 [x; N]", l.ty)) };
        let el = self.layout(*e);
        if n == 0 || el.is_zst() {
            return Ok(());
        }
        let v = self.operand(op)?;
        let isz = self.cx.isize_ty().to_string();
        let esz = el.size.bytes();
        if let (Val::Imm(x), Repr::Scalar(s), 1) = (&v, self.repr(el), esz) {
            let t = self.imm_ty(s)?;
            let b = if t == "i1" { self.emit(format!("llvm.zext {x} : i1 to i8")) } else { x.clone() };
            let b = self.int_resize(&b, "i8", "i32", false);
            let k = self.int_const(&isz, n as i128);
            self.libcall("memset", &[(addr.to_string(), "!llvm.ptr".into()), (b, "i32".into()), (k, isz)]);
            return Ok(());
        }
        if n <= 8 {
            for i in 0..n {
                let a = self.gep(addr, i * esz);
                self.store(v.clone(), Some(&a), el)?;
            }
            return Ok(());
        }
        let k = self.next;
        let (head, body, done) = (format!("^rep{k}h"), format!("^rep{k}b"), format!("^rep{k}e"));
        let zero = self.int_const(&isz, 0);
        let end = self.int_const(&isz, n as i128);
        let one = self.int_const(&isz, 1);
        let i = self.fresh();
        self.emit_void(format!("llvm.br {head}({zero} : {isz})"));
        let _ = writeln!(self.body, "{head}({i}: {isz}):");
        let c = self.emit(cmp("icmp", icmp_pred("ult"), &i, &end, &isz));
        self.emit_void(format!("llvm.cond_br {c}, {body}, {done}"));
        let _ = writeln!(self.body, "{body}:");
        let a = self.emit(gep_dyn(addr, &i, &isz, esz, GEP_INBOUNDS_NUW));
        self.store(v, Some(&a), el)?;
        let i1 = self.emit(format!("llvm.add {i}, {one} : {isz}"));
        self.emit_void(format!("llvm.br {head}({i1} : {isz})"));
        let _ = writeln!(self.body, "{done}:");
        Ok(())
    }

    fn index(&mut self, pv: PlaceVal, l: TyAndLayout<'tcx>, idx: &str) -> R<PlaceVal> {
        let elem = match l.ty.kind() {
            ty::Array(e, _) | ty::Slice(e) => self.layout(*e),
            _ => return self.unsupported(format!("对 `{}` 取下标", l.ty)),
        };
        let Some(addr) = pv.addr else { return Ok(PlaceVal { addr: None, meta: None }) };
        let esz = elem.size.bytes();
        if esz == 0 {
            return Ok(PlaceVal { addr: Some(addr), meta: None });
        }
        let isz = self.cx.isize_ty().to_string();
        let a = self.emit(gep_dyn(&addr, idx, &isz, esz, GEP_INBOUNDS_NUW));
        Ok(PlaceVal { addr: Some(a), meta: None })
    }

    // ---------- 语句 ----------

    fn statement(&mut self, kind: &StatementKind<'tcx>) -> R<()> {
        match kind {
            StatementKind::Assign(b) => {
                let (dest, rv) = &**b;
                let (pv, l) = self.place(*dest)?;
                if let Rvalue::Aggregate(kind, ops) = rv {
                    return self.aggregate(pv.addr.as_deref(), l, kind, ops);
                }
                if let Rvalue::Repeat(op, count) = rv {
                    return self.repeat(pv.addr.as_deref(), l, op, self.mono(*count));
                }
                let v = self.rvalue(rv, l)?;
                self.store(v, pv.addr.as_deref(), l)
            }
            StatementKind::SetDiscriminant { place, variant_index } => {
                let (pv, l) = self.place(**place)?;
                self.set_discriminant(pv.addr.as_deref(), l, *variant_index)
            }
            StatementKind::Intrinsic(i) => match &**i {
                NonDivergingIntrinsic::Assume(_) => Ok(()),
                NonDivergingIntrinsic::CopyNonOverlapping(c) => {
                    let pointee = self.operand_ty(&c.dst).builtin_deref(true).expect("copy_nonoverlapping 的目标是指针");
                    let size = self.cx.size_of(pointee);
                    let (dst, src, count) = (self.imm(&c.dst)?, self.imm(&c.src)?, self.imm(&c.count)?);
                    let isz = self.cx.isize_ty().to_string();
                    let k = self.int_const(&isz, size as i128);
                    let n = self.emit(format!("llvm.mul {count}, {k} : {isz}"));
                    self.memcpy_n(&dst, &src, &n);
                    Ok(())
                }
            },
            // 栈上局部变量的活跃范围（同 rustc 的 LLVM 后端）：llvm-sroa 留下的 alloca 据此由 llvm-stack-coloring 合用槽。
            // 参数与返回值不写；零大小的没有地址
            StatementKind::StorageLive(local) | StatementKind::StorageDead(local) => {
                if local.as_usize() > self.mir.arg_count
                    && let Some(p) = self.locals[local.as_usize()].clone()
                {
                    let op = if matches!(kind, StatementKind::StorageLive(_)) { "start" } else { "end" };
                    self.emit_void(format!("llvm.intr.lifetime.{op} {p} : !llvm.ptr"));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn aggregate(
        &mut self,
        addr: Option<&str>,
        l: TyAndLayout<'tcx>,
        kind: &AggregateKind<'tcx>,
        ops: &rustc_index::IndexSlice<FieldIdx, Operand<'tcx>>,
    ) -> R<()> {
        if let AggregateKind::RawPtr(..) = kind {
            let data = self.operand(&ops[FieldIdx::from_u32(0)])?;
            let meta = self.operand(&ops[FieldIdx::from_u32(1)])?;
            let v = match (data, meta) {
                (Val::Imm(p), Val::Zst) => Val::Imm(p),
                (Val::Imm(p), Val::Imm(m)) => Val::Pair(p, m),
                _ => return self.unsupported("裸指针聚合"),
            };
            return self.store(v, addr, l);
        }
        let Some(addr) = addr else { return Ok(()) };
        let (vl, variant, active) = match kind {
            AggregateKind::Adt(_, v, _, _, active) => (l.for_variant(&self.cx, *v), Some(*v), *active),
            AggregateKind::Array(_) | AggregateKind::Tuple | AggregateKind::Closure(..) | AggregateKind::CoroutineClosure(..) => (l, None, None),
            // 同 cg_ssa：不 downcast，upvar 是协程外层布局的前缀字段；之后写初始状态（Unresumed = 变体 0）的判别值
            AggregateKind::Coroutine(..) => (l, Some(rustc_abi::FIRST_VARIANT), None),
            AggregateKind::RawPtr(..) => unreachable!("上面处理过"),
        };
        for (i, op) in ops.iter_enumerated() {
            let f = active.unwrap_or(i);
            let (off, fl) = match kind {
                AggregateKind::Array(e) => {
                    let el = self.layout(self.mono(*e));
                    (el.size.bytes() * i.as_u32() as u64, el)
                }
                _ => (vl.fields.offset(f.as_usize()).bytes(), vl.field(&self.cx, f.as_usize())),
            };
            let v = self.operand(op)?;
            let a = self.gep(addr, off);
            self.store(v, Some(&a), fl)?;
        }
        if let Some(v) = variant {
            self.set_discriminant(Some(addr), l, v)?;
        }
        Ok(())
    }

    fn set_discriminant(&mut self, addr: Option<&str>, l: TyAndLayout<'tcx>, v: VariantIdx) -> R<()> {
        let Some(addr) = addr else { return Ok(()) };
        let Variants::Multiple { tag, ref tag_encoding, tag_field, .. } = l.variants else { return Ok(()) };
        let value: u128 = match *tag_encoding {
            TagEncoding::Direct => match l.ty.discriminant_for_variant(self.cx.tcx, v) {
                Some(d) => d.val,
                None => v.as_u32() as u128,
            },
            TagEncoding::Niche { untagged_variant, ref niche_variants, niche_start } => {
                if v == untagged_variant {
                    return Ok(());
                }
                ((v.as_u32() - niche_variants.start.as_u32()) as u128).wrapping_add(niche_start)
            }
        };
        let off = l.fields.offset(tag_field.as_usize()).bytes();
        let a = self.gep(addr, off);
        let c = self.scalar_const(tag, value)?;
        self.store_scalar(&c, &a, tag)
    }

    // ---------- 操作数与常量 ----------

    fn operand(&mut self, op: &Operand<'tcx>) -> R<Val> {
        match op {
            Operand::Copy(p) | Operand::Move(p) => {
                let (pv, l) = self.place(*p)?;
                self.load(pv.addr.as_deref(), l)
            }
            Operand::Constant(c) => self.constant(c),
            Operand::RuntimeChecks(c) => {
                let on = c.value(self.cx.tcx.sess);
                Ok(Val::Imm(self.emit(format!("llvm.mlir.constant({on}) : i1"))))
            }
        }
    }

    fn operand_ty(&self, op: &Operand<'tcx>) -> Ty<'tcx> {
        self.mono(op.ty(self.mir, self.cx.tcx))
    }

    fn constant(&mut self, c: &mir::ConstOperand<'tcx>) -> R<Val> {
        let cv = self.mono(c.const_);
        let ty = cv.ty();
        let l = self.layout(ty);
        if l.is_zst() {
            return Ok(Val::Zst);
        }
        let Ok(val) = cv.eval(self.cx.tcx, self.cx.typing_env(), c.span) else {
            return self.unsupported("求值失败的常量");
        };
        self.const_value(val, ty)
    }

    /// 求值后的常量
    fn const_value(&mut self, val: ConstValue, ty: Ty<'tcx>) -> R<Val> {
        let l = self.layout(ty);
        if l.is_zst() {
            return Ok(Val::Zst);
        }
        match (val, self.repr(l)) {
            (ConstValue::Scalar(ConstScalar::Int(i)), Repr::Scalar(s)) => {
                Ok(Val::Imm(self.scalar_const(s, i.to_bits(i.size()))?))
            }
            (ConstValue::Indirect { alloc_id, offset }, Repr::Scalar(s)) => {
                Ok(Val::Imm(self.alloc_scalar(alloc_id, offset, s)?))
            }
            (ConstValue::Indirect { alloc_id, offset }, Repr::Pair(a, b, off)) => {
                let x = self.alloc_scalar(alloc_id, offset, a)?;
                let y = self.alloc_scalar(alloc_id, offset + off, b)?;
                Ok(Val::Pair(x, y))
            }
            (ConstValue::Scalar(ConstScalar::Ptr(ptr, _)), Repr::Scalar(_)) => {
                let (prov, off) = ptr.prov_and_relative_offset();
                Ok(Val::Imm(self.global_ptr(prov.alloc_id(), off.bytes())?))
            }
            (ConstValue::Slice { alloc_id, meta }, Repr::Pair(_, b, _)) => {
                let p = self.global_ptr(alloc_id, 0)?;
                let m = self.scalar_const(b, meta as u128)?;
                Ok(Val::Pair(p, m))
            }
            (ConstValue::Indirect { alloc_id, offset }, Repr::Mem) => {
                Ok(Val::Mem(self.global_ptr(alloc_id, offset.bytes())?))
            }
            _ => self.unsupported(format!("`{ty}` 类型的常量")),
        }
    }

    /// 编译期常量的 `[u32; N]`（`simd_shuffle` 的下标）；不是常量、读不出时为 `None`
    fn const_u32s(&self, op: &Operand<'tcx>) -> Option<Vec<u32>> {
        let Operand::Constant(c) = op else { return None };
        let cv = self.mono(c.const_);
        let tcx = self.cx.tcx;
        // 裸数组，或包着它的单字段结构体（stdarch 的 `simd_shuffle!` 传 `SimdShuffleIdx([u32; N])`，数组在偏移 0）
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
        let Ok(ConstValue::Indirect { alloc_id, offset }) = cv.eval(self.cx.tcx, self.cx.typing_env(), c.span) else { return None };
        let alloc = self.cx.tcx.global_alloc(alloc_id).unwrap_memory();
        (0..n)
            .map(|i| match alloc.inner().read_scalar(&self.cx, alloc_range(offset + Size::from_bytes(4 * i), Size::from_bytes(4)), false) {
                Ok(ConstScalar::Int(x)) => u32::try_from(x.to_bits(Size::from_bytes(4))).ok(),
                _ => None,
            })
            .collect()
    }

    /// 从常量的内存里读一个标量；未初始化的字节（如 `None` 的载荷）给 poison
    fn alloc_scalar(&mut self, id: AllocId, at: Size, s: Scalar) -> R<String> {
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
                Ok(self.emit(format!("llvm.mlir.poison : {t}")))
            }
            Err(_) => self.unsupported("带指针来源的整数常量"),
        }
    }

    /// 标量常量：`bits` 是按标量宽度截断的位模式
    fn scalar_const(&mut self, s: Scalar, bits: u128) -> R<String> {
        let t = self.imm_ty(s)?;
        Ok(match s.primitive() {
            Primitive::Bool => self.emit(format!("llvm.mlir.constant({}) : i1", bits != 0)),
            Primitive::Int(i, _) => {
                let w = i.size().bits() as u32;
                let v = ((bits << (128 - w)) as i128) >> (128 - w);
                self.int_const(&t, v)
            }
            Primitive::Float(f) => {
                let digits = (f.size().bits() / 4) as usize;
                self.emit(format!("llvm.mlir.constant(0x{bits:0digits$X} : {t}) : {t}"))
            }
            Primitive::Pointer(_) if bits == 0 => self.emit("llvm.mlir.zero : !llvm.ptr".into()),
            Primitive::Pointer(_) => {
                let isz = self.cx.isize_ty().to_string();
                let n = self.int_const(&isz, bits as i128);
                self.emit(format!("llvm.inttoptr {n} : {isz} to !llvm.ptr"))
            }
        })
    }

    fn imm(&mut self, op: &Operand<'tcx>) -> R<String> {
        match self.operand(op)? {
            Val::Imm(v) => Ok(v),
            _ => self.unsupported(format!("`{}` 不是标量", self.operand_ty(op))),
        }
    }

    // ---------- 右值 ----------

    fn rvalue(&mut self, rv: &Rvalue<'tcx>, dest: TyAndLayout<'tcx>) -> R<Val> {
        match rv {
            Rvalue::Use(op, _) => self.operand(op),
            Rvalue::CopyForDeref(p) => {
                let (pv, l) = self.place(*p)?;
                self.load(pv.addr.as_deref(), l)
            }
            Rvalue::Ref(_, _, p) | Rvalue::RawPtr(_, p) | Rvalue::Reborrow(_, _, p) => {
                let (pv, _) = self.place_addr(*p)?;
                let addr = match pv.addr {
                    Some(a) => a,
                    // ZST 的地址：任意非空且对齐的指针即可
                    None => {
                        let isz = self.cx.isize_ty().to_string();
                        let n = self.int_const(&isz, dest.align.bytes().max(1) as i128);
                        self.emit(format!("llvm.inttoptr {n} : {isz} to !llvm.ptr"))
                    }
                };
                Ok(match pv.meta {
                    Some(m) => Val::Pair(addr, m),
                    None => Val::Imm(addr),
                })
            }
            Rvalue::BinaryOp(op, b) => self.binary(*op, &b.0, &b.1, dest),
            Rvalue::UnaryOp(op, a) => self.unary(*op, a, dest),
            Rvalue::Cast(kind, op, ty) => self.cast(*kind, op, self.mono(*ty), dest),
            Rvalue::Discriminant(p) => self.discriminant(*p, dest),
            Rvalue::WrapUnsafeBinder(op, _) => self.operand(op),
            Rvalue::Repeat(..) => unreachable!("[x; N] 在赋值语句里直接处理"),
            // 线程局部量的地址：`threadlocal.address(addressof @x)`（同 rustc_codegen_llvm 的 `get_static` + `threadlocal_address`）
            Rvalue::ThreadLocalRef(def_id) => {
                let sym = match self.unit.thread_local_symbol(*def_id) {
                    Ok(s) => s,
                    Err(what) => return self.unsupported(what),
                };
                let a = self.emit(format!("llvm.mlir.addressof {} : !llvm.ptr", symbol_ref(&sym)));
                Ok(Val::Imm(self.emit(format!("\"llvm.intr.threadlocal.address\"({a}) : (!llvm.ptr) -> !llvm.ptr"))))
            }
            Rvalue::Aggregate(..) => unreachable!("聚合在赋值语句里直接处理"),
        }
    }

    fn dest_scalar(&self, dest: TyAndLayout<'tcx>) -> R<Scalar> {
        match self.repr(dest) {
            Repr::Scalar(s) => Ok(s),
            _ => self.unsupported(format!("结果 `{}` 不是标量", dest.ty)),
        }
    }

    fn binary(&mut self, op: BinOp, a: &Operand<'tcx>, b: &Operand<'tcx>, dest: TyAndLayout<'tcx>) -> R<Val> {
        let lty = self.operand_ty(a);
        if let Repr::Pair(s0, s1, _) = self.repr(self.layout(lty)) {
            return self.binary_pair(op, a, b, s0, s1);
        }
        let x = self.imm(a)?;
        let y = self.imm(b)?;
        let ll = self.layout(lty);
        let Repr::Scalar(ls) = self.repr(ll) else { return self.unsupported(format!("`{lty}` 上的二元运算")) };
        let t = self.imm_ty(ls)?;
        let float = lty.is_floating_point();
        let signed = lty.is_signed();
        let pick = |f: &'static str, s: &'static str, u: &'static str| {
            if float {
                f
            } else if signed {
                s
            } else {
                u
            }
        };
        use BinOp::*;
        let arith = |name: &str| format!("llvm.{name} {x}, {y} : {t}");
        Ok(Val::Imm(match op {
            Add | AddUnchecked => self.emit(arith(pick("fadd", "add", "add"))),
            Sub | SubUnchecked => self.emit(arith(pick("fsub", "sub", "sub"))),
            Mul | MulUnchecked => self.emit(arith(pick("fmul", "mul", "mul"))),
            Div => self.emit(arith(pick("fdiv", "sdiv", "udiv"))),
            Rem => self.emit(arith(pick("frem", "srem", "urem"))),
            BitXor => self.emit(arith("xor")),
            BitAnd => self.emit(arith("and")),
            BitOr => self.emit(arith("or")),
            Shl | ShlUnchecked | Shr | ShrUnchecked => {
                let rty = self.operand_ty(b);
                let rt = self.imm_ty(self.dest_scalar(self.layout(rty))?)?;
                let y = self.int_resize(&y, &rt, &t, false);
                let y = if matches!(op, Shl | Shr) {
                    let bits = ls.size(&self.cx).bits() as i128;
                    let m = self.int_const(&t, bits - 1);
                    self.emit(format!("llvm.and {y}, {m} : {t}"))
                } else {
                    y
                };
                let name = match op {
                    Shl | ShlUnchecked => "shl",
                    _ if signed => "ashr",
                    _ => "lshr",
                };
                self.emit(format!("llvm.{name} {x}, {y} : {t}"))
            }
            Eq | Ne | Lt | Le | Gt | Ge => {
                if float {
                    // FCmpPredicate 的编号：oeq=1 ogt=2 oge=3 olt=4 ole=5 une=13
                    let p = match op {
                        Eq => 1,
                        Ne => 13,
                        Lt => 4,
                        Le => 5,
                        Gt => 2,
                        _ => 3,
                    };
                    self.emit(cmp("fcmp", p, &x, &y, &t))
                } else {
                    let p = match (op, signed) {
                        (Eq, _) => "eq",
                        (Ne, _) => "ne",
                        (Lt, true) => "slt",
                        (Lt, false) => "ult",
                        (Le, true) => "sle",
                        (Le, false) => "ule",
                        (Gt, true) => "sgt",
                        (Gt, false) => "ugt",
                        (_, true) => "sge",
                        (_, false) => "uge",
                    };
                    self.emit(cmp("icmp", icmp_pred(p), &x, &y, &t))
                }
            }
            Cmp => {
                if float {
                    return self.unsupported("浮点三路比较");
                }
                // (x > y) - (x < y)
                let rt = self.imm_ty(self.dest_scalar(dest)?)?;
                let (gt, lt) = if signed { ("sgt", "slt") } else { ("ugt", "ult") };
                let g = self.emit(cmp("icmp", icmp_pred(gt), &x, &y, &t));
                let l = self.emit(cmp("icmp", icmp_pred(lt), &x, &y, &t));
                let g = self.emit(format!("llvm.zext {g} : i1 to {rt}"));
                let l = self.emit(format!("llvm.zext {l} : i1 to {rt}"));
                self.emit(format!("llvm.sub {g}, {l} : {rt}"))
            }
            AddWithOverflow | SubWithOverflow | MulWithOverflow => {
                let w = ls.size(&self.cx).bits();
                return self.with_overflow(op, signed, &x, &y, &t, w);
            }
            Offset => {
                let pointee = match lty.kind() {
                    ty::RawPtr(p, _) | ty::Ref(_, p, _) => self.layout(*p),
                    _ => return self.unsupported("对非指针做 offset"),
                };
                let isz = self.cx.isize_ty().to_string();
                let esz = pointee.size.bytes();
                let flags = if self.operand_ty(b).is_signed() { GEP_INBOUNDS } else { GEP_INBOUNDS_NUW };
                self.emit(gep_dyn(&x, &y, &isz, esz, flags))
            }
        }))
    }

    /// 胖指针的比较（同 rustc_codegen_ssa）：按（地址，元数据）字典序、无符号比较
    fn binary_pair(&mut self, op: BinOp, a: &Operand<'tcx>, b: &Operand<'tcx>, s0: Scalar, s1: Scalar) -> R<Val> {
        let (Val::Pair(a0, a1), Val::Pair(b0, b1)) = (self.operand(a)?, self.operand(b)?) else {
            return self.unsupported("胖指针的比较：操作数不是标量对");
        };
        let (t0, t1) = (self.imm_ty(s0)?, self.imm_ty(s1)?);
        let c = |me: &mut Self, p: &str, x: &str, y: &str, t: &str| me.emit(cmp("icmp", icmp_pred(p), x, y, t));
        use BinOp::*;
        let r = match op {
            Eq | Ne => {
                let p = if op == Eq { "eq" } else { "ne" };
                let x = c(self, p, &a0, &b0, &t0);
                let y = c(self, p, &a1, &b1, &t1);
                self.emit(format!("llvm.{} {x}, {y} : i1", if op == Eq { "and" } else { "or" }))
            }
            Lt | Le | Gt | Ge => {
                // 严格比较地址；地址相等时按元数据（含等号的比较带等号）
                let (strict, last) = match op {
                    Lt => ("ult", "ult"),
                    Le => ("ult", "ule"),
                    Gt => ("ugt", "ugt"),
                    _ => ("ugt", "uge"),
                };
                let x = c(self, strict, &a0, &b0, &t0);
                let e = c(self, "eq", &a0, &b0, &t0);
                let y = c(self, last, &a1, &b1, &t1);
                let y = self.emit(format!("llvm.and {e}, {y} : i1"));
                self.emit(format!("llvm.or {x}, {y} : i1"))
            }
            _ => return self.unsupported(format!("胖指针上的二元运算 {op:?}")),
        };
        Ok(Val::Imm(r))
    }

    /// 带溢出标志的加减乘：不用 `llvm.intr.*.with.overflow`（选指令不认），用普通运算算出标志
    fn with_overflow(&mut self, op: BinOp, signed: bool, x: &str, y: &str, t: &str, w: u64) -> R<Val> {
        let ic = |this: &mut Self, p: &str, a: &str, b: &str, ty: &str| this.emit(cmp("icmp", icmp_pred(p), a, b, ty));
        let (r, o) = match op {
            BinOp::AddWithOverflow | BinOp::SubWithOverflow => {
                let add = matches!(op, BinOp::AddWithOverflow);
                let r = self.emit(format!("llvm.{} {x}, {y} : {t}", if add { "add" } else { "sub" }));
                let o = if !signed {
                    // 无符号：加法结果比 x 小；减法 x < y
                    if add { ic(self, "ult", &r, x, t) } else { ic(self, "ult", x, y, t) }
                } else {
                    // 有符号：加法 ((x^r) & (y^r)) < 0；减法 ((x^y) & (x^r)) < 0
                    let a = self.emit(format!("llvm.xor {x}, {r} : {t}"));
                    let b = if add { self.emit(format!("llvm.xor {y}, {r} : {t}")) } else { self.emit(format!("llvm.xor {x}, {y} : {t}")) };
                    let m = self.emit(format!("llvm.and {a}, {b} : {t}"));
                    let z = self.int_const(t, 0);
                    ic(self, "slt", &m, &z, t)
                };
                (r, o)
            }
            _ if w <= 32 => {
                // 乘法：在两倍宽度里算，看高半部分
                let wt = format!("i{}", w * 2);
                let ext = if signed { "sext" } else { "zext" };
                let xa = self.emit(format!("llvm.{ext} {x} : {t} to {wt}"));
                let ya = self.emit(format!("llvm.{ext} {y} : {t} to {wt}"));
                let p = self.emit(format!("llvm.mul {xa}, {ya} : {wt}"));
                let r = self.emit(format!("llvm.trunc {p} : {wt} to {t}"));
                let back = self.emit(format!("llvm.{ext} {r} : {t} to {wt}"));
                let o = ic(self, "ne", &back, &p, &wt);
                (r, o)
            }
            _ => {
                // 64 / 128 位乘法：y ≠ 0 时用除法验算 r / y == x；有符号另判 MIN * -1
                let r = self.emit(format!("llvm.mul {x}, {y} : {t}"));
                let zero = self.int_const(t, 0);
                let one = self.int_const(t, 1);
                let y0 = ic(self, "eq", y, &zero, t);
                let o = if !signed {
                    let d = self.emit(format!("llvm.select {y0}, {one}, {y} : i1, {t}"));
                    let q = self.emit(format!("llvm.udiv {r}, {d} : {t}"));
                    let ne = ic(self, "ne", &q, x, t);
                    let nz = ic(self, "ne", y, &zero, t);
                    self.emit(format!("llvm.and {ne}, {nz} : i1"))
                } else {
                    let m1 = self.int_const(t, -1);
                    let min = self.int_const(t, if w == 128 { i128::MIN } else { i128::from(i64::MIN) >> (64 - w) });
                    let ym1 = ic(self, "eq", y, &m1, t);
                    let bad = self.emit(format!("llvm.or {y0}, {ym1} : i1"));
                    let d = self.emit(format!("llvm.select {bad}, {one}, {y} : i1, {t}"));
                    let q = self.emit(format!("llvm.sdiv {r}, {d} : {t}"));
                    let ne = ic(self, "ne", &q, x, t);
                    let nz = ic(self, "ne", y, &zero, t);
                    let general = self.emit(format!("llvm.and {ne}, {nz} : i1"));
                    let xmin = ic(self, "eq", x, &min, t);
                    self.emit(format!("llvm.select {ym1}, {xmin}, {general} : i1, i1"))
                };
                (r, o)
            }
        };
        Ok(Val::Pair(r, o))
    }

    /// 浮点转整数，同 Rust 的 `as`：饱和（越界夹到极值），NaN 为 0。界限 `-2^(w-1)` / `2^(w-1)`（无符号 0 / `2^w`）都是 2 的幂，浮点里精确
    fn float_to_int(&mut self, x: &str, ft: &str, tt: &str, signed: bool) -> String {
        let w: u32 = tt.trim_start_matches('i').parse().expect("整数类型");
        let pow2 = |me: &mut Self, e: i32, neg: bool| -> String {
            let v = if neg { -(2f64.powi(e)) } else { 2f64.powi(e) };
            let bits = if ft == "f32" { u64::from((v as f32).to_bits()) } else { v.to_bits() };
            me.emit(format!("llvm.mlir.constant({} : {ft}) : {ft}", if ft == "f32" { format!("0x{bits:08X}") } else { format!("0x{bits:016X}") }))
        };
        let r = self.emit(format!("llvm.{} {x} : {ft} to {tt}", if signed { "fptosi" } else { "fptoui" }));
        let (lo, hi, min, max) = if signed {
            (pow2(self, w as i32 - 1, true), pow2(self, w as i32 - 1, false), i128::MIN >> (128 - w), i128::MAX >> (128 - w))
        } else {
            let z = self.emit(format!("llvm.mlir.constant(0.0 : {ft}) : {ft}"));
            (z, pow2(self, w as i32, false), 0, -1)
        };
        // FCmpPredicate：olt=4 oge=3 uno=14
        let under = self.emit(cmp("fcmp", 4, x, &lo, ft));
        let over = self.emit(cmp("fcmp", 3, x, &hi, ft));
        let nan = self.emit(cmp("fcmp", 14, x, x, ft));
        let (kmin, kmax, zero) = (self.int_const(tt, min), self.int_const(tt, max), self.int_const(tt, 0));
        let r = self.emit(format!("llvm.select {under}, {kmin}, {r} : i1, {tt}"));
        let r = self.emit(format!("llvm.select {over}, {kmax}, {r} : i1, {tt}"));
        self.emit(format!("llvm.select {nan}, {zero}, {r} : i1, {tt}"))
    }

    /// 整数改宽度：截断、零扩展或符号扩展
    fn int_resize(&mut self, v: &str, from: &str, to: &str, signed: bool) -> String {
        let bits = |t: &str| t.trim_start_matches('i').parse::<u32>().unwrap_or(0);
        let (f, t) = (bits(from), bits(to));
        if f == t {
            v.to_string()
        } else if f > t {
            self.emit(format!("llvm.trunc {v} : {from} to {to}"))
        } else if signed {
            self.emit(format!("llvm.sext {v} : {from} to {to}"))
        } else {
            self.emit(format!("llvm.zext {v} : {from} to {to}"))
        }
    }

    fn unary(&mut self, op: UnOp, a: &Operand<'tcx>, dest: TyAndLayout<'tcx>) -> R<Val> {
        if let UnOp::PtrMetadata = op {
            return Ok(match self.operand(a)? {
                Val::Pair(_, m) => Val::Imm(m),
                _ => Val::Zst,
            });
        }
        let ty = self.operand_ty(a);
        let x = self.imm(a)?;
        let t = self.imm_ty(self.dest_scalar(dest)?)?;
        Ok(Val::Imm(match op {
            UnOp::Not if ty.is_bool() => {
                let one = self.emit("llvm.mlir.constant(true) : i1".into());
                self.emit(format!("llvm.xor {x}, {one} : i1"))
            }
            UnOp::Not => {
                let m = self.int_const(&t, -1);
                self.emit(format!("llvm.xor {x}, {m} : {t}"))
            }
            UnOp::Neg if ty.is_floating_point() => self.emit(format!("llvm.fneg {x} : {t}")),
            UnOp::Neg => {
                let z = self.int_const(&t, 0);
                self.emit(format!("llvm.sub {z}, {x} : {t}"))
            }
            UnOp::PtrMetadata => unreachable!(),
        }))
    }

    fn cast(&mut self, kind: CastKind, op: &Operand<'tcx>, to: Ty<'tcx>, dest: TyAndLayout<'tcx>) -> R<Val> {
        let from = self.operand_ty(op);
        if let CastKind::PointerCoercion(c, _) = kind {
            return self.coerce(c, op, from, to);
        }
        let v = self.operand(op)?;
        // 表示不同的 transmute（标量 ↔ 数组 / 结构体、标量对 ↔ 内存等）：经一块栈内存中转，按源布局写、按目标布局读
        // （同 rustc_codegen_ssa 的 `codegen_transmute` 走内存的情形）
        if kind == CastKind::Transmute {
            let fl = self.layout(from);
            let same = match (self.repr(fl), self.repr(dest)) {
                (Repr::Scalar(_), Repr::Scalar(_)) | (Repr::Zst, Repr::Zst) | (Repr::Mem, Repr::Mem) => true,
                (Repr::Pair(..), Repr::Pair(..)) => fl.size == dest.size,
                _ => false,
            };
            if !same {
                let size = fl.size.bytes().max(dest.size.bytes()).max(1);
                let align = fl.align.bytes().max(dest.align.bytes());
                let slot = self.alloca(size, align);
                self.store(v, Some(&slot), fl)?;
                return self.load(Some(&slot), dest);
            }
        }
        let Val::Imm(x) = v else {
            return match kind {
                CastKind::PtrToPtr | CastKind::Transmute | CastKind::Subtype | CastKind::BoxDerefTransmute => {
                    match (v, self.repr(dest)) {
                        // 胖指针转瘦指针：丢掉元数据
                        (Val::Pair(p, _), Repr::Scalar(_)) => Ok(Val::Imm(p)),
                        (v, _) => Ok(v),
                    }
                }
                _ => self.unsupported(format!("`{from}` 到 `{to}` 的转换 {kind:?}")),
            };
        };
        let ft = self.imm_ty(self.dest_scalar(self.layout(from))?)?;
        let tt = self.imm_ty(self.dest_scalar(dest)?)?;
        let conv = |name: &str| format!("llvm.{name} {x} : {ft} to {tt}");
        Ok(Val::Imm(match kind {
            CastKind::IntToInt => self.int_resize(&x, &ft, &tt, from.is_signed()),
            CastKind::FloatToInt => self.float_to_int(&x, &ft, &tt, to.is_signed()),
            CastKind::IntToFloat => self.emit(conv(if from.is_signed() { "sitofp" } else { "uitofp" })),
            CastKind::FloatToFloat => {
                let (fb, tb) = (self.layout(from).size.bits(), dest.size.bits());
                if fb < tb {
                    self.emit(conv("fpext"))
                } else if fb > tb {
                    self.emit(conv("fptrunc"))
                } else {
                    x
                }
            }
            CastKind::PointerExposeProvenance => self.emit(conv("ptrtoint")),
            CastKind::PointerWithExposedProvenance => self.emit(conv("inttoptr")),
            CastKind::PtrToPtr | CastKind::FnPtrToPtr | CastKind::Subtype | CastKind::BoxDerefTransmute => x,
            CastKind::Transmute if ft == tt => x,
            CastKind::Transmute if ft == "!llvm.ptr" => self.emit(conv("ptrtoint")),
            CastKind::Transmute if tt == "!llvm.ptr" => self.emit(conv("inttoptr")),
            CastKind::Transmute => self.emit(conv("bitcast")),
            CastKind::PointerCoercion(..) => unreachable!("前面已处理"),
        }))
    }

    /// 指针强转：函数项 / 闭包取地址、数组与 trait 对象的 unsize、只改类型的几种
    fn coerce(&mut self, c: PointerCoercion, op: &Operand<'tcx>, from: Ty<'tcx>, to: Ty<'tcx>) -> R<Val> {
        let tcx = self.cx.tcx;
        let fn_addr = |this: &mut Self, inst: Instance<'tcx>| -> R<Val> {
            match this.unit.fn_addr(inst) {
                Ok(sym) => Ok(Val::Imm(this.emit(format!("llvm.mlir.addressof {} : !llvm.ptr", symbol_ref(&sym))))),
                Err(what) => this.unsupported(what),
            }
        };
        match c {
            PointerCoercion::ReifyFnPointer(_) => {
                let ty::FnDef(def_id, args) = *from.kind() else { return self.unsupported("非函数项取函数指针") };
                let args = args.no_bound_vars().expect("单态化后无绑定变量");
                let Some(inst) = Instance::resolve_for_fn_ptr(tcx, self.cx.typing_env(), def_id, args) else {
                    return self.unsupported("解析不了的函数指针");
                };
                fn_addr(self, inst)
            }
            PointerCoercion::ClosureFnPointer(_) => {
                let ty::Closure(def_id, args) = *from.kind() else { return self.unsupported("非闭包取函数指针") };
                let inst = Instance::resolve_closure(tcx, def_id, args, ty::ClosureKind::FnOnce);
                fn_addr(self, inst)
            }
            PointerCoercion::UnsafeFnPointer | PointerCoercion::MutToConstPointer | PointerCoercion::ArrayToPointer => {
                self.operand(op)
            }
            PointerCoercion::Unsize => {
                let Some((src, dst)) = self.unsize_pointees(from, to) else {
                    return self.unsupported(format!("`{from}` → `{to}` 的 unsize（智能指针）"));
                };
                let (src, dst) = tcx.struct_lockstep_tails_for_codegen(src, dst, self.cx.typing_env());
                let (p, old) = match self.operand(op)? {
                    Val::Imm(p) => (p, None),
                    Val::Pair(p, m) => (p, Some(m)),
                    _ => return self.unsupported("unsize 的源不是指针"),
                };
                let meta = match (src.kind(), dst.kind()) {
                    (ty::Array(_, len), ty::Slice(_)) => {
                        let Some(n) = len.try_to_target_usize(tcx) else { return self.unsupported("数组长度不是常量") };
                        let isz = self.cx.isize_ty().to_string();
                        self.int_const(&isz, n as i128)
                    }
                    (ty::Dynamic(a, _), ty::Dynamic(b, _)) => {
                        let Some(m) = old else { return self.unsupported("trait 对象向上转换的源不是胖指针") };
                        // 同 cg_ssa unsized_info：主 trait 不变（或目标没有主 trait）时虚表原样用；向上转换到超 trait 时从源虚表
                        // 的 TraitVPtr 项取超 trait 的虚表（首个超 trait 没有这一项，与源共用同一张虚表）
                        if a.principal_def_id() == b.principal_def_id() || b.principal_def_id().is_none() {
                            m
                        } else if let Some(idx) = tcx.supertrait_vtable_slot((src, dst)) {
                            self.vtable_slot(&m, idx as u64)
                        } else {
                            m
                        }
                    }
                    (_, ty::Dynamic(data, _)) => {
                        let principal = data.principal().map(|p| tcx.instantiate_bound_regions_with_erased(p));
                        let name = self.unit.vtable(src, principal);
                        self.emit(format!("llvm.mlir.addressof {} : !llvm.ptr", symbol_ref(&name)))
                    }
                    _ => return self.unsupported(format!("`{src}` → `{dst}` 的 unsize")),
                };
                Ok(Val::Pair(p, meta))
            }
        }
    }

    /// unsize 的源与目标的被指向类型（见自由函数 [`unsize_pointees`]）
    fn unsize_pointees(&self, from: Ty<'tcx>, to: Ty<'tcx>) -> Option<(Ty<'tcx>, Ty<'tcx>)> {
        unsize_pointees(self.cx, from, to)
    }

    fn discriminant(&mut self, p: Place<'tcx>, dest: TyAndLayout<'tcx>) -> R<Val> {
        let (pv, l) = self.place(p)?;
        let ds = self.dest_scalar(dest)?;
        let dt = self.imm_ty(ds)?;
        let variant_discr = |this: &Self, v: VariantIdx| match l.ty.discriminant_for_variant(this.cx.tcx, v) {
            Some(d) => d.val,
            None => v.as_u32() as u128,
        };
        match l.variants {
            Variants::Empty => Ok(Val::Imm(self.emit(format!("llvm.mlir.poison : {dt}")))),
            Variants::Single { index } => {
                let d = variant_discr(self, index);
                Ok(Val::Imm(self.scalar_const(ds, d)?))
            }
            Variants::Multiple { tag, ref tag_encoding, tag_field, .. } => {
                let Some(addr) = pv.addr else { return self.unsupported("ZST 枚举的判别值") };
                let off = l.fields.offset(tag_field.as_usize()).bytes();
                let a = self.gep(&addr, off);
                let tt = self.imm_ty(tag)?;
                let t = self.load_scalar(&a, tag)?;
                match *tag_encoding {
                    TagEncoding::Direct => {
                        let signed = matches!(tag.primitive(), Primitive::Int(_, true));
                        Ok(Val::Imm(self.int_resize(&t, &tt, &dt, signed)))
                    }
                    TagEncoding::Niche { untagged_variant, ref niche_variants, niche_start } => {
                        // 指针型 niche（如 `Option<&T>` 的空指针）按指针宽度的整数比较
                        let (t, tt, tag) = if tt == "!llvm.ptr" {
                            let isz = self.cx.isize_ty().to_string();
                            let ti = self.emit(format!("llvm.ptrtoint {t} : !llvm.ptr to {isz}"));
                            let int = Scalar::Initialized {
                                value: Primitive::Int(self.cx.tcx.data_layout.ptr_sized_integer(), false),
                                valid_range: rustc_abi::WrappingRange::full(self.cx.tcx.data_layout.pointer_size()),
                            };
                            (ti, isz, int)
                        } else {
                            (t, tt, tag)
                        };
                        let (lo, hi) = (niche_variants.start.as_u32(), niche_variants.last.as_u32());
                        let start = self.scalar_const(tag, niche_start)?;
                        let rel = self.emit(format!("llvm.sub {t}, {start} : {tt}"));
                        let span = self.scalar_const(tag, (hi - lo) as u128)?;
                        let in_niche = self.emit(cmp("icmp", icmp_pred("ule"), &rel, &span, &tt));
                        let rel = self.int_resize(&rel, &tt, &dt, false);
                        let base = self.scalar_const(ds, lo as u128)?;
                        let niche = self.emit(format!("llvm.add {rel}, {base} : {dt}"));
                        let untagged = self.scalar_const(ds, untagged_variant.as_u32() as u128)?;
                        Ok(Val::Imm(
                            self.emit(format!("llvm.select {in_niche}, {niche}, {untagged} : i1, {dt}")),
                        ))
                    }
                }
            }
        }
    }

    // ---------- 终结指令 ----------

    fn terminator(&mut self, kind: &TerminatorKind<'tcx>) -> R<()> {
        match kind {
            TerminatorKind::Goto { target, .. } => self.br(*target),
            TerminatorKind::FalseEdge { real_target, .. } | TerminatorKind::FalseUnwind { real_target, .. } => {
                self.br(*real_target)
            }
            TerminatorKind::Return => self.ret()?,
            // 清理块走完，继续展开：取回落地块存下的异常
            TerminatorKind::UnwindResume if self.unwind => {
                let (ps, ss) = self.eh_slot();
                let p = self.emit(format!("llvm.load {ps} : !llvm.ptr -> !llvm.ptr"));
                let sel = self.emit(format!("llvm.load {ss} : !llvm.ptr -> i32"));
                let u = self.emit(format!("llvm.mlir.poison : {EH_TY}"));
                let e = self.emit(insert(&u, &p, 0, EH_TY));
                let e = self.emit(insert(&e, &sel, 1, EH_TY));
                self.emit_void(format!("llvm.resume {e} : {EH_TY}"));
            }
            TerminatorKind::UnwindTerminate(reason) if self.unwind => self.terminate(matches!(reason, mir::UnwindTerminateReason::InCleanup)),
            TerminatorKind::Unreachable
            | TerminatorKind::UnwindResume
            | TerminatorKind::UnwindTerminate(_)
            | TerminatorKind::CoroutineDrop => self.emit_void("llvm.unreachable".into()),
            TerminatorKind::SwitchInt { discr, targets } => {
                let ty = self.operand_ty(discr);
                let d = self.imm(discr)?;
                if ty.is_bool() {
                    let t0 = targets.target_for_value(0).as_usize();
                    let t1 = targets.target_for_value(1).as_usize();
                    let w = weights(self.cold[t1], self.cold[t0]);
                    self.emit_void(format!("llvm.cond_br {d}{w}, ^bb{t1}, ^bb{t0}"));
                } else {
                    let s = self.dest_scalar(self.layout(ty))?;
                    let t = self.imm_ty(s)?;
                    let w = s.size(&self.cx).bits() as u32;
                    let mut values = Vec::new();
                    let mut dests = vec![format!("^bb{}", targets.otherwise().as_usize())];
                    for (v, bb) in targets.iter() {
                        values.push((((v << (128 - w)) as i128) >> (128 - w)).to_string());
                        dests.push(format!("^bb{}", bb.as_usize()));
                    }
                    let n = values.len();
                    let segs = vec!["0"; n].join(", ");
                    let case_values = if n == 0 {
                        String::new()
                    } else {
                        format!("case_values = dense<[{}]> : vector<{n}x{t}>, ", values.join(", "))
                    };
                    self.emit_void(format!(
                        "\"llvm.switch\"({d})[{}] <{{case_operand_segments = array<i32{}>, {case_values}operandSegmentSizes = array<i32: 1, 0, 0>}}> : ({t}) -> ()",
                        dests.join(", "),
                        if n == 0 { String::new() } else { format!(": {segs}") }
                    ));
                }
            }
            TerminatorKind::Assert { cond, expected, target, msg, unwind } => {
                let c = self.imm(cond)?;
                let fail = format!("^assert{}", self.next);
                let t = format!("^bb{}", target.as_usize());
                let (yes, no) = if *expected { (t, fail.clone()) } else { (fail.clone(), t) };
                // 断言失败那边冷（同 cg_ssa codegen_assert_terminator 的 expect）
                let w = weights(!*expected, *expected);
                self.emit_void(format!("llvm.cond_br {c}{w}, {yes}, {no}"));
                let _ = writeln!(self.body, "{fail}:");
                self.pad = self.landing(unwind);
                self.assert_failed(msg)?;
                self.pad = None;
            }
            TerminatorKind::Drop { place, target, unwind, .. } => {
                self.pad = self.landing(unwind);
                let ty = self.mono(place.ty(self.mir, self.cx.tcx).ty);
                let inst = Instance::resolve_drop_glue(self.cx.tcx, ty);
                if !ty.needs_drop(self.cx.tcx, self.cx.typing_env()) {
                    // 不需要析构（裸指针、Copy 类型 …）：什么也不做
                } else if let ty::Dynamic(..) = ty.kind() {
                    // trait 对象：虚表第 0 项是 drop_in_place
                    let (pv, _) = self.place(*place)?;
                    let (Some(data), Some(vtable)) = (pv.addr, pv.meta) else {
                        return self.unsupported("trait 对象的 drop");
                    };
                    // 不需要析构的类型这一项是空指针（同 rustc_codegen_ssa：判空后才调）
                    let f = self.vtable_slot(&vtable, 0);
                    let null = self.emit("llvm.mlir.zero : !llvm.ptr".to_string());
                    let none = self.emit(cmp("icmp", icmp_pred("eq"), &f, &null, "!llvm.ptr"));
                    let call_bb = format!("^dropcall{}", self.next);
                    self.emit_void(format!("llvm.cond_br {none}, ^bb{}, {call_bb}", target.as_usize()));
                    let _ = writeln!(self.body, "{call_bb}:");
                    self.emit_call(call(&Callee::Ptr(f), &[data], &["!llvm.ptr".to_string()], None), false);
                } else if !matches!(inst.def, InstanceKind::Shim(ty::ShimKind::DropGlue(_, None))) {
                    let (pv, _) = self.place(*place)?;
                    let (args, tys) = match (pv.addr, pv.meta) {
                        (Some(a), Some(m)) => {
                            let isz = self.cx.isize_ty().to_string();
                            (vec![a, m], vec!["!llvm.ptr".to_string(), isz])
                        }
                        (Some(a), None) => (vec![a], vec!["!llvm.ptr".to_string()]),
                        (None, _) => (vec![], vec![]),
                    };
                    let sym = self.cx.tcx.symbol_name(inst).name.to_string();
                    self.declare(&sym, &tys, None);
                    self.emit_call(call(&Callee::Symbol(sym), &args, &tys, None), false);
                }
                self.pad = None;
                self.br(*target);
            }
            TerminatorKind::Call { func, args, destination, target, unwind, .. } => {
                self.pad = self.landing(unwind);
                self.call(func, args, *destination)?;
                self.pad = None;
                match target {
                    Some(t) => self.br(*t),
                    None => self.emit_void("llvm.unreachable".into()),
                }
            }
            TerminatorKind::TailCall { .. } => return self.unsupported("尾调用 become"),
            TerminatorKind::InlineAsm { template, operands, options, targets, .. } => self.inline_asm(template, operands, *options, targets)?,
            TerminatorKind::Yield { .. } => return self.unsupported("协程 yield"),
        }
        Ok(())
    }

    /// 虚表第 `idx` 项（函数指针）
    fn vtable_slot(&mut self, vtable: &str, idx: u64) -> String {
        let psize = self.cx.tcx.data_layout.pointer_size().bytes();
        let a = self.gep(vtable, idx * psize);
        self.emit(format!("llvm.load {a} : !llvm.ptr -> !llvm.ptr"))
    }

    fn br(&mut self, bb: BasicBlock) {
        self.emit_void(format!("llvm.br ^bb{}", bb.as_usize()));
    }

    fn ret(&mut self) -> R<()> {
        let l = self.layout(self.local_ty(mir::RETURN_PLACE));
        match self.repr(l) {
            Repr::Mem if self.self_foreign() && let Some(vt) = self.c_vec(l) => {
                let addr = self.locals[0].clone().expect("返回值有地址");
                let v = self.emit(format!("llvm.load {addr} : !llvm.ptr -> {vt}"));
                self.emit_void(format!("llvm.return {v} : {vt}"));
            }
            Repr::Zst | Repr::Mem => self.emit_void("llvm.return".into()),
            Repr::Scalar(s) => {
                let addr = self.locals[0].clone().expect("返回值有地址");
                let v = self.load_scalar(&addr, s)?;
                let t = self.imm_ty(s)?;
                self.emit_void(format!("llvm.return {v} : {t}"));
            }
            Repr::Pair(..) => {
                let addr = self.locals[0].clone();
                let Val::Pair(x, y) = self.load(addr.as_deref(), l)? else { unreachable!() };
                let st = self.pair_struct(l)?;
                let u = self.emit(format!("llvm.mlir.undef : {st}"));
                let u = self.emit(insert(&u, &x, 0, &st));
                let u = self.emit(insert(&u, &y, 1, &st));
                self.emit_void(format!("llvm.return {u} : {st}"));
            }
        }
        Ok(())
    }

    fn pair_struct(&self, l: TyAndLayout<'tcx>) -> R<String> {
        match self.repr(l) {
            Repr::Pair(a, b, _) => Ok(format!("!llvm.struct<({}, {})>", self.imm_ty(a)?, self.imm_ty(b)?)),
            _ => self.unsupported("不是标量对"),
        }
    }

    fn declare(&mut self, sym: &str, params: &[String], ret: Option<&str>) {
        self.unit.decls.entry(sym.to_string()).or_insert_with(|| func_decl(sym, params, ret));
    }

    /// 指向全局分配 `id` 偏移 `off` 处的指针
    fn global_ptr(&mut self, id: AllocId, off: u64) -> R<String> {
        match self.unit.target(id) {
            Ok(Target::Symbol(name)) => {
                let base = self.emit(format!("llvm.mlir.addressof {} : !llvm.ptr", symbol_ref(&name)));
                Ok(self.gep(&base, off))
            }
            Ok(Target::Dangling(align)) => {
                let isz = self.cx.isize_ty().to_string();
                let n = self.int_const(&isz, (align.max(1) + off) as i128);
                Ok(self.emit(format!("llvm.inttoptr {n} : {isz} to !llvm.ptr")))
            }
            Err(what) => self.unsupported(what),
        }
    }

    /// 认得的内建函数：算出结果写进 `dest`，返回 `true`；不认得返回 `false`
    fn intrinsic(
        &mut self,
        def_id: rustc_span::def_id::DefId,
        gargs: ty::GenericArgs<'tcx>,
        args: &[rustc_span::Spanned<Operand<'tcx>>],
        dest: Place<'tcx>,
    ) -> R<bool> {
        let name = self.cx.tcx.item_name(def_id);
        let int = |me: &mut Self, op: &Operand<'tcx>| -> R<(String, String, u32)> {
            let l = me.layout(me.operand_ty(op));
            let Repr::Scalar(s) = me.repr(l) else { return me.unsupported("内建函数的实参不是标量") };
            let t = me.imm_ty(s)?;
            let w = t.trim_start_matches('i').parse::<u32>().map_err(|_| ()).or_else(|()| me.unsupported("内建函数的实参不是整数"))?;
            Ok((me.imm(op)?, t, w))
        };
        let v = match name.as_str() {
            // 循环移位即两个操作数相同的漏斗移位（同 rustc_codegen_llvm）：各目标的选指令选 ror / extr / rol；
            // 128 位的选指令不收，拆成两次移位
            "rotate_left" | "rotate_right" | "unchecked_funnel_shl" | "unchecked_funnel_shr"
                if self.layout(self.operand_ty(&args[0].node)).size.bytes() <= 8 =>
            {
                let funnel = name.as_str().starts_with("unchecked_funnel");
                let (a, t, _) = int(self, &args[0].node)?;
                let b = if funnel { int(self, &args[1].node)?.0 } else { a.clone() };
                let (n, nt, _) = int(self, &args[if funnel { 2 } else { 1 }].node)?;
                let n = self.int_resize(&n, &nt, &t, false);
                let f = if matches!(name.as_str(), "rotate_left" | "unchecked_funnel_shl") { "fshl" } else { "fshr" };
                self.emit(format!("\"llvm.intr.{f}\"({a}, {b}, {n}) : ({t}, {t}, {t}) -> {t}"))
            }
            "rotate_left" | "rotate_right" => {
                let (x, t, w) = int(self, &args[0].node)?;
                let (n, nt, _) = int(self, &args[1].node)?;
                let n = self.int_resize(&n, &nt, &t, false);
                let mask = self.int_const(&t, i128::from(w - 1));
                let wc = self.int_const(&t, i128::from(w));
                let a = self.emit(format!("llvm.and {n}, {mask} : {t}"));
                let wn = self.emit(format!("llvm.sub {wc}, {n} : {t}"));
                let b = self.emit(format!("llvm.and {wn}, {mask} : {t}"));
                let (first, second) = if name.as_str() == "rotate_left" { ("shl", "lshr") } else { ("lshr", "shl") };
                let p = self.emit(format!("llvm.{first} {x}, {a} : {t}"));
                let q = self.emit(format!("llvm.{second} {x}, {b} : {t}"));
                self.emit(format!("llvm.or {p}, {q} : {t}"))
            }
            // n < 位宽；n = 0 时另一半移出 w 位，拆成先移 1 位再移 w-1-n 位
            "unchecked_funnel_shl" | "unchecked_funnel_shr" => {
                let (a, t, w) = int(self, &args[0].node)?;
                let (b, _, _) = int(self, &args[1].node)?;
                let (n, nt, _) = int(self, &args[2].node)?;
                let n = self.int_resize(&n, &nt, &t, false);
                let one = self.int_const(&t, 1);
                let wm1 = self.int_const(&t, i128::from(w - 1));
                let rest = self.emit(format!("llvm.sub {wm1}, {n} : {t}"));
                let (main, other, near, far) = if name.as_str() == "unchecked_funnel_shl" { (&a, &b, "shl", "lshr") } else { (&b, &a, "lshr", "shl") };
                let p = self.emit(format!("llvm.{near} {main}, {n} : {t}"));
                let q = self.emit(format!("llvm.{far} {other}, {one} : {t}"));
                let q = self.emit(format!("llvm.{far} {q}, {rest} : {t}"));
                self.emit(format!("llvm.or {p}, {q} : {t}"))
            }
            // `llvm.intr.ctpop`（选指令按目标选：aarch64 `cnt` + `addv`，其余 SWAR）；128 位：高低两半各数再相加
            "ctpop" => {
                let (x, t, w) = int(self, &args[0].node)?;
                let (v, vt) = if w > 64 {
                    let lo = self.emit(format!("llvm.trunc {x} : {t} to i64"));
                    let sh = self.int_const(&t, 64);
                    let hi = self.emit(format!("llvm.lshr {x}, {sh} : {t}"));
                    let hi = self.emit(format!("llvm.trunc {hi} : {t} to i64"));
                    let a = self.emit(format!("llvm.intr.ctpop({lo}) : (i64) -> i64"));
                    let b = self.emit(format!("llvm.intr.ctpop({hi}) : (i64) -> i64"));
                    (self.emit(format!("llvm.add {a}, {b} : i64")), String::from("i64"))
                } else {
                    (self.emit(format!("llvm.intr.ctpop({x}) : ({t}) -> {t}")), t)
                };
                let (_, dl) = self.place(dest)?;
                let Repr::Scalar(ds) = self.repr(dl) else { return self.unsupported("ctpop 的结果不是标量") };
                let dt = self.imm_ty(ds)?;
                self.int_resize(&v, &vt, &dt, false)
            }
            "disjoint_bitor" => {
                let (a, t, _) = int(self, &args[0].node)?;
                let (b, _, _) = int(self, &args[1].node)?;
                self.emit(format!("llvm.or {a}, {b} : {t}"))
            }
            // catch_unwind(try_fn, data, catch_fn)：不生成展开时（同 panic=abort 时的 rustc_codegen_ssa）直接调 try_fn(data)，
            // 结果 0（没有捕获到 panic）；生成展开时同 cg_ssa 的 `codegen_gnu_try`：invoke try_fn(data)，
            // 落地块里捕获一切（catch null），把异常对象指针交给 catch_fn(data, ptr)，结果 1
            "catch_unwind" => {
                let f = self.imm(&args[0].node)?;
                let data = self.imm(&args[1].node)?;
                let ptr = "!llvm.ptr".to_string();
                if !self.unwind {
                    self.emit_void(call(&Callee::Ptr(f), &[data], &[ptr], None));
                    self.int_const("i32", 0)
                } else {
                    let catch = self.imm(&args[2].node)?;
                    self.personality = true;
                    let null = self.emit("llvm.mlir.zero : !llvm.ptr".to_string());
                    let n = self.next;
                    self.next += 1;
                    let (ok, caught, join) = (format!("^tryok{n}"), format!("^trycatch{n}"), format!("^tryjoin{n}"));
                    self.emit_void(to_invoke(&call(&Callee::Ptr(f), &[data.clone()], &[ptr.clone()], None), &ok, &caught));
                    let _ = writeln!(self.body, "{caught}:");
                    let e = self.emit(format!("llvm.landingpad (catch {null} : !llvm.ptr) : {EH_TY}"));
                    let exn = self.emit(extract(&e, 0, EH_TY));
                    self.emit_void(call(&Callee::Ptr(catch), &[data, exn], &[ptr.clone(), ptr], None));
                    let one = self.int_const("i32", 1);
                    self.emit_void(format!("llvm.br {join}({one} : i32)"));
                    let _ = writeln!(self.body, "{ok}:");
                    let zero = self.int_const("i32", 0);
                    self.emit_void(format!("llvm.br {join}({zero} : i32)"));
                    let r = self.fresh();
                    let _ = writeln!(self.body, "{join}({r}: i32):");
                    r
                }
            }
            // 只是提示：原样返回 / 什么也不做
            "likely" | "unlikely" => self.imm(&args[0].node)?,
            "cold_path" | "assume" => return Ok(true),
            // (src, dst, count)：count 个元素；copy 可以重叠
            "copy" | "copy_nonoverlapping" | "write_bytes" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).expect("指针实参");
                let size = self.cx.size_of(pointee);
                let isz = self.cx.isize_ty().to_string();
                let count = self.imm(&args[2].node)?;
                let k = self.int_const(&isz, size as i128);
                let n = self.emit(format!("llvm.mul {count}, {k} : {isz}"));
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                match name.as_str() {
                    "copy" => self.libcall("memmove", &[(b, "!llvm.ptr".into()), (a, "!llvm.ptr".into()), (n, isz)]),
                    "copy_nonoverlapping" => self.memcpy_n(&b, &a, &n),
                    _ => {
                        // write_bytes(dst, val: u8, count)
                        let v = self.int_resize(&b, "i8", "i32", false);
                        self.libcall("memset", &[(a, "!llvm.ptr".into()), (v, "i32".into()), (n, isz)]);
                    }
                }
                return Ok(true);
            }
            // 交换两处的 T（同 rustc_codegen_ssa）：标量读出来对调写回；其余经一块临时内存做三次定长拷贝，
            // 交给 sroa / mem2reg 拆成寄存器读写（不走 core 里按字节数循环的通用实现）
            "typed_swap_nonoverlapping" => {
                let l = self.layout(gargs.type_at(0));
                let size = l.size.bytes();
                let x = self.imm(&args[0].node)?;
                let y = self.imm(&args[1].node)?;
                if let Repr::Scalar(s) = self.repr(l) {
                    let (a, b) = (self.load_scalar(&x, s)?, self.load_scalar(&y, s)?);
                    self.store_scalar(&b, &x, s)?;
                    self.store_scalar(&a, &y, s)?;
                } else if size > 0 {
                    let tmp = self.alloca(size, l.align.bytes());
                    self.memcpy(&tmp, &x, size);
                    self.memcpy(&x, &y, size);
                    self.memcpy(&y, &tmp, size);
                }
                return Ok(true);
            }
            // 类型不满足要求时 rustc 在这里 panic；无人居住的类型直接陷入，其余什么也不做
            "assert_inhabited" | "assert_zero_valid" | "assert_mem_uninitialized_valid" => {
                if name.as_str() == "assert_inhabited" && self.layout(gargs.type_at(0)).is_uninhabited() {
                    self.emit_void("\"llvm.intr.trap\"() : () -> ()".into());
                }
                return Ok(true);
            }
            "caller_location" => self.caller_location()?,
            // 原样返回（还没有让优化看不穿的手段）
            "black_box" => {
                let v = self.operand(&args[0].node)?;
                let (dpv, dl) = self.place(dest)?;
                self.store(v, dpv.addr.as_deref(), dl)?;
                return Ok(true);
            }
            "abort_immediate" => {
                self.emit_void("\"llvm.intr.trap\"() : () -> ()".into());
                return Ok(true);
            }
            // 指针差：按元素个数；unsigned 版保证 ptr >= base
            "ptr_offset_from" | "ptr_offset_from_unsigned" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).expect("指针实参");
                let size = self.cx.size_of(pointee);
                let isz = self.cx.isize_ty().to_string();
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let a = self.emit(format!("llvm.ptrtoint {a} : !llvm.ptr to {isz}"));
                let b = self.emit(format!("llvm.ptrtoint {b} : !llvm.ptr to {isz}"));
                let d = self.emit(format!("llvm.sub {a}, {b} : {isz}"));
                if size == 1 {
                    d
                } else {
                    let k = self.int_const(&isz, size as i128);
                    let div = if name.as_str() == "ptr_offset_from" { "sdiv" } else { "udiv" };
                    self.emit(format!("llvm.{div} {d}, {k} : {isz}"))
                }
            }
            // 按元素个数偏移（可越界，回绕）
            "arith_offset" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).expect("指针实参");
                let size = self.cx.size_of(pointee);
                let isz = self.cx.isize_ty().to_string();
                let p = self.imm(&args[0].node)?;
                let n = self.imm(&args[1].node)?;
                self.emit(gep_dyn(&p, &n, &isz, size, GEP_NONE))
            }
            "size_of_val" | "align_of_val" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).expect("指针实参");
                let size = name.as_str() == "size_of_val";
                self.size_or_align_of_val(pointee, &args[0].node, size)?
            }
            // 两段同类型的内存逐字节相等（`[u8; N] == [u8; N]` 等）：大小是编译期常量；同 rustc_codegen_ssa，比较交给 memcmp
            "raw_eq" => {
                let pointee = self.operand_ty(&args[0].node).builtin_deref(true).expect("指针实参");
                let size = self.layout(pointee).size.bytes();
                if size == 0 {
                    self.emit("llvm.mlir.constant(true) : i1".into())
                } else {
                    let isz = self.cx.isize_ty().to_string();
                    let a = self.imm(&args[0].node)?;
                    let b = self.imm(&args[1].node)?;
                    let n = self.int_const(&isz, size as i128);
                    let tys = ["!llvm.ptr".to_string(), "!llvm.ptr".to_string(), isz];
                    self.declare("memcmp", &tys, Some("i32"));
                    let r = self.emit(call(&Callee::Symbol("memcmp".into()), &[a, b, n], &tys, Some("i32")));
                    let zero = self.int_const("i32", 0);
                    self.emit(cmp("icmp", icmp_pred("eq"), &r, &zero, "i32"))
                }
            }
            "compare_bytes" => {
                let isz = self.cx.isize_ty().to_string();
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let n = self.imm(&args[2].node)?;
                let tys = ["!llvm.ptr".to_string(), "!llvm.ptr".to_string(), isz];
                self.declare("memcmp", &tys, Some("i32"));
                self.emit(call(&Callee::Symbol("memcmp".into()), &[a, b, n], &tys, Some("i32")))
            }
            // 结果是 u32
            "ctlz" | "ctlz_nonzero" | "cttz" | "cttz_nonzero" => {
                let (x, t, _) = int(self, &args[0].node)?;
                let which = if name.as_str().starts_with("ctlz") { "ctlz" } else { "cttz" };
                let poison = name.as_str().ends_with("_nonzero");
                let n = self.emit(format!("\"llvm.intr.{which}\"({x}) <{{is_zero_poison = {poison}}}> : ({t}) -> {t}"));
                self.int_resize(&n, &t, "i32", false)
            }
            "bswap" | "bitreverse" => {
                let (x, t, w) = int(self, &args[0].node)?;
                if w == 8 && name.as_str() == "bswap" {
                    x
                } else {
                    self.emit(format!("llvm.intr.{name}({x}) : ({t}) -> {t}"))
                }
            }
            "saturating_add" | "saturating_sub" => {
                let (a, t, _) = int(self, &args[0].node)?;
                let (b, _, _) = int(self, &args[1].node)?;
                let signed = self.operand_ty(&args[0].node).is_signed();
                let op = if name.as_str() == "saturating_add" { "add" } else { "sub" };
                self.emit(format!("llvm.intr.{}{op}.sat({a}, {b}) : ({t}, {t}) -> {t}", if signed { "s" } else { "u" }))
            }
            // 整除（余数为 0 由调用者保证）
            "exact_div" => {
                let (a, t, _) = int(self, &args[0].node)?;
                let (b, _, _) = int(self, &args[1].node)?;
                let div = if self.operand_ty(&args[0].node).is_signed() { "sdiv" } else { "udiv" };
                self.emit(format!("llvm.{div} {a}, {b} : {t}"))
            }
            // 标量用 volatile 的 llvm.load / llvm.store；聚合按普通读写（同 rustc_codegen_ssa 对聚合退化成 memcpy）
            "volatile_load" | "unaligned_volatile_load" => {
                let p = self.imm(&args[0].node)?;
                let (dpv, dl) = self.place(dest)?;
                let v = match self.repr(dl) {
                    Repr::Scalar(s) => Val::Imm(self.volatile_load(&p, s)?),
                    _ => self.load(Some(&p), dl)?,
                };
                self.store(v, dpv.addr.as_deref(), dl)?;
                return Ok(true);
            }
            "volatile_store" | "unaligned_volatile_store" => {
                let p = self.imm(&args[0].node)?;
                let l = self.layout(self.operand_ty(&args[1].node));
                let v = self.operand(&args[1].node)?;
                match (v, self.repr(l)) {
                    (Val::Imm(x), Repr::Scalar(s)) => self.volatile_store(&x, &p, s)?,
                    (v, _) => self.store(v, Some(&p), l)?,
                }
                return Ok(true);
            }
            n if n.starts_with("atomic_") => return self.atomic(n, gargs, args, dest),
            n if n.starts_with("simd_") => return self.simd(n, args, dest),
            _ => return Ok(false),
        };
        let (dpv, dl) = self.place(dest)?;
        self.store(Val::Imm(v), dpv.addr.as_deref(), dl)?;
        Ok(true)
    }

    /// `size_of_val` / `align_of_val`：定长类型是常量；切片、`str` 按长度；trait 对象查虚表（第 1、2 项）
    fn size_or_align_of_val(&mut self, pointee: Ty<'tcx>, ptr: &Operand<'tcx>, size: bool) -> R<String> {
        let isz = self.cx.isize_ty().to_string();
        let l = self.layout(pointee);
        if l.is_sized() {
            let v = if size { l.size.bytes() } else { l.align.bytes() };
            return Ok(self.int_const(&isz, v as i128));
        }
        let Val::Pair(_, meta) = self.operand(ptr)? else { return self.unsupported("不定长类型的指针不是胖指针") };
        let (s, a) = self.size_and_align_of_dst(l, &meta)?;
        Ok(if size { s } else { a })
    }

    /// 不定长类型（元数据 `meta`）的（大小，对齐），同 rustc_codegen_ssa 的 `size_and_align_of_dst`：
    /// 切片 / str 按元素个数，trait 对象读虚表，结构体 / 元组是定长前缀加不定长的末字段（按两者较大的对齐向上取整）
    fn size_and_align_of_dst(&mut self, l: TyAndLayout<'tcx>, meta: &str) -> R<(String, String)> {
        let isz = self.cx.isize_ty().to_string();
        match l.ty.kind() {
            ty::Slice(_) | ty::Str => {
                let elem = match l.ty.kind() {
                    ty::Slice(e) => self.layout(*e),
                    _ => self.layout(self.cx.tcx.types.u8),
                };
                let k = self.int_const(&isz, elem.size.bytes() as i128);
                let s = if elem.size.bytes() == 1 { meta.to_string() } else { self.emit(format!("llvm.mul {meta}, {k} : {isz}")) };
                Ok((s, self.int_const(&isz, elem.align.bytes() as i128)))
            }
            ty::Dynamic(..) => {
                let psize = self.cx.tcx.data_layout.pointer_size().bytes();
                let sa = self.gep(meta, psize);
                let s = self.emit(format!("llvm.load {sa} : !llvm.ptr -> {isz}"));
                let aa = self.gep(meta, 2 * psize);
                let a = self.emit(format!("llvm.load {aa} : !llvm.ptr -> {isz}"));
                Ok((s, a))
            }
            ty::Adt(..) | ty::Tuple(..) => {
                let n = l.fields.count();
                if n == 0 {
                    return self.unsupported(format!("`{}` 的 size_of_val / align_of_val", l.ty));
                }
                let last = l.field(&self.cx, n - 1);
                let offset = l.fields.offset(n - 1).bytes();
                let (ts, ta) = self.size_and_align_of_dst(last, meta)?;
                let off = self.int_const(&isz, offset as i128);
                let s = self.emit(format!("llvm.add {off}, {ts} : {isz}"));
                // 对齐：前缀的对齐与末字段的取大（packed 结构体按其自身的对齐）
                let a = if matches!(l.ty.kind(), ty::Adt(d, _) if d.repr().packed()) {
                    self.int_const(&isz, l.align.bytes() as i128)
                } else {
                    let pa = self.int_const(&isz, l.align.bytes() as i128);
                    let gt = self.emit(cmp("icmp", icmp_pred("ugt"), &ta, &pa, &isz));
                    self.emit(format!("llvm.select {gt}, {ta}, {pa} : i1, {isz}"))
                };
                // 大小向上取整到对齐
                let one = self.int_const(&isz, 1);
                let am1 = self.emit(format!("llvm.sub {a}, {one} : {isz}"));
                let up = self.emit(format!("llvm.add {s}, {am1} : {isz}"));
                let zero = self.int_const(&isz, 0);
                let neg = self.emit(format!("llvm.sub {zero}, {a} : {isz}"));
                let s = self.emit(format!("llvm.and {up}, {neg} : {isz}"));
                Ok((s, a))
            }
            _ => self.unsupported(format!("`{}` 的 size_of_val / align_of_val", l.ty)),
        }
    }

    /// SIMD 内建函数：向量放在内存里（布局是 `Repr::Mem`），逐个元素展开成标量运算（不依赖目标有向量指令）。
    /// `splat`；逐元素的算术 / 位运算 / 比较（整数与浮点；比较结果的元素是全 1 / 0）、取负 / 绝对值 / 开方；
    /// 取元素 / 插元素（`extract` / `insert`，含 `_dyn`）、逐元素转换（`cast` / `as`）；以下只做整数元素：`select`、`shuffle`、
    /// `bitmask`（第 i 位是第 i 个元素的最高位，结果是整数）、`reduce_{and,or,xor,add,all,any}`
    /// aarch64 上 NEON 选指令接得住的向量：元素 i8 / i16 / i32 / f32 的 128 位或 64 位，元素 i64 / f64 的 128 位
    /// （llvm-sroa 认向量后栈上的整向量临时区会提升成 SSA 向量，两道的 64 位元素不再经内存拼进 / 拆出 q 寄存器）
    fn neon_vector(&self, n: u64, s: Scalar, t: &str) -> bool {
        let bits = n * s.size(&self.cx).bits();
        self.cx.tcx.sess.target.arch == rustc_target::spec::Arch::AArch64
            // 128 位整个做；64 位（`uint8x8_t` 等）放在 q 寄存器的低半做，见 [`Self::vload`]
            && match t {
                "i8" | "i16" | "i32" | "f32" => matches!(bits, 64 | 128),
                "i64" | "f64" => bits == 128,
                _ => false,
            }
    }

    /// NEON 路径上向量的道数：总按 128 位算（64 位的向量放在低半，高半的道跟着算、结果不用）
    fn neon_lanes(&self, s: Scalar) -> u64 {
        128 / s.size(&self.cx).bits()
    }

    /// 从 `addr` 读 `n` 道 `t` 的向量，得 128 位的 `vector<道数 x t>`（[`Self::neon_lanes`]）；
    /// 64 位的读成 `i64` 放进全 0 向量的第 0 道（选成一条 `fmov d, x`）
    fn vload(&mut self, addr: &str, n: u64, s: Scalar, t: &str) -> String {
        let w = self.neon_lanes(s);
        if n == w {
            return self.emit(format!("llvm.load {addr} : !llvm.ptr -> vector<{w}x{t}>"));
        }
        let x = self.emit(format!("llvm.load {addr} : !llvm.ptr -> i64"));
        let z = self.emit("llvm.mlir.zero : vector<2xi64>".to_string());
        let c = self.int_const("i64", 0);
        let v = self.emit(format!("llvm.insertelement {x}, {z}[{c} : i64] : vector<2xi64>"));
        self.emit(format!("llvm.bitcast {v} : vector<2xi64> to vector<{w}x{t}>"))
    }

    /// 把 [`Self::vload`] 形式的向量 `v`（`vector<道数 x t>`）写回 `addr` 的 `n` 道：64 位的只写低半
    fn vstore(&mut self, v: &str, addr: &str, n: u64, s: Scalar, t: &str) {
        let w = self.neon_lanes(s);
        if n == w {
            let _ = writeln!(self.body, "  llvm.store {v}, {addr} : vector<{w}x{t}>, !llvm.ptr");
            return;
        }
        let b = self.emit(format!("llvm.bitcast {v} : vector<{w}x{t}> to vector<2xi64>"));
        let c = self.int_const("i64", 0);
        let x = self.emit(format!("llvm.extractelement {b}[{c} : i64] : vector<2xi64>"));
        let _ = writeln!(self.body, "  llvm.store {x}, {addr} : i64, !llvm.ptr");
    }

    fn simd(&mut self, name: &str, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> R<bool> {
        let tcx = self.cx.tcx;
        // 向量的（地址，元素个数，元素标量，元素是否有符号）
        let vector = |me: &mut Self, op: &Operand<'tcx>| -> R<(String, u64, Scalar, bool)> {
            let ty = me.operand_ty(op);
            if !ty.is_simd() {
                return me.unsupported("SIMD 内建函数的实参不是向量");
            }
            let (n, et) = ty.simd_size_and_type(tcx);
            let Repr::Scalar(s) = me.repr(me.layout(et)) else { return me.unsupported("SIMD 元素不是标量") };
            if !matches!(s.primitive(), Primitive::Int(..)) {
                return me.unsupported(format!("SIMD 元素类型 `{et}`"));
            }
            let Val::Mem(addr) = me.operand(op)? else { return me.unsupported("SIMD 向量不在内存里") };
            Ok((addr, n, s, et.is_signed()))
        };
        let lane = |me: &mut Self, addr: &str, s: Scalar, i: u64| -> R<String> {
            let a = me.gep(addr, i * s.size(&me.cx).bytes());
            me.load_scalar(&a, s)
        };
        let (dpv, dl) = self.place(dest)?;
        let daddr = dpv.addr.clone();
        // 结果向量：逐元素写回
        let out = |me: &mut Self, vals: Vec<String>| -> R<bool> {
            let Some(daddr) = daddr.as_deref() else { return Ok(true) };
            let (_, et) = dl.ty.simd_size_and_type(tcx);
            let Repr::Scalar(s) = me.repr(me.layout(et)) else { return me.unsupported("SIMD 元素不是标量") };
            let sz = s.size(&me.cx).bytes();
            for (i, v) in vals.into_iter().enumerate() {
                let a = me.gep(daddr, i as u64 * sz);
                me.store_scalar(&v, &a, s)?;
            }
            Ok(true)
        };
        // 任意标量元素的向量（取元素、插元素、逐元素转换不限于整数）：（地址，元素个数，元素标量，元素类型）
        let any_vector = |me: &mut Self, op: &Operand<'tcx>| -> R<(String, u64, Scalar, Ty<'tcx>)> {
            let ty = me.operand_ty(op);
            if !ty.is_simd() {
                return me.unsupported("SIMD 内建函数的实参不是向量");
            }
            let (n, et) = ty.simd_size_and_type(tcx);
            let Repr::Scalar(s) = me.repr(me.layout(et)) else { return me.unsupported("SIMD 元素不是标量") };
            let Val::Mem(addr) = me.operand(op)? else { return me.unsupported("SIMD 向量不在内存里") };
            Ok((addr, n, s, et))
        };
        // 元素下标（u32），零扩展成指针宽度
        let index = |me: &mut Self, op: &Operand<'tcx>| -> R<String> {
            let Repr::Scalar(ks) = me.repr(me.layout(me.operand_ty(op))) else { return me.unsupported("SIMD 下标不是标量") };
            let kt = me.imm_ty(ks)?;
            let k = me.imm(op)?;
            let isz = me.cx.isize_ty().to_string();
            Ok(me.int_resize(&k, &kt, &isz, false))
        };
        match name {
            // 下标可以是常量或运行时的值（_dyn），都按地址取
            "simd_extract" | "simd_extract_dyn" => {
                let (a, _, s, _) = any_vector(self, &args[0].node)?;
                let k = index(self, &args[1].node)?;
                let isz = self.cx.isize_ty().to_string();
                let at = self.emit(gep_dyn(&a, &k, &isz, s.size(&self.cx).bytes(), GEP_INBOUNDS_NUW));
                let v = self.load_scalar(&at, s)?;
                self.store(Val::Imm(v), daddr.as_deref(), dl)?;
                Ok(true)
            }
            // 先逐元素拷出原向量（目的可能就是源），再改第 k 个
            "simd_insert" | "simd_insert_dyn" => {
                let (a, n, s, _) = any_vector(self, &args[0].node)?;
                let x = self.imm(&args[2].node)?;
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    vals.push(lane(self, &a, s, i)?);
                }
                out(self, vals)?;
                let Some(d) = daddr.as_deref() else { return Ok(true) };
                let k = index(self, &args[1].node)?;
                let isz = self.cx.isize_ty().to_string();
                let at = self.emit(gep_dyn(d, &k, &isz, s.size(&self.cx).bytes(), GEP_INBOUNDS_NUW));
                self.store_scalar(&x, &at, s)?;
                Ok(true)
            }
            // 逐元素数值转换：整数按源的符号扩展 / 截断；浮点 ↔ 整数；浮点之间扩展 / 截断。
            // simd_as 的浮点转整数饱和（同 `as`），simd_cast 的越界是未定义行为，同样按饱和做
            "simd_cast" | "simd_as" => {
                let (a, n, s, et) = any_vector(self, &args[0].node)?;
                let (_, dt) = dl.ty.simd_size_and_type(tcx);
                let Repr::Scalar(ds) = self.repr(self.layout(dt)) else { return self.unsupported("SIMD 元素不是标量") };
                let (st, tt) = (self.mem_ty(s)?, self.mem_ty(ds)?);
                let (fi, ti) = (et.is_floating_point(), dt.is_floating_point());
                let bits = |t: &str| -> u64 {
                    match t {
                        "f32" => 32,
                        "f64" => 64,
                        "f16" => 16,
                        "f128" => 128,
                        _ => t.trim_start_matches('i').parse().unwrap_or(64),
                    }
                };
                // aarch64 上整数宽窄转换整个向量做（同 cg_llvm 的 trunc / zext / sext 向量）：
                // - 扩展：源 64 位、结果 128 位（u8x8 → u16x8、u32x2 → u64x2）：读进来的 128 位取低半（shufflevector），再整个
                //   zext / sext（选成 ushll / sshll，与 mul / add 合成 umull / umlal）；
                // - 截断：源 128 位、结果 64 位（u16x8 → u8x8，memchr 的 vshrn_n_u16）：整个 trunc（xtn，前面的右移合成 shrn），
                //   64 位的结果直接按短向量写回。
                // 别的形状仍逐元素
                let (sb, db) = (n * bits(&st), n * bits(&tt));
                if !fi && !ti && self.neon_vector(n, s, &st) && self.neon_vector(n, ds, &tt) && ((sb == 64 && db == 128) || (sb == 128 && db == 64)) {
                    let w = self.neon_lanes(s);
                    let v = self.vload(&a, n, s, &st);
                    let r = if sb == 64 {
                        let mask: Vec<String> = (0..n).map(|k| format!("{k}")).collect();
                        let lo = self.emit(format!("llvm.shufflevector {v}, {v} [{}] : vector<{w}x{st}>", mask.join(", ")));
                        let ext = if et.is_signed() { "sext" } else { "zext" };
                        self.emit(format!("llvm.{ext} {lo} : vector<{n}x{st}> to vector<{n}x{tt}>"))
                    } else {
                        self.emit(format!("llvm.trunc {v} : vector<{n}x{st}> to vector<{n}x{tt}>"))
                    };
                    if let Some(d) = daddr.as_deref() {
                        if db == 128 {
                            self.vstore(&r, d, n, ds, &tt);
                        } else {
                            let _ = writeln!(self.body, "  llvm.store {r}, {d} : vector<{n}x{tt}>, !llvm.ptr");
                        }
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = lane(self, &a, s, i)?;
                    let v = match (fi, ti) {
                        (false, false) => self.int_resize(&x, &st, &tt, et.is_signed()),
                        (false, true) => {
                            let op = if et.is_signed() { "sitofp" } else { "uitofp" };
                            self.emit(format!("llvm.{op} {x} : {st} to {tt}"))
                        }
                        (true, false) => self.float_to_int(&x, &st, &tt, dt.is_signed()),
                        (true, true) if bits(&st) < bits(&tt) => self.emit(format!("llvm.fpext {x} : {st} to {tt}")),
                        (true, true) if bits(&st) > bits(&tt) => self.emit(format!("llvm.fptrunc {x} : {st} to {tt}")),
                        (true, true) => x,
                    };
                    vals.push(v);
                }
                out(self, vals)
            }
            "simd_splat" => {
                let (n, et) = dl.ty.simd_size_and_type(tcx);
                let x = self.imm(&args[0].node)?;
                // aarch64 上 NEON 认得的向量：insertelement + shufflevector 铺满后整个写回（同 cg_llvm 的 splat；
                // 逐道写的话 SROA 回读时拼成 N 次 insertelement，常量铺满也看不出是常量——memchr 的 vdupq_n_u16(4) 移位量）
                if let Repr::Scalar(s) = self.repr(self.layout(et))
                    && let Ok(t) = self.mem_ty(s)
                    && self.neon_vector(n, s, &t)
                    && let Some(d) = daddr.as_deref()
                {
                    let w = self.neon_lanes(s);
                    let p = self.emit(format!("llvm.mlir.poison : vector<{w}x{t}>"));
                    let c = self.int_const("i64", 0);
                    let v = self.emit(format!("llvm.insertelement {x}, {p}[{c} : i64] : vector<{w}x{t}>"));
                    let mask: Vec<&str> = (0..w).map(|_| "0").collect();
                    let sp = self.emit(format!("llvm.shufflevector {v}, {v} [{}] : vector<{w}x{t}>", mask.join(", ")));
                    let d = d.to_string();
                    self.vstore(&sp, &d, n, s, &t);
                    return Ok(true);
                }
                out(self, vec![x; n as usize])
            }
            "simd_add" | "simd_sub" | "simd_mul" | "simd_div" | "simd_rem" | "simd_and" | "simd_or" | "simd_xor" | "simd_shl" | "simd_shr" | "simd_eq" | "simd_ne"
            | "simd_lt" | "simd_le" | "simd_gt" | "simd_ge" => {
                let (a, n, s, et) = any_vector(self, &args[0].node)?;
                let (b, _, _, _) = any_vector(self, &args[1].node)?;
                let t = self.mem_ty(s)?;
                let (signed, float) = (et.is_signed(), et.is_floating_point());
                // 比较：整数用 icmp 的谓词名，浮点用 FCmpPredicate 的编号（oeq=1 ogt=2 oge=3 olt=4 ole=5 une=13）
                let pred = |p: &str| if signed { format!("s{p}") } else { format!("u{p}") };
                let cmp_of: Option<(&str, u32)> = match (name, float) {
                    ("simd_eq", false) => Some(("icmp", icmp_pred("eq"))),
                    ("simd_ne", false) => Some(("icmp", icmp_pred("ne"))),
                    ("simd_lt", false) => Some(("icmp", icmp_pred(&pred("lt")))),
                    ("simd_le", false) => Some(("icmp", icmp_pred(&pred("le")))),
                    ("simd_gt", false) => Some(("icmp", icmp_pred(&pred("gt")))),
                    ("simd_ge", false) => Some(("icmp", icmp_pred(&pred("ge")))),
                    ("simd_eq", true) => Some(("fcmp", 1)),
                    ("simd_ne", true) => Some(("fcmp", 13)),
                    ("simd_lt", true) => Some(("fcmp", 4)),
                    ("simd_le", true) => Some(("fcmp", 5)),
                    ("simd_gt", true) => Some(("fcmp", 2)),
                    ("simd_ge", true) => Some(("fcmp", 3)),
                    _ => None,
                };
                let op = match (name, float) {
                    ("simd_add", false) => "add",
                    ("simd_sub", false) => "sub",
                    ("simd_mul", false) => "mul",
                    ("simd_div", false) if signed => "sdiv",
                    ("simd_div", false) => "udiv",
                    ("simd_rem", false) if signed => "srem",
                    ("simd_rem", false) => "urem",
                    ("simd_and", false) => "and",
                    ("simd_or", false) => "or",
                    ("simd_xor", false) => "xor",
                    ("simd_shl", false) => "shl",
                    ("simd_shr", false) if signed => "ashr",
                    ("simd_shr", false) => "lshr",
                    ("simd_add", true) => "fadd",
                    ("simd_sub", true) => "fsub",
                    ("simd_mul", true) => "fmul",
                    ("simd_div", true) => "fdiv",
                    ("simd_rem", true) => "frem",
                    _ if cmp_of.is_some() => "",
                    _ => return self.unsupported(format!("浮点向量的 `{name}`")),
                };
                // aarch64 上正好 128 位、NEON 选指令接得住的：整个向量读进来做一次（`vector<NxT>` 的 llvm op），不逐元素展开
                // NEON 没有整数除 / 取余
                let neon_op = !matches!(op, "sdiv" | "udiv" | "srem" | "urem" | "frem");
                // 比较的结果元素与操作数同宽时才整个做（结果也是同样的 128 / 64 位向量）
                let dscalar = match self.repr(self.layout(dl.ty.simd_size_and_type(tcx).1)) {
                    Repr::Scalar(ds) => Some(ds),
                    _ => None,
                };
                let same_width = cmp_of.is_none() || dscalar.is_some_and(|ds| ds.size(&self.cx) == s.size(&self.cx));
                if neon_op && same_width && self.neon_vector(n, s, &t) {
                    let w = self.neon_lanes(s);
                    let vt = format!("vector<{w}x{t}>");
                    let va = self.vload(&a, n, s, &t);
                    let vb = self.vload(&b, n, s, &t);
                    let (r, rs) = match (cmp_of, dscalar) {
                        (Some((kind, p)), Some(ds)) => {
                            let dt = self.mem_ty(ds)?;
                            let c = self.emit(format!("\"llvm.{kind}\"({va}, {vb}) <{{predicate = {p} : i64}}> : ({vt}, {vt}) -> vector<{w}xi1>"));
                            (self.emit(format!("llvm.sext {c} : vector<{w}xi1> to vector<{w}x{dt}>")), ds)
                        }
                        _ => (self.emit(format!("llvm.{op} {va}, {vb} : {vt}")), s),
                    };
                    if let Some(d) = daddr.as_deref() {
                        let rt = self.mem_ty(rs)?;
                        self.vstore(&r, d, n, rs, &rt);
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = lane(self, &a, s, i)?;
                    let y = lane(self, &b, s, i)?;
                    let v = match cmp_of {
                        // 结果元素全 1 / 0：i1 符号扩展
                        Some((kind, p)) => {
                            let (_, dt) = dl.ty.simd_size_and_type(tcx);
                            let Repr::Scalar(ds) = self.repr(self.layout(dt)) else { return self.unsupported("SIMD 元素不是标量") };
                            let dt = self.mem_ty(ds)?;
                            let c = self.emit(cmp(kind, p, &x, &y, &t));
                            self.emit(format!("llvm.sext {c} : i1 to {dt}"))
                        }
                        None => self.emit(format!("llvm.{op} {x}, {y} : {t}")),
                    };
                    vals.push(v);
                }
                out(self, vals)
            }
            // 逐元素一元：取负、绝对值、开方（浮点），取负（整数）
            "simd_neg" | "simd_fabs" | "simd_fsqrt" => {
                let (a, n, s, et) = any_vector(self, &args[0].node)?;
                let t = self.mem_ty(s)?;
                let float = et.is_floating_point();
                // aarch64 上 128 位的取负：整个向量做（整数 0 - x，浮点 fneg），选成 NEON
                if name == "simd_neg" && self.neon_vector(n, s, &t) {
                    let vt = format!("vector<{}x{t}>", self.neon_lanes(s));
                    let x = self.vload(&a, n, s, &t);
                    let r = if float {
                        self.emit(format!("llvm.fneg {x} : {vt}"))
                    } else {
                        let z = self.emit(format!("llvm.mlir.zero : {vt}"));
                        self.emit(format!("llvm.sub {z}, {x} : {vt}"))
                    };
                    if let Some(d) = daddr.as_deref() {
                        self.vstore(&r, d, n, s, &t);
                    }
                    return Ok(true);
                }
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let x = lane(self, &a, s, i)?;
                    vals.push(match (name, float) {
                        ("simd_neg", true) => self.emit(format!("llvm.fneg {x} : {t}")),
                        ("simd_neg", false) => {
                            let z = self.int_const(&t, 0);
                            self.emit(format!("llvm.sub {z}, {x} : {t}"))
                        }
                        ("simd_fabs", true) => self.emit(format!("llvm.intr.fabs({x}) : ({t}) -> {t}")),
                        ("simd_fsqrt", true) => self.emit(format!("llvm.intr.sqrt({x}) : ({t}) -> {t}")),
                        _ => return self.unsupported(format!("整数向量的 `{name}`")),
                    });
                }
                out(self, vals)
            }
            // mask 的元素非零取 a，否则 b
            "simd_select" => {
                let (m, n, ms, _) = vector(self, &args[0].node)?;
                let (a, _, s, _) = any_vector(self, &args[1].node)?;
                let (b, _, _, _) = any_vector(self, &args[2].node)?;
                let mt = self.mem_ty(ms)?;
                let t = self.mem_ty(s)?;
                // aarch64 上掩码与数据都是 128 位：icmp ne 0 出 i1 向量再整个 select，选成 NEON 的位选择
                // 掩码与数据同宽（同为 128 位或同为 64 位）时整个做
                if self.neon_vector(n, ms, &mt) && self.neon_vector(n, s, &t) && ms.size(&self.cx) == s.size(&self.cx) {
                    let w = self.neon_lanes(s);
                    let (mvt, vt) = (format!("vector<{w}x{mt}>"), format!("vector<{w}x{t}>"));
                    let k = self.vload(&m, n, ms, &mt);
                    let x = self.vload(&a, n, s, &t);
                    let y = self.vload(&b, n, s, &t);
                    let z = self.emit(format!("llvm.mlir.zero : {mvt}"));
                    let c = self.emit(format!("\"llvm.icmp\"({k}, {z}) <{{predicate = {} : i64}}> : ({mvt}, {mvt}) -> vector<{w}xi1>", icmp_pred("ne")));
                    let r = self.emit(format!("llvm.select {c}, {x}, {y} : vector<{w}xi1>, {vt}"));
                    if let Some(d) = daddr.as_deref() {
                        self.vstore(&r, d, n, s, &t);
                    }
                    return Ok(true);
                }
                let zero = self.int_const(&mt, 0);
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let k = lane(self, &m, ms, i)?;
                    let x = lane(self, &a, s, i)?;
                    let y = lane(self, &b, s, i)?;
                    let c = self.emit(cmp("icmp", icmp_pred("ne"), &k, &zero, &mt));
                    vals.push(self.emit(format!("llvm.select {c}, {x}, {y} : i1, {t}")));
                }
                out(self, vals)
            }
            "simd_bitmask" => {
                let (a, n, s, _) = vector(self, &args[0].node)?;
                let t = self.mem_ty(s)?;
                let ds = self.dest_scalar(dl)?;
                let dt = self.mem_ty(ds)?;
                let zero = self.int_const(&t, 0);
                let mut acc = self.int_const(&dt, 0);
                for i in 0..n {
                    let x = lane(self, &a, s, i)?;
                    let c = self.emit(cmp("icmp", icmp_pred("slt"), &x, &zero, &t));
                    let b = self.emit(format!("llvm.zext {c} : i1 to {dt}"));
                    let k = self.int_const(&dt, i128::from(i as u32));
                    let b = self.emit(format!("llvm.shl {b}, {k} : {dt}"));
                    acc = self.emit(format!("llvm.or {acc}, {b} : {dt}"));
                }
                self.store(Val::Imm(acc), daddr.as_deref(), dl)?;
                Ok(true)
            }
            "simd_reduce_and" | "simd_reduce_or" | "simd_reduce_xor" | "simd_reduce_add_ordered" | "simd_reduce_add_unordered" => {
                let (a, n, s, _) = vector(self, &args[0].node)?;
                let t = self.mem_ty(s)?;
                let op = match name {
                    "simd_reduce_and" => "and",
                    "simd_reduce_or" => "or",
                    "simd_reduce_xor" => "xor",
                    _ => "add",
                };
                let mut acc = if name == "simd_reduce_add_ordered" { self.imm(&args[1].node)? } else { lane(self, &a, s, 0)? };
                let first = if name == "simd_reduce_add_ordered" { 0 } else { 1 };
                for i in first..n {
                    let x = lane(self, &a, s, i)?;
                    acc = self.emit(format!("llvm.{op} {acc}, {x} : {t}"));
                }
                self.store(Val::Imm(acc), daddr.as_deref(), dl)?;
                Ok(true)
            }
            // 最大 / 最小（整数按有无符号，浮点 maxnum / minnum）、乘。aarch64 上整个 128 位的整数向量出一条 `vector.reduce.*`
            // （选指令两两折半）；64 位的放在 q 低半、高半的道不能参与，与其余情况一样逐道做
            "simd_reduce_max" | "simd_reduce_min" | "simd_reduce_mul_ordered" | "simd_reduce_mul_unordered" => {
                let (a, n, s, et) = any_vector(self, &args[0].node)?;
                let t = self.mem_ty(s)?;
                let fl = et.is_floating_point();
                let mul = name.starts_with("simd_reduce_mul");
                let max = name == "simd_reduce_max";
                let kind = match (mul, fl, et.is_signed(), max) {
                    (true, ..) => "mul",
                    (false, true, _, true) => "maxnum",
                    (false, true, _, false) => "minnum",
                    (false, false, true, true) => "smax",
                    (false, false, true, false) => "smin",
                    (false, false, false, true) => "umax",
                    (false, false, false, false) => "umin",
                };
                if !fl && self.neon_vector(n, s, &t) && n == self.neon_lanes(s) {
                    let v = self.vload(&a, n, s, &t);
                    let r = self.emit(format!("\"llvm.intr.vector.reduce.{kind}\"({v}) : (vector<{n}x{t}>) -> {t}"));
                    self.store(Val::Imm(r), daddr.as_deref(), dl)?;
                    return Ok(true);
                }
                let ordered = name == "simd_reduce_mul_ordered";
                let mut acc = if ordered { self.imm(&args[1].node)? } else { lane(self, &a, s, 0)? };
                for i in u64::from(!ordered)..n {
                    let x = lane(self, &a, s, i)?;
                    acc = match (mul, fl) {
                        (true, true) => self.emit(format!("llvm.fmul {acc}, {x} : {t}")),
                        (true, false) => self.emit(format!("llvm.mul {acc}, {x} : {t}")),
                        (false, _) => self.emit(format!("llvm.intr.{kind}({acc}, {x}) : ({t}, {t}) -> {t}")),
                    };
                }
                self.store(Val::Imm(acc), daddr.as_deref(), dl)?;
                Ok(true)
            }
            // 结果第 i 个元素取 a、b 拼起来的第 idx[i] 个（idx 是 u32 数组常量，运行时读出来按下标选地址）
            "simd_shuffle" => {
                let (a, n, s, _) = vector(self, &args[0].node)?;
                let (b, _, _, _) = vector(self, &args[1].node)?;
                // aarch64 上下标是编译期常量、源与结果都是 64 / 128 位：整个向量 `shufflevector`（64 位的放 q 低半，下标按 128 位的道数换算）
                let t = self.mem_ty(s)?;
                let (m, _) = dl.ty.simd_size_and_type(tcx);
                if self.neon_vector(n, s, &t)
                    && self.neon_vector(m, s, &t)
                    && let Some(idx) = self.const_u32s(&args[2].node)
                {
                    let w = self.neon_lanes(s);
                    let va = self.vload(&a, n, s, &t);
                    let vb = self.vload(&b, n, s, &t);
                    // 下标 k < n 取 a 的第 k 道；否则取 b 的第 k - n 道（在 128 位里是第 w + k - n 道）；结果多出来的道（64 位的高半，
                    // 结果不用）填它自己的下标：取低半成了恒等、取高半成了 `ext #8`，选指令不用 `tbl`
                    let mut mask: Vec<String> = idx.iter().map(|&k| u64::from(k)).map(|k| if k < n { k } else { w + k - n }).map(|k| format!("{k}")).collect();
                    let filled = mask.len() as u64;
                    mask.extend((filled..w).map(|i| format!("{i}")));
                    let vt = format!("vector<{w}x{t}>");
                    let r = self.emit(format!("llvm.shufflevector {va}, {vb} [{}] : {vt}", mask.join(", ")));
                    if let Some(d) = daddr.as_deref() {
                        self.vstore(&r, d, m, s, &t);
                    }
                    return Ok(true);
                }
                let Val::Mem(idx) = self.operand(&args[2].node)? else { return self.unsupported("simd_shuffle 的下标不在内存里") };
                let (m, _) = dl.ty.simd_size_and_type(tcx);
                let isz = self.cx.isize_ty().to_string();
                let sz = s.size(&self.cx).bytes();
                let nn = self.int_const(&isz, i128::from(n));
                let mut vals = Vec::with_capacity(m as usize);
                for i in 0..m {
                    let ka = self.gep(&idx, 4 * i);
                    let k = self.emit(format!("llvm.load {ka} : !llvm.ptr -> i32"));
                    let k = self.int_resize(&k, "i32", &isz, false);
                    let c = self.emit(cmp("icmp", icmp_pred("ult"), &k, &nn, &isz));
                    let base = self.emit(format!("llvm.select {c}, {a}, {b} : i1, !llvm.ptr"));
                    let k2 = self.emit(format!("llvm.sub {k}, {nn} : {isz}"));
                    let off = self.emit(format!("llvm.select {c}, {k}, {k2} : i1, {isz}"));
                    let at = self.emit(gep_dyn(&base, &off, &isz, sz, GEP_INBOUNDS_NUW));
                    vals.push(self.load_scalar(&at, s)?);
                }
                out(self, vals)
            }
            // 掩码：全部 / 任一元素非零，结果 bool
            "simd_reduce_all" | "simd_reduce_any" => {
                let (a, n, s, _) = vector(self, &args[0].node)?;
                let t = self.mem_ty(s)?;
                let zero = self.int_const(&t, 0);
                let all = name == "simd_reduce_all";
                let mut acc = self.emit(format!("llvm.mlir.constant({all}) : i1"));
                for i in 0..n {
                    let x = lane(self, &a, s, i)?;
                    let c = self.emit(cmp("icmp", icmp_pred("ne"), &x, &zero, &t));
                    acc = self.emit(format!("llvm.{} {acc}, {c} : i1", if all { "and" } else { "or" }));
                }
                self.store(Val::Imm(acc), daddr.as_deref(), dl)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// 原子内建函数：`atomic_load` / `store` / `cxchg[weak]` / 读改写 / `fence`。内存次序取自常量泛型参数
    fn atomic(&mut self, name: &str, gargs: ty::GenericArgs<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> R<bool> {
        let ord = |i: usize| -> &'static str {
            use rustc_middle::ty::AtomicOrdering as O;
            match gargs.const_at(i).to_value().to_branch()[0].to_leaf().to_atomic_ordering() {
                O::Relaxed => "monotonic",
                O::Release => "release",
                O::Acquire => "acquire",
                O::AcqRel => "acq_rel",
                O::SeqCst => "seq_cst",
            }
        };
        if matches!(name, "atomic_fence" | "atomic_singlethreadfence") {
            let scope = if name == "atomic_singlethreadfence" { "syncscope(\"singlethread\") " } else { "" };
            self.emit_void(format!("llvm.fence {scope}{}", ord(0)));
            return Ok(true);
        }
        let tl = self.layout(gargs.type_at(0));
        let Repr::Scalar(sc) = self.repr(tl) else { return self.unsupported(format!("`{}` 的原子操作", tl.ty)) };
        let t = self.imm_ty(sc)?;
        let align = tl.size.bytes();
        let p = self.imm(&args[0].node)?;
        let v = match name {
            "atomic_load" => self.emit(format!("llvm.load {p} atomic {} {{alignment = {align} : i64}} : !llvm.ptr -> {t}", ord(1))),
            "atomic_store" => {
                let v = self.imm(&args[1].node)?;
                self.emit_void(format!("llvm.store {v}, {p} atomic {} {{alignment = {align} : i64}} : {t}, !llvm.ptr", ord(1)));
                return Ok(true);
            }
            "atomic_cxchg" | "atomic_cxchgweak" => {
                let old = self.imm(&args[1].node)?;
                let new = self.imm(&args[2].node)?;
                let weak = if name == "atomic_cxchgweak" { "weak " } else { "" };
                let st = format!("!llvm.struct<({t}, i1)>");
                let r = self.emit(format!("llvm.cmpxchg {weak}{p}, {old}, {new} {} {} {{alignment = {align} : i64}} : !llvm.ptr, {t}", ord(1), ord(2)));
                let x = self.emit(extract(&r, 0, &st));
                let ok = self.emit(extract(&r, 1, &st));
                let (dpv, dl) = self.place(dest)?;
                self.store(Val::Pair(x, ok), dpv.addr.as_deref(), dl)?;
                return Ok(true);
            }
            _ => {
                let (op, at) = match name {
                    "atomic_xchg" => ("xchg", 1),
                    "atomic_xadd" => ("add", 2),
                    "atomic_xsub" => ("sub", 2),
                    "atomic_and" => ("_and", 2),
                    "atomic_nand" => ("nand", 2),
                    "atomic_or" => ("_or", 2),
                    "atomic_xor" => ("_xor", 2),
                    "atomic_max" => ("max", 1),
                    "atomic_min" => ("min", 1),
                    "atomic_umax" => ("umax", 1),
                    "atomic_umin" => ("umin", 1),
                    _ => return Ok(false),
                };
                // 指针的算术 / 位运算原子操作（AtomicPtr::fetch_sub / fetch_and …）：按指针宽度的整数做，结果再转回指针
                if t == "!llvm.ptr" && op != "xchg" {
                    let isz = self.cx.isize_ty().to_string();
                    let mut v = self.imm(&args[1].node)?;
                    if self.operand_ty(&args[1].node).is_any_ptr() {
                        v = self.emit(format!("llvm.ptrtoint {v} : !llvm.ptr to {isz}"));
                    }
                    let r = self.emit(format!("llvm.atomicrmw {op} {p}, {v} {} {{alignment = {align} : i64}} : !llvm.ptr, {isz}", ord(at)));
                    let r = self.emit(format!("llvm.inttoptr {r} : {isz} to !llvm.ptr"));
                    let (dpv, dl) = self.place(dest)?;
                    self.store(Val::Imm(r), dpv.addr.as_deref(), dl)?;
                    return Ok(true);
                }
                let v = self.imm(&args[1].node)?;
                self.emit(format!("llvm.atomicrmw {op} {p}, {v} {} {{alignment = {align} : i64}} : !llvm.ptr, {t}", ord(at)))
            }
        };
        let (dpv, dl) = self.place(dest)?;
        self.store(Val::Imm(v), dpv.addr.as_deref(), dl)?;
        Ok(true)
    }

    /// 当前位置作为 panic 的调用位置（`&'static Location`）：在 `#[track_caller]` 函数里（含内联进来的）用调用方传进来的
    fn caller_location(&mut self) -> R<String> {
        let tcx = self.cx.tcx;
        let mir = self.mir;
        let from = mir.caller_location_span(self.si, self.caller_location.clone().map(Ok), tcx, Err);
        match from {
            Ok(p) => Ok(p),
            Err(span) => {
                let cv = tcx.span_as_caller_location(span);
                match self.const_value(cv, tcx.caller_location_ty())? {
                    Val::Imm(p) => Ok(p),
                    _ => self.unsupported("调用位置常量不是指针"),
                }
            }
        }
    }

    /// `Assert` 失败：同 cg_ssa 调 panic 语言项（带调用位置），不返回
    fn assert_failed(&mut self, msg: &mir::AssertMessage<'tcx>) -> R<()> {
        use rustc_attr_ir::LangItem;
        use rustc_middle::mir::AssertKind;
        let isz = self.cx.isize_ty().to_string();
        let loc = self.caller_location()?;
        let ptr = "!llvm.ptr".to_string();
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
                (LangItem::PanicInvalidEnumConstruction, vec![v, loc], vec!["i128".to_string(), ptr])
            }
            _ => (msg.panic_function(), vec![loc], vec![ptr]),
        };
        let def_id = self.cx.tcx.require_lang_item(item, self.span);
        let sym = self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, def_id)).name.to_string();
        self.declare(&sym, &tys, None);
        self.emit_call(call(&Callee::Symbol(sym), &vals, &tys, None), false);
        self.emit_void("llvm.unreachable".into());
        Ok(())
    }

    /// 调 C 库函数 `name`（返回指针，丢掉）：memmove / memset
    fn libcall(&mut self, name: &str, args: &[(String, String)]) {
        let tys: Vec<String> = args.iter().map(|a| a.1.clone()).collect();
        let vals: Vec<String> = args.iter().map(|a| a.0.clone()).collect();
        self.declare(name, &tys, Some("!llvm.ptr"));
        self.emit(call(&Callee::Symbol(name.into()), &vals, &tys, Some("!llvm.ptr")));
    }

    fn call(
        &mut self,
        func: &Operand<'tcx>,
        args: &[rustc_span::Spanned<Operand<'tcx>>],
        dest: Place<'tcx>,
    ) -> R<()> {
        let fty = self.operand_ty(func);
        // 被调用者：直接调用记符号；经函数指针、虚表的记指针值；虚调用的第一个实参只传数据指针
        let mut virtual_self = false;
        // 虚调用按值的 dyn self：第 0 个实参改用（数据指针，虚表）
        let mut self_override: Option<Val> = None;
        let mut track_caller = false;
        let callee = match *fty.kind() {
            ty::FnDef(def_id, gargs) => {
                let gargs = gargs.no_bound_vars().expect("单态化后无绑定变量");
                let inst = Instance::expect_resolve(self.cx.tcx, self.cx.typing_env(), def_id, gargs, self.span);
                match inst.def {
                    InstanceKind::Intrinsic(_) => {
                        if self.intrinsic(def_id, gargs, args, dest)? {
                            return Ok(());
                        }
                        // 同 cg_clif：自己不展开的、带缺省函数体的内建函数，调它的缺省体（单态化收集器会收集它）
                        match self.cx.tcx.intrinsic(def_id) {
                            Some(i) if !i.must_be_overridden => {
                                Callee::Symbol(self.cx.tcx.symbol_name(Instance::new_raw(def_id, gargs)).name.to_string())
                            }
                            _ => return self.unsupported(format!("内建函数 `{}`", self.cx.tcx.def_path_str(def_id))),
                        }
                    }
                    // 空的析构（drop_in_place 不需要析构的类型）：同 cg_ssa，不调用
                    InstanceKind::Shim(ty::ShimKind::DropGlue(_, None)) => return Ok(()),
                    InstanceKind::Virtual(_, idx) => {
                        let Some(first) = args.first() else { return self.unsupported("没有 self 的虚调用") };
                        let vtable = match self.operand(&first.node)? {
                            Val::Pair(_, vtable) => vtable,
                            // 按值的 dyn self（`<Box<dyn FnOnce()> as FnOnce>::call_once` 里的 `move *b`）：同 cg_ssa，
                            // 取这个不定长位置的数据指针与虚表，按数据指针传
                            _ => {
                                let (Operand::Copy(p) | Operand::Move(p)) = &first.node else { return self.unsupported("虚调用的 self 不是胖指针") };
                                let (pv, _) = self.place(*p)?;
                                let (Some(data), Some(vtable)) = (pv.addr, pv.meta) else { return self.unsupported("虚调用的 self 不是胖指针") };
                                self_override = Some(Val::Pair(data, vtable.clone()));
                                vtable
                            }
                        };
                        virtual_self = true;
                        Callee::Ptr(self.vtable_slot(&vtable, idx as u64))
                    }
                    _ => {
                        track_caller = inst.def.requires_caller_location(self.cx.tcx);
                        let sym = self.cx.tcx.symbol_name(inst).name;
                        // core::arch 经 `link_name = "llvm.…"` 直接调 LLVM 内建函数：就地展开，不当外部函数调
                        if let Some(intr) = sym.strip_prefix("llvm.") {
                            return self.llvm_intrinsic(intr, args, dest);
                        }
                        Callee::Symbol(sym.to_string())
                    }
                }
            }
            ty::FnPtr(..) => Callee::Ptr(self.imm(func)?),
            _ => return self.unsupported(format!("调用 `{fty}`")),
        };

        let (dpv, dl) = self.place(dest)?;
        let mut vals = Vec::new();
        let mut tys = Vec::new();
        // 被调方是外部调用约定：短向量的实参 / 结果在向量寄存器里（[`FnCx::c_vec`]）
        let callee_foreign = self.foreign_abi(fty);
        let vec_ret = if callee_foreign { self.c_vec(dl).filter(|_| matches!(self.repr(dl), Repr::Mem)) } else { None };
        let ret_ty = match self.repr(dl) {
            Repr::Zst => None,
            Repr::Scalar(s) => Some(self.imm_ty(s)?),
            Repr::Pair(..) => Some(self.pair_struct(dl)?),
            Repr::Mem if vec_ret.is_some() => vec_ret.clone(),
            Repr::Mem => {
                vals.push(dpv.addr.clone().expect("非 ZST 有地址"));
                tys.push("!llvm.ptr".to_string());
                None
            }
        };
        // rust-call：最后一个实参是元组，拆成各字段分别传（同 cg_ssa；闭包体的 MIR 形参本就是拆开的，shim 经 spread_arg 再拼回）
        let rust_call = matches!(fty.kind(), ty::FnDef(..) | ty::FnPtr(..)) && fty.fn_sig(self.cx.tcx).abi() == rustc_abi::ExternAbi::RustCall;
        let mut items: Vec<(Val, TyAndLayout<'tcx>)> = Vec::with_capacity(args.len());
        // 各实参能否直接传地址（MLIRUNO_EXP_MOVEARG，默认关；同 cg_ssa：Move 的实参 MIR 保证之后不再用，被调方拥有它）：
        // 只认整个本地变量（按自己的布局对齐分配；投影出来的如 packed 字段可能对不齐，照样复制）
        let move_arg = std::env::var_os("MLIRUNO_EXP_MOVEARG").is_some();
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
                // 目标就是这个本地变量（`x = f(move x)`，按 sret 返回时被调方边读边写同一块内存）时照样复制
                direct.push(move_arg && matches!(&a.node, Operand::Move(p) if p.as_local().is_some_and(|x| x != dest.local)));
                items.push((v, l));
            }
        }
        for (i, (v, l)) in items.into_iter().enumerate() {
            if i == 0 && virtual_self {
                let Val::Pair(data, _) = v else { unreachable!() };
                vals.push(data);
                tys.push("!llvm.ptr".to_string());
                continue;
            }
            match (v, self.repr(l)) {
                (Val::Zst, _) | (_, Repr::Zst) => {}
                (Val::Imm(v), Repr::Scalar(s)) => {
                    vals.push(v);
                    tys.push(self.imm_ty(s)?);
                }
                (Val::Pair(x, y), Repr::Pair(sa, sb, _)) => {
                    vals.push(x);
                    vals.push(y);
                    tys.push(self.imm_ty(sa)?);
                    tys.push(self.imm_ty(sb)?);
                }
                (Val::Mem(src), _) if callee_foreign && self.c_vec(l).is_some() => {
                    let vt = self.c_vec(l).expect("上面判过");
                    let v = self.emit(format!("llvm.load {src} : !llvm.ptr -> {vt}"));
                    vals.push(v);
                    tys.push(vt);
                }
                (Val::Mem(src), _) if direct[i] => {
                    vals.push(src);
                    tys.push("!llvm.ptr".to_string());
                }
                (Val::Mem(src), _) => {
                    // 被调用方拥有实参：传一份拷贝
                    let tmp = self.alloca(l.size.bytes().max(1), l.align.bytes());
                    self.memcpy(&tmp, &src, l.size.bytes());
                    vals.push(tmp);
                    tys.push("!llvm.ptr".to_string());
                }
                _ => return self.unsupported(format!("实参 `{}` 的表示与布局不符", l.ty)),
            }
        }
        if track_caller {
            vals.push(self.caller_location()?);
            tys.push("!llvm.ptr".to_string());
        }
        if let Callee::Symbol(sym) = &callee {
            self.declare(sym, &tys, ret_ty.as_deref());
        }
        let mut call = call(&callee, &vals, &tys, ret_ty.as_deref());
        // 结果经首个实参的地址返回：标上 `llvm.sret`
        if matches!(self.repr(dl), Repr::Mem) && vec_ret.is_none() {
            call = call.replacen("<{", &format!("<{{{}, ", sret_attrs(vals.len(), dl.size.bytes())), 1);
        }
        match ret_ty {
            None => {
                self.emit_call(call, false);
            }
            Some(rt) if vec_ret.is_some() => {
                let r = self.emit_call(call, true).expect("有结果的调用");
                let addr = dpv.addr.clone().expect("非 ZST 有地址");
                self.emit_void(format!("llvm.store {r}, {addr} : {rt}, !llvm.ptr"));
            }
            Some(rt) => {
                let r = self.emit_call(call, true).expect("有结果的调用");
                let v = if rt.starts_with("!llvm.struct") {
                    let x = self.emit(extract(&r, 0, &rt));
                    let y = self.emit(extract(&r, 1, &rt));
                    Val::Pair(x, y)
                } else {
                    Val::Imm(r)
                };
                self.store(v, dpv.addr.as_deref(), dl)?;
            }
        }
        Ok(())
    }
}

/// 落地块得到的异常：（异常对象指针, 选择子）
const EH_TY: &str = "!llvm.struct<(!llvm.ptr, i32)>";

/// [`call`] 给出的 `llvm.call` 通用形式改成 `llvm.invoke`：正常出口 `cont`、展开出口 `lp`（两个后继都不带参数）
fn to_invoke(text: &str, cont: &str, lp: &str) -> String {
    let t = text.replacen("\"llvm.call\"(", "\"llvm.invoke\"(", 1);
    let at = t.find(") <{").expect("llvm.call 的通用形式") + 1;
    let t = format!("{} [{cont}, {lp}]{}", &t[..at], &t[at..]);
    // 操作数分段：callee 实参、正常出口实参、展开出口实参、op bundle
    let key = "operandSegmentSizes = array<i32: ";
    let s = t.find(key).expect("operandSegmentSizes") + key.len();
    let n_end = s + t[s..].find(',').expect("分段");
    let close = s + t[s..].find('>').expect("分段");
    format!("{}{}, 0, 0, 0{}", &t[..s], &t[s..n_end], &t[close..])
}

// 下面这些 op 在 mliruno 里只有通用形式

/// gep 的 noWrapFlags：没有标志（`arith_offset`，同 cg_ssa 的 `gep`）
const GEP_NONE: u32 = 0;
/// `inbounds`（inbounds_flag | nusw；cg_ssa 的 `inbounds_gep`：有符号下标的 `Offset`、动态大小字段的对齐偏移）
const GEP_INBOUNDS: u32 = 3;
/// `inbounds nuw`（cg_ssa 的 `inbounds_nuw_gep`：数组 / 切片下标、无符号下标的 `Offset`）。
/// 常量偏移的字段投影在 cg_ssa 是 `inbounds_ptradd`，偏移非负，inbounds 加非负偏移即 nuw（LLVM instcombine 同样推出），直接带上
const GEP_INBOUNDS_NUW: u32 = 7;

/// 常量字节偏移（字段投影、虚表项、全局分配里的偏移）：都在分配内、偏移非负
fn gep_const(addr: &str, off: u64) -> String {
    format!("\"llvm.getelementptr\"({addr}) <{{elem_type = i8, noWrapFlags = {GEP_INBOUNDS_NUW} : i32, rawConstantIndices = array<i32: {off}>}}> : (!llvm.ptr) -> !llvm.ptr")
}

/// 动态下标：`rawConstantIndices` 里用 i32::MIN 占位；`flags` 见 [`GEP_INBOUNDS_NUW`] 等
fn gep_dyn(addr: &str, idx: &str, isz: &str, esz: u64, flags: u32) -> String {
    format!(
        "\"llvm.getelementptr\"({addr}, {idx}) <{{elem_type = !llvm.array<{esz} x i8>, noWrapFlags = {flags} : i32, rawConstantIndices = array<i32: {}>}}> : (!llvm.ptr, {isz}) -> !llvm.ptr",
        i32::MIN
    )
}

fn icmp_pred(p: &str) -> u32 {
    ["eq", "ne", "slt", "sle", "sgt", "sge", "ult", "ule", "ugt", "uge"].iter().position(|q| *q == p).unwrap() as u32
}

fn cmp(op: &str, pred: u32, x: &str, y: &str, t: &str) -> String {
    format!("\"llvm.{op}\"({x}, {y}) <{{predicate = {pred} : i64}}> : ({t}, {t}) -> i1")
}

fn extract(s: &str, i: u32, st: &str) -> String {
    let field = st.trim_start_matches("!llvm.struct<(").trim_end_matches(")>").split(", ").nth(i as usize).unwrap_or("");
    format!("\"llvm.extractvalue\"({s}) <{{position = array<i64: {i}>}}> : ({st}) -> {field}")
}

fn insert(s: &str, v: &str, i: u32, st: &str) -> String {
    let field = st.trim_start_matches("!llvm.struct<(").trim_end_matches(")>").split(", ").nth(i as usize).unwrap_or("");
    format!("\"llvm.insertvalue\"({s}, {v}) <{{position = array<i64: {i}>}}> : ({st}, {field}) -> {st}")
}

/// 被调用者
enum Callee {
    Symbol(String),
    /// 函数指针（间接调用）：作为第一个 operand
    Ptr(String),
}

fn call(callee: &Callee, args: &[String], tys: &[String], ret: Option<&str>) -> String {
    let ret = ret.unwrap_or("()");
    match callee {
        Callee::Symbol(sym) => format!(
            "\"llvm.call\"({}) <{{callee = {}, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: {}, 0>}}> : ({}) -> {ret}",
            args.join(", "),
            symbol_ref(sym),
            args.len(),
            tys.join(", ")
        ),
        Callee::Ptr(f) => {
            let mut ops = vec![f.clone()];
            ops.extend(args.iter().cloned());
            let mut ts = vec!["!llvm.ptr".to_string()];
            ts.extend(tys.iter().cloned());
            format!(
                "\"llvm.call\"({}) <{{op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: {}, 0>}}> : ({}) -> {ret}",
                ops.join(", "),
                ops.len(),
                ts.join(", ")
            )
        }
    }
}
