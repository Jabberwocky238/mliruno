//! op 注册表：方言（[`Dialect`]）注册 op，汇总成解析 / 打印用的 [`Dialects`]。
//!
//! 注册表是函数指针表（functable 的 [`FnSet`] / [`FnSetOf`] / [`FnTable`]），不用 `dyn`：每个 op 一条 [`OpRecord`]，
//! `Op` 的常量直接存成字段，按类型执行的代码是函数指针组 [`IrFns`]（汇编 / 机器码可选的 [`AsmFns`] / [`McFns`]），
//! 都在编译期为类型算好（[`OpRecord::of`] 是 `const fn`）。
//!
//! 查找不分配、不拼字符串：
//! - 键是 `(方言, op 名)`，完整名字在第一个 `.` 处切开、按哈希查；op 的编号（kind）就是表里的位置编号，建 op 时写进
//!   `Operation` 里，打印 / 读写时按下标直接取。
//! - 汇编：每个方言一张"助记符 → 候选 op"哈希表。
//! - 机器码：每个方言一张按固定位分桶的判定表，一个字只比较桶内的几项。
//!
//! 行为注册表：键（完整 op 名，或方言名）→ 实现。每种行为一个实例，如 `EffectsTable = Table<dyn effects::Handler>`。
//!
//! 用到时才算、只算一次的值，不加锁：并发时各算各的，先挂上的算数，输家释放自己那份。
//! 注册表随 [`Dialects`](crate::Dialects) 走、可以跨线程共用，所以不能用 `core::cell::OnceCell`。
//!
//! 便利宏 `dialect!(Scf)`：给出注册了该方言全部 op 的方言值。
//!
//! 各方言在自己的 `mod.rs` 里实现 `XxxDialect::all()`（逐个 `register_op`），本宏只做聚合转调；
//! `Dialect::default()` 仍是空表（注册哪些 op 由使用者决定）。
//!
//! ```ignore
//! let mut ds = Dialects::new();
//! ds.add(dialect!(Builtin));
//! ds.add(dialect!(Scf));
//! ```
//!
//! 分支名是方言结构体去掉 `Dialect` 后缀（`ScfDialect` → `Scf`）。目标方言（`Aarch64` / `Riscv` / `X86`）的
//! `default()` 本来就带全部 op（含汇编 / 机器码），这里直接给出它；
//! 要开对应的特性（`dialect-aarch64` / `dialect-riscv` / `dialect-x86`，缺省不开）。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr;
use core::marker::PhantomData;
use core::sync::atomic::AtomicPtr;
use core::sync::atomic::Ordering::{AcqRel, Acquire};
use std::collections::HashMap;

use functable::{Executor, FnSet, FnSetOf, FnTable, Local, MultiThreadExecutor};
use mlircontext::{At, Context, IdMap, Op, OpId, Operation, Slot, StaticSingleAssignment, TraitNameType, Traits, Ty, TypeData, ValueId};
use smallvec::SmallVec;

use crate::{Access, AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, Fixups, IRParse, IRPrint, IRVerify, MCParse, MCPrint, McCursor, McOut, MemAccess, MemItem, ParseError, PrintError, Printer, PropsFn, VerifyMsg};
use crate::traits::DeadClass;

/// 能注册进方言的 op（IR 文字模式）：`Op + IRParse + IRPrint + IRVerify` 的组合，自动实现，没有方法。
/// 注册表里存的是它的 [`OpRecord`]。
pub trait OpUNO<'a>: Op + IRParse<'a> + IRPrint + IRVerify + MemAccess {}

impl<'a, T: Op + IRParse<'a> + IRPrint + IRVerify + MemAccess> OpUNO<'a> for T {}

/// IR 文字读写的函数指针组（为每个 [`OpUNO`] 类型编译期填好）
#[derive(Clone, Copy)]
pub struct IrFns {
    /// 经结构体的 [`IRParse`] 读 custom 形式，写回成建 op 所需的状态
    pub parse: for<'a> fn(&Context, &mut StaticSingleAssignment<'_>, &mut Cursor<'_, 'a>) -> Result<Operation, ParseError>,
    /// 经结构体的 [`IRPrint`] 打印 custom 形式（[`IRPrint::PRINT`]）；`op` 不是此结构体、或不能写成 custom 形式时给 `None`。
    /// 下面四个钩子为 `None` 的 op 不实例化包装，经 [`OpRecord`] 的同名方法调用（`None` 即缺省行为）
    print: Option<fn(&Operation, &Context, &StaticSingleAssignment<'_>, &Printer<'_>) -> Option<String>>,
    /// 结构体给出的结果名字（[`IRPrint::RESULT_NAMES`]）
    result_names: Option<fn(&Operation, &StaticSingleAssignment<'_>) -> Vec<Option<String>>>,
    /// 结构体给出的第 `region` 个 region 入口块参数的名字（[`IRPrint::ARG_NAMES`]）
    arg_names: Option<fn(&Operation, &StaticSingleAssignment<'_>, usize) -> Vec<Option<String>>>,
    /// 结构体给出的、第 `region` 个 region 入口块参数遮蔽的值（[`IRPrint::SHADOW_ARGS`]）
    shadow_args: Option<fn(&Operation, &StaticSingleAssignment<'_>, usize) -> Vec<ValueId>>,
    /// `op` 能否转成结构体（只检查，不重建状态）
    accepts: fn(&Operation, &Context) -> bool,
    /// 把（临时拼出的）`op` 经结构体读一遍再写回：补齐缺省属性、整理分组；转不成结构体时为 `None`
    /// （能否转成结构体即 `restate(..).is_some()`）
    pub restate: fn(&Operation, &Context) -> Option<Operation>,
    /// 结构体缺省值（`Default`）的状态：读入时补隐式终结符用（region 个数等），按需构造
    pub default_state: fn(&Context) -> Operation,
    /// op 自己的约束（[`IRVerify::VERIFY`]）；转不成结构体时报属性或类型不合法。没有约束的 op 为 `None`（不实例化包装，
    /// 经 [`OpRecord::verify`] 只查能否转成结构体）
    verify: Option<fn(&Context, &StaticSingleAssignment<'_>, OpId) -> Result<(), VerifyMsg>>,
    /// 读入通用格式时的 property 转换（[`IRVerify::PROPS`]，直接存 op 的函数，不经包装）；不用查的为 `None`
    pub props: Option<PropsFn>,
    /// `traits(..)` 里声明的访存项（[`MemAccess::ITEMS`]，数据，照它直接从 op 读，不经包装）
    mem_items: &'static [MemItem],
    /// 结果都没人用时能不能删（按 `mem_items` 在编译期归类，见 [`MemItem::dead_class`]）
    mem_dead: DeadClass,
    /// 手写的访存（[`MemAccess::ACCESS`]）；没手写的 op 为 `None`（不实例化包装）
    mem_access: Option<fn(&StaticSingleAssignment<'_>, OpId) -> Option<Vec<Access>>>,
}

impl FnSet for IrFns {
    type Threads = Local;
}

impl IrFns {
    fn parse_op<'a, T: for<'b> OpUNO<'b>>(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Operation, ParseError> {
        let t = <T as IRParse<'a>>::ir_parse(ctx, ssa, p)?;
        Ok(t.to_op(ssa.ctx()))
    }

    fn print_op<T: for<'b> OpUNO<'b>>(op: &Operation, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> Option<String> {
        let f = <T as IRPrint>::PRINT?;
        T::from_op(op, ssa.ctx()).map(|t| f(&t, ctx, ssa, p))
    }

    fn result_names_of<T: for<'b> OpUNO<'b>>(op: &Operation, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        let Some(f) = <T as IRPrint>::RESULT_NAMES else { return Vec::new() };
        T::from_op(op, ssa.ctx()).map(|t| f(&t, ssa)).unwrap_or_default()
    }

    fn arg_names_of<T: for<'b> OpUNO<'b>>(op: &Operation, ssa: &StaticSingleAssignment<'_>, region: usize) -> Vec<Option<String>> {
        let Some(f) = <T as IRPrint>::ARG_NAMES else { return Vec::new() };
        T::from_op(op, ssa.ctx()).map(|t| f(&t, ssa, region)).unwrap_or_default()
    }

    fn shadow_args_of<T: for<'b> OpUNO<'b>>(op: &Operation, ssa: &StaticSingleAssignment<'_>, region: usize) -> Vec<ValueId> {
        let Some(f) = <T as IRPrint>::SHADOW_ARGS else { return Vec::new() };
        T::from_op(op, ssa.ctx()).map(|t| f(&t, ssa, region)).unwrap_or_default()
    }

    fn accepts_op<T: for<'b> OpUNO<'b>>(op: &Operation, ctx: &Context) -> bool {
        T::from_op(op, ctx).is_some()
    }

    fn restate_op<T: for<'b> OpUNO<'b>>(op: &Operation, ctx: &Context) -> Option<Operation> {
        T::from_op(op, ctx).map(|t| t.to_op(ctx))
    }

    fn default_state_of<T: for<'b> OpUNO<'b>>(ctx: &Context) -> Operation {
        T::default().to_op(ctx)
    }

    fn verify_op<T: for<'b> OpUNO<'b>>(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Result<(), VerifyMsg> {
        let o = ssa.op(op).data();
        T::from_op(o, ctx).ok_or_else(|| IrFns::invalid(ctx, o))?.ir_verify(ctx, ssa, op)
    }

    /// 转不成结构体时 `verify` 的报错
    fn invalid(ctx: &Context, op: &Operation) -> VerifyMsg {
        VerifyMsg::from(alloc::format!("`{}` 的属性或类型不合法", ctx.sym_str(op.name())))
    }

    fn mem_access_of<T: for<'b> OpUNO<'b>>(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Access>> {
        T::from_op(ssa.op(op).data(), ssa.ctx())?.mem_access(ssa, op)
    }
}

impl<T: for<'b> OpUNO<'b>> FnSetOf<T> for IrFns {
    const VTABLE: &'static Self = &Self {
        parse: IrFns::parse_op::<T>,
        // 钩子为 `None` 的不实例化包装
        print: if <T as IRPrint>::PRINT.is_some() { Some(IrFns::print_op::<T>) } else { None },
        result_names: if <T as IRPrint>::RESULT_NAMES.is_some() { Some(IrFns::result_names_of::<T>) } else { None },
        arg_names: if <T as IRPrint>::ARG_NAMES.is_some() { Some(IrFns::arg_names_of::<T>) } else { None },
        shadow_args: if <T as IRPrint>::SHADOW_ARGS.is_some() { Some(IrFns::shadow_args_of::<T>) } else { None },
        accepts: IrFns::accepts_op::<T>,
        restate: IrFns::restate_op::<T>,
        default_state: IrFns::default_state_of::<T>,
        verify: if <T as IRVerify>::VERIFY.is_some() { Some(IrFns::verify_op::<T>) } else { None },
        props: <T as IRVerify>::PROPS,
        mem_items: <T as MemAccess>::ITEMS,
        mem_dead: const { MemItem::dead_class(<T as MemAccess>::ITEMS) },
        mem_access: if <T as MemAccess>::ACCESS.is_some() { Some(IrFns::mem_access_of::<T>) } else { None },
    };
}

/// 汇编读写的函数指针组（实现了 [`AsmParse`] / [`AsmPrint`] 的 op）
#[derive(Clone, Copy)]
pub struct AsmFns {
    /// 本 op 可能的助记符（含别名）
    pub mnemonics: &'static [&'static str],
    /// 读一条指令，写回成建 op 所需的状态
    pub parse: fn(&Context, &mut StaticSingleAssignment<'_>, &mut AsmCursor<'_>) -> Result<Operation, ParseError>,
    /// 打印一条指令
    pub print: fn(&Operation, &Context, &StaticSingleAssignment<'_>, &AsmPrinter) -> Result<String, PrintError>,
}

impl FnSet for AsmFns {
    type Threads = Local;
}

impl AsmFns {
    /// `op` 转不成结构体：IR 不合法
    fn invalid(ctx: &Context, op: &Operation) -> PrintError {
        PrintError::new(alloc::format!("`{}` 的属性或类型不合法", ctx.sym_str(op.name())))
    }

    fn parse_op<'a, T: Op + for<'b> AsmParse<'b>>(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Operation, ParseError> {
        let t = <T as AsmParse<'a>>::asm_parse(ctx, ssa, p)?;
        Ok(t.to_op(ssa.ctx()))
    }

    fn print_op<T: Op + AsmPrint>(op: &Operation, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        T::from_op(op, ctx).ok_or_else(|| AsmFns::invalid(ctx, op))?.asm_print(ctx, ssa, p)
    }
}

impl<T: Op + for<'b> AsmParse<'b> + AsmPrint> FnSetOf<T> for AsmFns {
    const VTABLE: &'static Self = &Self { mnemonics: <T as AsmParse<'static>>::MNEMONICS, parse: AsmFns::parse_op::<T>, print: AsmFns::print_op::<T> };
}

/// 机器码读写的函数指针组（实现了 [`MCParse`] / [`MCPrint`] 的 op）
#[derive(Clone, Copy)]
pub struct McFns {
    /// 匹配模式：`(掩码, 固定位)`，对开头至多 8 字节按小端读成的 `u64`
    pub patterns: &'static [(u64, u64)],
    /// 读一条指令，写回成建 op 所需的状态
    pub parse: fn(&Context, &mut StaticSingleAssignment<'_>, &mut McCursor<'_>) -> Result<Operation, ParseError>,
    /// 一条指令的字节写进 `out`
    pub print: fn(&Operation, &Context, &StaticSingleAssignment<'_>, &mut McOut) -> Result<(), PrintError>,
}

impl FnSet for McFns {
    type Threads = Local;
}

impl McFns {
    fn parse_op<'a, T: Op + for<'b> MCParse<'b>>(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Operation, ParseError> {
        let t = <T as MCParse<'a>>::mc_parse(ctx, ssa, p)?;
        Ok(t.to_op(ssa.ctx()))
    }

    fn print_op<T: Op + MCPrint>(op: &Operation, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        T::from_op(op, ctx).ok_or_else(|| AsmFns::invalid(ctx, op))?.mc_print(ctx, ssa, out)
    }
}

impl<T: Op + for<'b> MCParse<'b> + MCPrint> FnSetOf<T> for McFns {
    const VTABLE: &'static Self = &Self { patterns: <T as MCParse<'static>>::MATCH, parse: McFns::parse_op::<T>, print: McFns::print_op::<T> };
}

/// 注册表里的一个 op：`Op` 的常量，IR 读写的函数指针（必有），汇编 / 机器码的（可选）。只放 `&'static` 数据与函数指针
#[derive(Clone, Copy)]
pub struct OpRecord {
    /// 所属方言命名空间（`Op::DIALECT`）
    pub dialect: &'static str,
    /// op 名，不含方言前缀（`Op::NAME`）
    pub name: &'static str,
    /// region 是否与外部隔离（`Op::ISOLATED_FROM_ABOVE`）
    pub isolated: bool,
    /// region 内 op 的默认方言（`Op::DEFAULT_DIALECT`）
    pub default_dialect: &'static str,
    /// op 的 trait 名（`Op::TRAITS`）
    pub traits: &'static [&'static TraitNameType],
    /// 槽位表（`Op::SLOTS`）
    pub slots: &'static [Slot],
    /// 有没有 operand / 结果分段属性（`Op::SEGMENTS`）
    pub segs: [bool; 2],
    /// 字节码里的指令编号（`Op::OPCODE`）
    pub opcode: Option<u32>,
    pub ir: IrFns,
    /// op 结构体的类型名：认出同名的另一个类型
    type_name: fn() -> &'static str,
}

impl OpRecord {
    /// 类型 `T` 的记录（编译期算好；注册时取 `const { &OpRecord::of::<T>() }`，在只读数据里，同一类型同一地址）
    pub const fn of<T: for<'b> OpUNO<'b>>() -> Self {
        Self {
            dialect: <T as Op>::DIALECT,
            name: <T as Op>::NAME,
            isolated: <T as Op>::ISOLATED_FROM_ABOVE,
            default_dialect: <T as Op>::DEFAULT_DIALECT,
            traits: <T as Op>::TRAITS,
            slots: <T as Op>::SLOTS,
            segs: <T as Op>::SEGMENTS,
            opcode: <T as Op>::OPCODE,
            ir: <IrFns as FnSetOf<T>>::OF,
            type_name: core::any::type_name::<T>,
        }
    }

    /// 完整 op 名 `dialect.op`（建 op 时写进 `Operation` 的名字；注册与查找不用它）
    pub fn full_name(&self) -> String {
        let mut s = String::with_capacity(self.dialect.len() + 1 + self.name.len());
        s.push_str(self.dialect);
        s.push('.');
        s.push_str(self.name);
        s
    }

    /// 原始 `op` 能否转成此 op 结构体
    pub fn accepts(&self, op: &Operation, ctx: &Context) -> bool {
        (self.ir.accepts)(op, ctx)
    }

    /// op 自己的约束（[`IRVerify`]）；转不成结构体时报属性或类型不合法
    pub fn verify(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Result<(), VerifyMsg> {
        if let Some(f) = self.ir.verify {
            return f(ctx, ssa, op);
        }
        let (ctx, o) = (ssa.ctx(), ssa.op(op).data());
        if self.accepts(o, ctx) { Ok(()) } else { Err(IrFns::invalid(ctx, o)) }
    }

    /// op 声明的访存事实（[`MemAccess`]）：`traits(..)` 里声明的照数据直接从 op 读（不必建结构体），手写的经结构体，
    /// 都没有或转不成结构体时为 `None`
    pub fn mem_access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, buffer: &dyn Fn(Ty) -> bool) -> Option<Vec<Access>> {
        if !self.ir.mem_items.is_empty() {
            return MemItem::accesses(self.ir.mem_items, self.slots, ssa, op, buffer);
        }
        self.ir.mem_access.and_then(|f| f(ssa, op))
    }

    /// 声明了访存项的 op 结果都没人用时能不能删（[`MemItem::dead_class`] 定了的直接答，取决于字段的逐个看）；
    /// 没声明（手写或未知）时为 `None`
    pub fn dead_if_unused(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, buffer: &dyn Fn(Ty) -> bool) -> Option<bool> {
        match self.ir.mem_dead {
            _ if self.ir.mem_items.is_empty() => None,
            DeadClass::Yes => Some(true),
            DeadClass::No => Some(false),
            DeadClass::Depends => MemItem::dead_if_unused(self.ir.mem_items, self.slots, ssa, op, buffer),
        }
    }

    /// 读入通用格式时的 property 转换检查（[`IRVerify::PROPS`]；不用查的为 `Ok`）
    pub fn props(&self, op: &Operation, ctx: &Context) -> Result<(), String> {
        self.ir.props.map_or(Ok(()), |f| f(op, ctx))
    }

    /// custom 形式的打印（[`IRPrint::PRINT`]）；没有钩子或 `op` 转不成结构体时为 `None`（写通用格式）
    pub fn print(&self, op: &Operation, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> Option<String> {
        self.ir.print.and_then(|f| f(op, ctx, ssa, p))
    }

    /// custom 形式下结果的名字（[`IRPrint::RESULT_NAMES`]）；没有钩子为空表（用编号）
    pub fn result_names(&self, op: &Operation, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.ir.result_names.map_or_else(Vec::new, |f| f(op, ssa))
    }

    /// 第 `region` 个 region 入口块参数的名字（[`IRPrint::ARG_NAMES`]）；没有钩子为空表（用 `%argN`）
    pub fn arg_names(&self, op: &Operation, ssa: &StaticSingleAssignment<'_>, region: usize) -> Vec<Option<String>> {
        self.ir.arg_names.map_or_else(Vec::new, |f| f(op, ssa, region))
    }

    /// 第 `region` 个 region 入口块参数遮蔽的值（[`IRPrint::SHADOW_ARGS`]）；没有钩子为空表（不遮蔽）
    pub fn shadow_args(&self, op: &Operation, ssa: &StaticSingleAssignment<'_>, region: usize) -> Vec<ValueId> {
        self.ir.shadow_args.map_or_else(Vec::new, |f| f(op, ssa, region))
    }
}

impl core::fmt::Debug for OpRecord {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}", self.dialect, self.name)
    }
}

/// 表里的一项：op 的记录，可选的汇编 / 机器码读写（都是编译期生成的 `&'static` 数据）
#[derive(Clone, Copy)]
struct OpEntry {
    ir: &'static OpRecord,
    asm: Option<&'static AsmFns>,
    mc: Option<&'static McFns>,
}

/// 方言已注册的 op：按 op 名（不含方言前缀）索引，保持注册次序。
#[derive(Default)]
pub struct OpTable {
    table: FnTable<&'static str, OpEntry>,
}

impl OpTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// op 名（不含前缀）对应的已注册 op。
    pub fn get(&self, name: &str) -> Option<&'static OpRecord> {
        self.table.get(name).map(|e| e.ir)
    }

    pub fn len(&self) -> usize {
        self.table.len()
    }

    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    /// 只留 `keep` 说留的 op（按 op 名，不含方言前缀），次序不变：去掉某个扩展（扩展是否启用就看 op 有没有注册）
    pub fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        let old = core::mem::take(&mut self.table);
        for (_, &k, &e) in old.iter() {
            if keep(k) {
                self.table.insert(k, e);
            }
        }
    }

    /// 改已注册的 `name` 的记录（位置不变）
    fn update(&mut self, name: &'static str, f: impl FnOnce(&mut OpEntry)) {
        assert!(self.table.update(name, f), "op `{name}` 须先 register_op 再登记汇编 / 机器码");
    }
}

impl core::fmt::Debug for OpTable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_set().entries(self.table.iter().map(|(_, k, _)| k)).finish()
    }
}

/// [`Dialect::GENERIC`] 钩子
pub type GenericFn = fn(&Operation, &StaticSingleAssignment<'_>) -> bool;

/// 方言：命名空间与它的 op 注册表。op 只能注册到方言里：`dialect.register_op::<AddOp>()`；
/// 注册后按完整 op 名（`dialect.op`）匹配前缀查找。
///
/// 注册的 op 结构体不带生命周期参数（数据为 `'static`），以便同一张表用于任意来源的文本。
/// 按能力分开登记：[`register_op`](Self::register_op) 是 IR 文字（必需），
/// [`register_asm`](Self::register_asm) / [`register_mc`](Self::register_mc) 分别加上汇编 / 机器码。
pub trait Dialect {
    /// 方言命名空间，即 op 名中 `.` 之前的部分。
    const NAMESPACE: &str;

    /// 把本方言的类型、属性的写法登记进 `ctx`（`#[mlir::dialect(.., types(..), attrs(..))]` 生成）
    fn declare(ctx: &mut Context)
    where
        Self: Sized,
    {
        let _ = ctx;
    }

    fn ops(&self) -> &OpTable;

    /// 本方言给出别名的属性（MLIR 的 `OpAsmDialectInterface::getAlias`）：属性文字的开头与别名的基础名，
    /// 如 builtin 的 `("affine_map<", "map")`。默认没有。
    fn aliases() -> &'static [(&'static str, &'static str)]
    where
        Self: Sized,
    {
        &[]
    }

    fn ops_mut(&mut self) -> &mut OpTable;

    /// 本方言的缓冲区类型（类型名，如 `calvx.view`）：单参数的 `Reads(x)` / `Writes(x)` / `Frees(x)` 对这些类型的值也算访存
    /// （内建只认 memref、unranked memref、`!llvm.ptr`，见 [`Access::is_buffer`]）。默认没有
    fn buffer_types() -> &'static [&'static str]
    where
        Self: Sized,
    {
        &[]
    }

    /// 哪些 op 此刻写不成 custom 形式、custom 输出里要改写通用格式（双重身份的 op 分配寄存器之后，custom 格式写不出各值的寄存器）。
    /// 默认没有
    const GENERIC: Option<GenericFn> = None;

    /// 本方言的 fixup 回填（SPEC 6.9）。默认没有：本方言的 op 不引用块地址。
    fn fixups(&self) -> Option<Box<dyn Fixups>> {
        None
    }

    /// 本方言的 op 属于哪台机器（汇编助记符表、机器码判定表、fixup 按机器存）。默认就是本方言：方言自成一台机器。
    /// 插件方言（同一颗核的厂商扩展，如 riscv 上的玄铁扩展、CCU 的宽指令）写宿主的命名空间：它的 op 与宿主的一起读写、反汇编，
    /// 机器模式与前缀仍由宿主定
    fn machine() -> &'static str
    where
        Self: Sized,
    {
        Self::NAMESPACE
    }

    /// 本方言的机器模式（含义由方言定，如 x86 的 64 / 32 位；默认 0）。汇编、机器码读写时由
    /// [`AsmCursor::mode`](crate::AsmCursor::mode)、[`McCursor::mode`](crate::McCursor::mode)、[`McOut::mode`](crate::McOut::mode) 取得。
    fn mode(&self) -> u32 {
        0
    }

    /// 机器码选指令时跳过的前缀字节（不参与判定表匹配，由 op 自己读）：开头一串前缀里，`skip` 的字节查表时去掉，
    /// `keep` 的字节照样参与匹配（可与 `skip` 的交错，如 x86 的 `F3 67 64 66 A5`）。默认没有前缀
    fn mc_prefixes(&self) -> McPrefixes {
        McPrefixes::default()
    }

    /// 一条空操作指令的机器码（[`Dialects::print_mc`] 对齐环头时用它填充）；默认没有，不填充
    fn mc_nop(&self) -> Vec<u8> {
        Vec::new()
    }

    /// 注册 op 类型 `T`。同一个类型可以重复注册：从头登记，汇编 / 机器码登记一并清掉。
    ///
    /// # Panics
    ///
    /// `T::DIALECT` 不是本方言时；同名的 op 已由另一个类型注册时（悄悄盖掉会让前一个永远用不到）。
    fn register_op<T>(&mut self)
    where
        T: for<'a> OpUNO<'a>,
    {
        let r: &'static OpRecord = const { &OpRecord::of::<T>() };
        assert_eq!(r.dialect, Self::NAMESPACE, "op {}.{} 不属于方言 {}", r.dialect, r.name, Self::NAMESPACE);
        if let Some(old) = self.ops().get(r.name) {
            let (old, new) = ((old.type_name)(), (r.type_name)());
            assert_eq!(old, new, "op {}.{} 已由另一个类型注册", r.dialect, r.name);
        }
        self.ops_mut().table.insert(r.name, OpEntry { ir: r, asm: None, mc: None });
    }

    /// 给已注册的 op `T` 加上汇编读写。
    ///
    /// # Panics
    ///
    /// `T` 尚未 [`register_op`](Self::register_op) 时。
    fn register_asm<T>(&mut self)
    where
        T: Op + for<'a> AsmParse<'a> + AsmPrint,
    {
        self.ops_mut().update(<T as Op>::NAME, |e| e.asm = Some(<AsmFns as FnSetOf<T>>::VTABLE));
    }

    /// 给已注册的 op `T` 加上机器码读写。
    ///
    /// # Panics
    ///
    /// `T` 尚未 [`register_op`](Self::register_op) 时。
    fn register_mc<T>(&mut self)
    where
        T: Op + for<'a> MCParse<'a> + MCPrint,
    {
        self.ops_mut().update(<T as Op>::NAME, |e| e.mc = Some(<McFns as FnSetOf<T>>::VTABLE));
    }

    /// 注册机器指令 `T`：op、汇编、机器码一起
    fn register_insn<T>(&mut self)
    where
        T: for<'a> OpUNO<'a> + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint,
    {
        self.register_op::<T>();
        self.register_asm::<T>();
        self.register_mc::<T>();
    }

    /// 完整 op 名是否带本方言前缀；带则返回去掉前缀后的 op 名。
    fn strip_prefix(name: &str) -> Option<&str> {
        name.strip_prefix(Self::NAMESPACE)?.strip_prefix('.')
    }

    /// 按完整 op 名查找已注册的 op。
    fn lookup(&self, name: &str) -> Option<&'static OpRecord> {
        self.ops().get(Self::strip_prefix(name)?)
    }
}

/// 机器码判定表（判定树）：每个结点取其中各模式共有、且并非处处相同的若干固定位作桶号，
/// 桶里模式仍多就在桶内按同样规则再分（16 / 32 位混排的指令集第一层只能按长度位分）；
/// 叶子里按掩码由细到粗排列。每个模式只落在一个叶子里。
#[derive(Debug)]
struct Decoder {
    /// 结点，`nodes[0]` 是根
    nodes: Vec<Node>,
}

/// 判定树的结点
#[derive(Debug)]
enum Node {
    /// 按 `select` 位（由低到高拼成下标）分到子结点（`nodes` 里的下标）
    Split { select: Vec<u8>, children: Vec<usize> },
    /// 逐个比对
    Leaf(Vec<(u64, u64, u32)>),
}

impl Default for Decoder {
    fn default() -> Self {
        Self { nodes: vec![Node::Leaf(Vec::new())] }
    }
}

impl Decoder {
    /// 一层桶号最多用几位
    const MAX_SELECT: usize = 8;
    /// 不超过这么多模式就不再分
    const LEAF: usize = 4;

    fn build(patterns: &[(u64, u64, u32)]) -> Self {
        let mut d = Self { nodes: Vec::new() };
        d.add(patterns.to_vec());
        d
    }

    /// 为 `patterns` 建子树，返回其根的下标
    fn add(&mut self, mut patterns: Vec<(u64, u64, u32)>) -> usize {
        let at = self.nodes.len();
        // 所有模式都固定、且并非处处相同的位，才能分桶
        let common = patterns.iter().fold(u64::MAX, |m, &(mask, _, _)| m & mask);
        let first = patterns.first().map_or(0, |p| p.1);
        let differ = patterns.iter().fold(0u64, |d, &(_, bits, _)| d | (bits ^ first)) & common;
        if patterns.len() <= Self::LEAF || differ == 0 {
            patterns.sort_by_key(|&(mask, _, kind)| (core::cmp::Reverse(mask.count_ones()), kind));
            self.nodes.push(Node::Leaf(patterns));
            return at;
        }
        let select: Vec<u8> = (0..64u8).rev().filter(|&b| differ >> b & 1 != 0).take(Self::MAX_SELECT).collect();
        let mut groups = vec![Vec::new(); 1 << select.len()];
        for p in patterns {
            groups[Self::index(&select, p.1)].push(p);
        }
        self.nodes.push(Node::Split { select, children: Vec::new() });
        let children: Vec<usize> = groups.into_iter().map(|g| self.add(g)).collect();
        if let Node::Split { children: c, .. } = &mut self.nodes[at] {
            *c = children;
        }
        at
    }

    fn index(select: &[u8], word: u64) -> usize {
        select.iter().enumerate().fold(0, |i, (k, &b)| i | ((word >> b & 1) as usize) << k)
    }

    /// `word` 落到的叶子
    fn leaf(&self, word: u64) -> &[(u64, u64, u32)] {
        let mut n = 0;
        loop {
            match &self.nodes[n] {
                Node::Split { select, children } => n = children[Self::index(select, word)],
                Node::Leaf(v) => return v,
            }
        }
    }

    /// 与 `word` 匹配的 op，按优先次序
    fn candidates(&self, word: u64) -> impl Iterator<Item = u32> + '_ {
        self.leaf(word).iter().filter(move |&&(mask, bits, _)| word & mask == bits).map(|&(_, _, kind)| kind)
    }
}

/// 机器码开头的前缀字节（[`Dialect::mc_prefixes`]）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct McPrefixes {
    /// 查判定表时去掉的
    pub skip: &'static [u8],
    /// 可与 `skip` 交错、照样参与匹配的
    pub keep: &'static [u8],
}

impl McPrefixes {
    /// 查判定表用的字：开头 `b` 去掉前缀串里 `skip` 的字节后的小端 8 字节
    pub(crate) fn word(&self, b: &[u8]) -> u64 {
        let mut w = [0u8; 8];
        let mut n = 0;
        let mut in_prefix = !self.skip.is_empty();
        for &x in b {
            if n == 8 {
                break;
            }
            if in_prefix && self.skip.contains(&x) {
                continue;
            }
            if !self.keep.contains(&x) {
                in_prefix = false;
            }
            w[n] = x;
            n += 1;
        }
        u64::from_le_bytes(w)
    }
}

/// 助记符 ⇒ 候选 op（注册次序）
type Mnemonics = HashMap<Box<str>, SmallVec<[u32; 4]>>;

/// 一个方言的汇编 / 机器码查找表
#[derive(Debug, Default)]
struct Machine {
    /// 有汇编 / 机器码读写的 op 的编号，注册次序：下面两张表由它们建
    kinds: Vec<u32>,
    /// 第一次读汇编时建
    mnemonics: Lazy<Mnemonics>,
    /// 第一次读机器码时建
    decoder: Lazy<Decoder>,
    fixups: Option<Box<dyn Fixups>>,
    /// [`Dialect::mode`]
    mode: u32,
    /// [`Dialect::mc_prefixes`]
    prefixes: McPrefixes,
    /// [`Dialect::mc_nop`]
    nop: Vec<u8>,
}

impl core::fmt::Debug for dyn Fixups {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Fixups")
    }
}

/// 解析与打印时可用的全部方言。
#[derive(Default)]
pub struct Dialects {
    /// 记录，按编号（kind）：下标即编号
    ops: Vec<OpEntry>,
    /// `(方言, op 名)` → 编号：解析时每个 op 按名字查一次，用哈希（有序表逐层比较字符串，曾占读入的 5%）
    index: IdMap<(&'static str, &'static str), u32>,
    /// 各方言给出的别名规则（属性文字的开头，基础名）
    aliases: Vec<(&'static str, &'static str)>,
    /// 各方言的 [`Dialect::declare`]
    declares: Vec<fn(&mut Context)>,
    /// 各方言登记的缓冲区类型名（[`Dialect::buffer_types`]）
    buffers: Vec<&'static str>,
    machines: HashMap<&'static str, Machine>,
    /// 插件方言 ⇒ 宿主机器（[`Dialect::machine`]；不在表里的方言自成一台）
    homes: HashMap<&'static str, &'static str>,
    /// 有 [`Dialect::GENERIC`] 钩子的方言
    generic: HashMap<&'static str, GenericFn>,
}

impl core::fmt::Debug for Dialects {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list().entries(self.ops.iter().map(|e| e.ir)).finish()
    }
}

impl Dialects {
    /// 完整 op 名在第一个 `.` 处切开（方言名不含点）
    fn split_name(name: &str) -> Option<(&str, &str)> {
        name.split_once('.')
    }
}

impl Dialects {
    pub fn new() -> Self {
        Self::default()
    }

    /// 加入方言 `d`（取走它已注册的 op）。同名 op 以后加入的为准。
    pub fn add<D: Dialect>(&mut self, mut d: D) {
        self.aliases.extend_from_slice(D::aliases());
        self.buffers.extend_from_slice(D::buffer_types());
        self.declares.push(D::declare);
        if let Some(f) = D::GENERIC {
            self.generic.insert(D::NAMESPACE, f);
        }
        let table = core::mem::take(d.ops_mut());
        let fixups = d.fixups();
        let home = D::machine();
        if home != D::NAMESPACE {
            self.homes.insert(D::NAMESPACE, home);
        }
        let machine = self.machines.entry(home).or_default();
        if fixups.is_some() {
            machine.fixups = fixups;
        }
        // 模式、前缀归宿主（插件不改）
        if home == D::NAMESPACE {
            machine.mode = d.mode();
            machine.prefixes = d.mc_prefixes();
            machine.nop = d.mc_nop();
        }
        for (_, _, &e) in table.table.iter() {
            let kind = Self::insert(&mut self.ops, &mut self.index, e);
            if e.asm.is_some() || e.mc.is_some() {
                machine.kinds.push(kind);
            }
        }
        // 已经建过的表不含这次加入的 op
        machine.mnemonics = Lazy::default();
        machine.decoder = Lazy::default();
    }

    /// 方言 `ns` 的助记符表
    fn mnemonics(&self, ns: &str) -> Option<&Mnemonics> {
        let machine = self.machines.get(ns)?;
        Some(machine.mnemonics.get_or(|| {
            let mut all = Mnemonics::new();
            for &kind in &machine.kinds {
                let Some(asm) = self.asm(kind) else { continue };
                for m in asm.mnemonics.iter().copied() {
                    all.entry(Box::from(m)).or_default().push(kind);
                }
            }
            all
        }))
    }

    /// 方言 `ns` 的判定表
    fn decoder(&self, ns: &str) -> Option<&Decoder> {
        let machine = self.machines.get(ns)?;
        Some(machine.decoder.get_or(|| {
            let mut patterns = Vec::new();
            for &kind in &machine.kinds {
                let Some(mc) = self.mc(kind) else { continue };
                patterns.extend(mc.patterns.iter().map(|&(mask, bits)| (mask, bits, kind)));
            }
            Decoder::build(&patterns)
        }))
    }

    /// 登记一条记录，返回它的编号；同名的已有记录原地替换、编号不变
    fn insert(ops: &mut Vec<OpEntry>, index: &mut IdMap<(&'static str, &'static str), u32>, e: OpEntry) -> u32 {
        let k = *index.entry((e.ir.dialect, e.ir.name)).or_insert(ops.len() as u32);
        match ops.get_mut(k as usize) {
            Some(old) => *old = e,
            None => ops.push(e),
        }
        k
    }

    /// 各方言给出的别名规则（打印时照此取别名）
    pub fn aliases(&self) -> &[(&'static str, &'static str)] {
        &self.aliases
    }

    /// 值的类型是缓冲区：内建的（[`Access::is_buffer`]），或某个方言登记的（[`Dialect::buffer_types`]）
    pub fn is_buffer(&self, ctx: &Context, t: Ty) -> bool {
        Access::is_buffer(ctx, t) || matches!(ctx.ty_data(t), TypeData::Extended { name, .. } if self.buffers.contains(&ctx.sym_str(*name)))
    }

    /// 把各方言登记进 `ctx`，在建图之前：每个 op 的 trait（之后 `ctx.has_trait(op, Traits::X)` 可查），方言类型、属性的写法
    pub fn declare(&self, ctx: &mut Context) {
        self.declares.iter().for_each(|f| f(ctx));
        for (k, e) in (0u32..).zip(&self.ops) {
            ctx.declare_op(k, e.ir.traits);
            // properties 只存值，名字按编号从 `ctx` 里登记的槽位表取
            ctx.declare_slots(k, e.ir.slots, e.ir.segs);
        }
    }

    /// 在 `at` 处新建 op `t`（登记的 op 编号按名字查好），返回它。不经 `Rewriter` 改 IR 的 pass（分配后的机器方言 pass 等）建 op 用
    pub fn create_op<T: Op>(&self, ssa: &mut StaticSingleAssignment<'_>, t: &T, at: At) -> OpId {
        let op = t.to_op(ssa.ctx());
        self.create_state(ssa, op, at)
    }

    /// 同 [`Dialects::create_op`]，op 由状态给出（带着完整名字；常量物化等只拿到状态时）
    pub fn create_state(&self, ssa: &mut StaticSingleAssignment<'_>, mut st: Operation, at: At) -> OpId {
        self.stamp(ssa.ctx(), &mut st);
        let op = ssa.create(st);
        ssa.op_mut(op).insert(at);
        op
    }

    /// 完整 op 名（`dialect.op`）的编号
    pub fn kind_of(&self, name: &str) -> Option<u32> {
        let (d, n) = Dialects::split_name(name)?;
        // 键的 `'static` 借用缩短成查询名字的生命周期（协变），查找时不分配
        let index: &IdMap<(&str, &str), u32> = &self.index;
        index.get(&(d, n)).copied()
    }

    /// 注册过的全部 op（按编号）
    pub fn ops(&self) -> impl Iterator<Item = &'static OpRecord> + '_ {
        self.ops.iter().map(|e| e.ir)
    }

    /// 编号 `kind` 的 op（解析时已知编号，免得再按名字查一遍）
    pub fn op(&self, kind: u32) -> Option<&'static OpRecord> {
        self.ops.get(kind as usize).map(|e| e.ir)
    }

    /// 按完整 op 名查找
    pub fn lookup(&self, name: &str) -> Option<&'static OpRecord> {
        self.op(self.kind_of(name)?)
    }

    /// 按名字给 `op` 填上编号（没注册的为 `None`），并登记这个编号的 property 名：`op` 只存 property 的值，名字按编号取，
    /// 不登记就打印不出、按名字查不到。建 op 之前都要经这里（登记过的只是查一次表）
    pub(crate) fn stamp(&self, ctx: &Context, op: &mut Operation) {
        let kind = self.kind_of(ctx.sym_str(op.name()));
        self.stamp_as(ctx, op, kind);
    }

    /// 同 [`stamp`](Self::stamp)，编号已知
    pub(crate) fn stamp_as(&self, ctx: &Context, op: &mut Operation, kind: Option<u32>) {
        if let Some((k, r)) = kind.and_then(|k| Some((k, self.op(k)?))) {
            ctx.declare_slots(k, r.slots, r.segs);
        }
        op.set_kind(kind);
    }

    /// `op` 的编号：优先用它记下的编号（名字核对一致才用），否则按名字查
    pub fn kind_of_op(&self, ctx: &Context, op: &Operation) -> Option<u32> {
        let name = ctx.sym_str(op.name());
        match op.kind() {
            Some(k) if self.op(k).is_some_and(|r| Dialects::split_name(name) == Some((r.dialect, r.name))) => Some(k),
            _ => self.kind_of(name),
        }
    }

    /// `root` 之下没记编号（或记的与名字不符）的 op 补上编号：宿主自己 `ssa.create` 出来、没填编号的 op，
    /// 不补就查不到 trait（`ctx.has_trait` 按编号查），CSE、trivially dead 之类都会当它是未知 op 跳过
    pub fn stamp_kinds(&self, ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        for o in ops {
            let data = ssa.op(o).data();
            if self.kind_of_op(ssa.ctx(), data) != data.kind() {
                ssa.op_mut(o).edit(|d, ctx| self.stamp(ctx, d));
            }
        }
    }

    /// `op` 此刻是否写不成 custom 形式（[`Dialect::GENERIC`]）
    pub(crate) fn writes_generic(&self, r: &OpRecord, op: &Operation, ssa: &StaticSingleAssignment<'_>) -> bool {
        !self.generic.is_empty() && self.generic.get(r.dialect).is_some_and(|f| f(op, ssa))
    }

    /// `op` 的记录
    pub fn entry(&self, ctx: &Context, op: &Operation) -> Option<&'static OpRecord> {
        self.op(self.kind_of_op(ctx, op)?)
    }

    /// 校验 `root` 及其内部各 op 自己的约束（[`IRVerify`]，经记录按名字调到），报第一个不满足的 op 与消息；
    /// 跨 op 的全局约束（支配、符号引用）不在这里。各 op 互不相干，分批并行
    pub fn verify(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), (OpId, VerifyMsg)> {
        let check = |op: OpId| self.entry(ssa.ctx(), ssa.op(op).data())?.verify(ctx, ssa, op).err().map(|m| (op, m));
        // 按层展开到够分为止，其余由各任务自己往里走；每份是一个 op，与要不要连同里面的一起查。次序仍是先序
        let batches = exec.threads() * 4;
        let mut parts = vec![(root, true)];
        while exec.threads() > 1 && parts.len() < batches && parts.iter().any(|&(op, whole)| whole && !ssa.op(op).regions().is_empty()) {
            let mut next = Vec::new();
            for (op, whole) in parts {
                next.push((op, false));
                if whole {
                    let blocks = ssa.op(op).regions().iter().flat_map(|&r| ssa.region(r).blocks());
                    next.extend(blocks.flat_map(|&b| ssa.block(b).ops()).map(|o| (o, true)));
                }
            }
            parts = next;
        }
        let batch = parts.len().div_ceil(batches);
        let mut firsts: Vec<Option<(OpId, VerifyMsg)>> = parts.chunks(batch).map(|_| None).collect();
        exec.scope(|s| {
            for (parts, first) in parts.chunks(batch).zip(&mut firsts) {
                let run = move || *first = parts.iter().find_map(|&(op, whole)| if whole { ssa.op(op).preorder().find_map(check) } else { check(op) });
                s.execute(run, None);
            }
        });
        firsts.into_iter().flatten().next().map_or(Ok(()), Err)
    }

    /// `op` 的访存（SPEC 12.17.1）：`NoMemoryEffect` 为空；声明了访存事实的取声明的；`HasRecursiveMemoryEffects` 再并上
    /// region 里各 op 的（其中有未知的则整体未知）；都不是为 `None`（未知，调用方按什么都可能读写处理）
    pub fn mem_access(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Access>> {
        let data = ssa.op(op).data();
        if ctx.has_trait(data, Traits::NO_MEMORY_EFFECT) {
            return Some(Vec::new());
        }
        let own = self.entry(ctx, data).and_then(|r| r.mem_access(ssa, op, &|t| self.is_buffer(ctx, t)));
        if !ctx.has_trait(data, Traits::HAS_RECURSIVE_MEMORY_EFFECTS) {
            return own;
        }
        let mut out = own.unwrap_or_default();
        for &r in ssa.op(op).regions() {
            for &b in ssa.region(r).blocks() {
                for o in ssa.block(b).ops() {
                    out.extend(self.mem_access(ctx, ssa, o)?);
                }
            }
        }
        Some(out)
    }

    /// 结果都没人用时 `op` 能不能删（只看访存：`NoMemoryEffect` 能删；声明了访存项的按 [`OpRecord::dead_if_unused`]）；
    /// 要看 region 里的 op（`HasRecursiveMemoryEffects`）、手写或未知的为 `None`，调用方照 [`Self::mem_access`] 判
    pub fn dead_if_unused(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<bool> {
        let data = ssa.op(op).data();
        if ctx.has_trait(data, Traits::NO_MEMORY_EFFECT) {
            return Some(true);
        }
        if ctx.has_trait(data, Traits::HAS_RECURSIVE_MEMORY_EFFECTS) {
            return None;
        }
        self.entry(ctx, data)?.dead_if_unused(ssa, op, &|t| self.is_buffer(ctx, t))
    }

    /// 编号 `kind` 的汇编读写
    pub fn asm(&self, kind: u32) -> Option<&'static AsmFns> {
        self.ops.get(kind as usize)?.asm
    }

    /// 编号 `kind` 的机器码读写
    pub fn mc(&self, kind: u32) -> Option<&'static McFns> {
        self.ops.get(kind as usize)?.mc
    }

    /// 方言 `ns`（的宿主）一条空操作指令的机器码（[`Dialect::mc_nop`]）；没有时为空
    pub fn mc_nop(&self, ns: &str) -> &[u8] {
        self.machines.get(self.machine_of(ns)).map_or(&[], |m| &m.nop)
    }

    /// 方言 `ns` 的 fixup 回填
    pub fn fixups(&self, ns: &str) -> Option<&dyn Fixups> {
        self.machines.get(ns)?.fixups.as_deref()
    }

    /// 完整名为 `name` 的 op 已注册（扩展是否启用就看它的 op 有没有注册）
    pub fn has_op(&self, name: &str) -> bool {
        self.kind_of(name).is_some()
    }

    /// op 类型 `T` 已注册
    pub fn has<T: Op>(&self) -> bool {
        self.index.contains_key(&(<T as Op>::DIALECT, <T as Op>::NAME))
    }

    /// 方言 `ns` 的机器模式（[`Dialect::mode`]；没有这个方言为 0）
    pub fn mode(&self, ns: &str) -> u32 {
        self.machines.get(ns).map_or(0, |t| t.mode)
    }

    /// 各机器方言的模式（不是 0 的）
    pub(crate) fn modes(&self) -> impl Iterator<Item = (&'static str, u32)> + '_ {
        self.machines.iter().filter(|(_, m)| m.mode != 0).map(|(ns, m)| (*ns, m.mode))
    }

    /// 方言 `ns` 的 op 所属的机器（插件方言为宿主，见 [`Dialect::machine`]）
    pub fn machine_of<'s>(&'s self, ns: &'s str) -> &'s str {
        self.homes.get(ns).copied().unwrap_or(ns)
    }

    /// 方言 `ns` 中助记符 `m` 的候选 op（注册次序）
    pub fn by_mnemonic(&self, ns: &str, m: &str) -> &[u32] {
        self.mnemonics(ns).and_then(|t| t.get(m)).map_or(&[], |v| v.as_slice())
    }

    /// 方言 `ns` 查判定表用的字（去掉可跳过的前缀，见 [`Dialect::mc_prefixes`]）
    pub(crate) fn mc_word(&self, ns: &str, b: &[u8]) -> u64 {
        self.machines.get(ns).map_or(0, |t| t.prefixes.word(b))
    }

    /// 方言 `ns` 中与机器码字 `word`（开头至多 8 字节的小端值）匹配的 op，按优先次序
    pub fn by_word(&self, ns: &str, word: u64) -> impl Iterator<Item = u32> + '_ {
        self.decoder(ns).into_iter().flat_map(move |t| t.candidates(word))
    }
}

// ---- 行为注册表 ----

/// 一种行为的注册表：每个键可登记多项（按登记顺序）；按 op 查时取第一项
pub struct Table<H: ?Sized> {
    by_name: IdMap<String, Entries<H>>,
}

/// 表项类型 `H` 能为具体 op 类型 `T` 做出一项（`H` 是行为的表项 trait，`T` 实现了该行为）
pub trait Entry<T> {
    fn entry() -> Box<Self>;
}

impl<H: ?Sized> Default for Table<H> {
    fn default() -> Self {
        Self { by_name: IdMap::default() }
    }
}

impl<H: ?Sized> Table<H> {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记 op `T`（同名的旧登记被替换）
    pub fn add<T: Op>(&mut self) -> &mut Self
    where
        H: Entry<T>,
    {
        self.by_name.insert(Typed::<T>::name(), Entries::One(H::entry()));
        self
    }

    /// 在键 `key` 下追加一项
    pub fn push(&mut self, key: String, h: Box<H>) -> &mut Self {
        self.list_mut(key).push(h);
        self
    }

    /// 键 `key` 下的项（要按自己的顺序插入时用）
    pub fn list_mut(&mut self, key: String) -> &mut Vec<Box<H>> {
        self.by_name.entry(key).or_insert(Entries::Many(Vec::new())).list_mut()
    }

    /// 键 `key` 下登记过
    #[inline]
    pub fn contains(&self, key: &str) -> bool {
        self.by_name.contains_key(key)
    }

    /// 键 `key` 的第一项
    #[inline]
    pub fn get(&self, key: &str) -> Option<&H> {
        self.by_name.get(key).and_then(Entries::first)
    }

    /// 键 `key` 的全部项
    #[inline]
    pub fn all(&self, key: &str) -> &[Box<H>] {
        self.by_name.get(key).map_or(&[], Entries::all)
    }

    /// `op` 的第一项（按完整 op 名）
    #[inline]
    pub fn handler(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&H> {
        self.get(ssa.op(op).name())
    }
}

// [`Table`] 一个键下的项：常见的只有一项时不多一层 `Vec` 间接。

/// 一个键下登记的项
enum Entries<H: ?Sized> {
    One(Box<H>),
    Many(Vec<Box<H>>),
}

impl<H: ?Sized> Entries<H> {
    /// 第一项
    #[inline]
    pub(crate) fn first(&self) -> Option<&H> {
        match self {
            Self::One(h) => Some(h),
            Self::Many(v) => v.first().map(|h| &**h),
        }
    }

    /// 全部项
    #[inline]
    pub(crate) fn all(&self) -> &[Box<H>] {
        match self {
            Self::One(h) => core::slice::from_ref(h),
            Self::Many(v) => v,
        }
    }

    /// 转成可追加的列表
    pub(crate) fn list_mut(&mut self) -> &mut Vec<Box<H>> {
        if let Self::One(_) = self {
            let Self::One(h) = core::mem::replace(self, Self::Many(Vec::new())) else { unreachable!() };
            *self = Self::Many(alloc::vec![h]);
        }
        match self {
            Self::Many(v) => v,
            Self::One(_) => unreachable!(),
        }
    }
}

// 表项适配：只记住具体 op 类型 `T`，各行为的表项 trait 为它实现。

/// 注册表里的一项：只记住具体 op 类型 `T`（不占空间）。各行为的表项 trait（`Handler` 等）分别为它实现：
/// 从 `StaticSingleAssignment` 取出 `T`，再调该行为的方法
pub struct Typed<T>(core::marker::PhantomData<fn() -> T>);

impl<T: mlircontext::Op> Typed<T> {
    /// 表项
    pub fn new() -> Self {
        Self(core::marker::PhantomData)
    }

    /// `T` 的完整 op 名（表的键），如 `arith.addi`
    pub fn name() -> alloc::string::String {
        [T::DIALECT, ".", T::NAME].concat()
    }
}

// ---- 用到时才算的值 ----

/// 用到时才算的值
pub(crate) struct Lazy<T> {
    at: AtomicPtr<T>,
    own: PhantomData<Box<T>>,
}

impl<T> Default for Lazy<T> {
    fn default() -> Self {
        Self { at: AtomicPtr::new(ptr::null_mut()), own: PhantomData }
    }
}

impl<T: Send + Sync> Lazy<T> {
    /// 已经算好的值
    pub(crate) fn get(&self) -> Option<&T> {
        // SAFETY: 不为空时是 [`Lazy::get_or`] 由 `Box` 转来、写好才发布的，只在 `drop`（独占）时释放
        unsafe { self.at.load(Acquire).as_ref() }
    }

    /// 取值，还没有就用 `f` 算
    pub(crate) fn get_or(&self, f: impl FnOnce() -> T) -> &T {
        if let Some(v) = self.get() {
            return v;
        }
        let fresh = Box::into_raw(Box::new(f()));
        match self.at.compare_exchange(ptr::null_mut(), fresh, AcqRel, Acquire) {
            // SAFETY: 刚发布，同 [`Lazy::get`]
            Ok(_) => unsafe { &*fresh },
            Err(won) => {
                // SAFETY: `fresh` 刚由上面的 `Box` 转来，没有发布出去
                drop(unsafe { Box::from_raw(fresh) });
                // SAFETY: `won` 是别的线程发布的，同 [`Lazy::get`]
                unsafe { &*won }
            }
        }
    }
}

impl<T> Drop for Lazy<T> {
    fn drop(&mut self) {
        let p = *self.at.get_mut();
        if !p.is_null() {
            // SAFETY: 由 `Box` 转来，这里独占，只释放一次
            drop(unsafe { Box::from_raw(p) });
        }
    }
}

impl<T> core::fmt::Debug for Lazy<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Lazy")
    }
}

// ---- 便利宏 `dialect!` ----

#[macro_export]
macro_rules! dialect {
    (Affine) => {
        $crate::dialects::affine::AffineDialect::all()
    };
    (Amdgpu) => {
        $crate::dialects::amdgpu::AmdgpuDialect::all()
    };
    (Arm) => {
        $crate::dialects::arm::ArmDialect::all()
    };
    (Arith) => {
        $crate::dialects::arith::ArithDialect::all()
    };
    (Bufferization) => {
        $crate::dialects::bufferization::BufferizationDialect::all()
    };
    (Builtin) => {
        $crate::dialects::builtin::BuiltinDialect::all()
    };
    (Cf) => {
        $crate::dialects::cf::CfDialect::all()
    };
    (Complex) => {
        $crate::dialects::complex::ComplexDialect::all()
    };
    (Emitc) => {
        $crate::dialects::emitc::EmitcDialect::all()
    };
    (Quant) => {
        $crate::dialects::quant::QuantDialect::all()
    };
    (Mpi) => {
        $crate::dialects::mpi::MpiDialect::all()
    };
    (Shard) => {
        $crate::dialects::shard::ShardDialect::all()
    };
    (Shape) => {
        $crate::dialects::shape::ShapeDialect::all()
    };
    (Async) => {
        $crate::dialects::async_::AsyncDialect::all()
    };
    (Func) => {
        $crate::dialects::func::FuncDialect::all()
    };
    (Gpu) => {
        $crate::dialects::gpu::GpuDialect::all()
    };
    (Index) => {
        $crate::dialects::index::IndexDialect::all()
    };
    (Linalg) => {
        $crate::dialects::linalg::LinalgDialect::all()
    };
    (Llvm) => {
        $crate::dialects::llvm::LlvmDialect::all()
    };
    (MlProgram) => {
        $crate::dialects::ml_program::MlProgramDialect::all()
    };
    (Math) => {
        $crate::dialects::math::MathDialect::all()
    };
    (Memref) => {
        $crate::dialects::memref::MemrefDialect::all()
    };
    (Rocdl) => {
        $crate::dialects::rocdl::RocdlDialect::all()
    };
    (Nvgpu) => {
        $crate::dialects::nvgpu::NvgpuDialect::all()
    };
    (Nvvm) => {
        $crate::dialects::nvvm::NvvmDialect::all()
    };
    (Xevm) => {
        $crate::dialects::xevm::XevmDialect::all()
    };
    (Xegpu) => {
        $crate::dialects::xegpu::XegpuDialect::all()
    };
    (Scf) => {
        $crate::dialects::scf::ScfDialect::all()
    };
    (SparseTensor) => {
        $crate::dialects::sparse_tensor::SparseTensorDialect::all()
    };
    (Tensor) => {
        $crate::dialects::tensor::TensorDialect::all()
    };
    (Tosa) => {
        $crate::dialects::tosa::TosaDialect::all()
    };
    (Transform) => {
        $crate::dialects::transform::TransformDialect::all()
    };
    (Ub) => {
        $crate::dialects::ub::UbDialect::all()
    };
    (Vector) => {
        $crate::dialects::vector::VectorDialect::all()
    };
    (Aarch64) => {
        <$crate::dialects::aarch64::Aarch64 as ::core::default::Default>::default()
    };
    (Riscv) => {
        <$crate::dialects::riscv::Riscv as ::core::default::Default>::default()
    };
    (X86) => {
        <$crate::dialects::x86::X86 as ::core::default::Default>::default()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoder_buckets() {
        // 三个 32 位模式：bits[31:28] 各不同
        let pats = [(0xF000_0000, 0x1000_0000, 0), (0xF000_0000, 0x2000_0000, 1), (0xFF00_0000, 0x1100_0000, 2)];
        let d = Decoder::build(&pats);
        assert_eq!(d.candidates(0x1100_0001).collect::<Vec<_>>(), [2, 0]); // 掩码细的在前
        assert_eq!(d.candidates(0x2345_6789).collect::<Vec<_>>(), [1]);
        assert_eq!(d.candidates(0x3000_0000).count(), 0);
    }

    #[test]
    fn decoder_nested() {
        // 16 / 32 位混排：共有位只有最低 2 位，32 位一支（低 2 位 11）要在桶内再按 opcode 分
        let mut pats: Vec<(u64, u64, u32)> = (0..32u32).map(|i| (0x7F, u64::from(i << 2 | 3), i)).collect();
        pats.extend([(0xE003, 0x0001, 100), (0xE003, 0x4001, 101), (0xFFFF, 0x0001, 102)]);
        let d = Decoder::build(&pats);
        assert!(d.leaf(0x0000_0013).len() <= Decoder::LEAF);
        assert_eq!(d.candidates(0x0050_0513).collect::<Vec<_>>(), [4]);
        assert_eq!(d.candidates(0x0001).collect::<Vec<_>>(), [102, 100]);
        assert_eq!(d.candidates(0x4501).collect::<Vec<_>>(), [101]);
        let kept: usize = d.nodes.iter().map(|n| if let Node::Leaf(v) = n { v.len() } else { 0 }).sum();
        assert_eq!(kept, pats.len());
        assert_eq!(Decoder::default().candidates(0).count(), 0);
    }
}

#[cfg(test)]
mod lazy_tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    /// 释放时记一次
    struct Counted<'a>(&'a AtomicUsize, usize);

    impl Drop for Counted<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(1, Relaxed);
        }
    }

    #[test]
    fn computed_once_when_asked() {
        let drops = AtomicUsize::new(0);
        let v = Lazy::default();
        assert!(v.get().is_none());
        assert_eq!(v.get_or(|| Counted(&drops, 7)).1, 7);
        assert_eq!(v.get_or(|| unreachable!("已经有了，不再算")).1, 7);
        assert_eq!(drops.load(Relaxed), 0);
        drop(v);
        assert_eq!(drops.load(Relaxed), 1);
        drop(Lazy::<Counted<'_>>::default());
        assert_eq!(drops.load(Relaxed), 1);
    }

    /// 几个线程同时要：都拿到同一份，算了几份就释放几份
    #[test]
    fn raced() {
        for _ in 0..200 {
            let (made, drops) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let v = Lazy::default();
            let seen: alloc::vec::Vec<(usize, usize)> = std::thread::scope(|s| {
                let hs: alloc::vec::Vec<_> = (0..4)
                    .map(|_| {
                        s.spawn(|| {
                            let x: &Counted<'_> = v.get_or(|| Counted(&drops, made.fetch_add(1, Relaxed)));
                            (ptr::from_ref(x) as usize, x.1)
                        })
                    })
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            assert!(seen.iter().all(|x| *x == seen[0]), "{seen:?}");
            drop(v);
            assert_eq!(made.load(Relaxed), drops.load(Relaxed));
        }
    }
}
