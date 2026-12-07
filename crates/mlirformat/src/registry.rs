//! op 注册表：方言（[`Dialect`]）注册 op，汇总成解析 / 打印用的 [`Dialects`]。
//!
//! 查找都不走字符串比较链：
//! - 每个 op 在 [`Dialects`] 中有稠密编号；建 op 时写进 `Operation::kind`，打印 / 读写时按下标直接取实现。
//! - 完整 op 名 → 编号：哈希表。
//! - 汇编：每个方言一张"助记符 → 候选 op"哈希表。
//! - 机器码：每个方言一张按固定位分桶的判定表，一个字只比较桶内的几项。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use std::collections::HashMap;

use mlircontext::{Context, Op, Operation, OperationState, Slot};
use smallvec::SmallVec;

use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Fixups, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// op 结构体放进方言 op 表的那一面（IR 文字模式）：表里存的就是 op 结构体本身（`Box::new(T::default())`），
/// 本 trait 对所有 `Op + IRParse + IRPrint` 的结构体自动实现，不用手写。
///
/// `Op` 是静态的一面（常量、构造、写回），带关联常量与构造函数，做不成 `dyn`；`OpUNO` 是同一结构体可 `dyn` 的一面。
/// 解析经结构体的 [`IRParse`]，再经 [`Op::state`] 写回成通用的 [`Operation`]；打印先 `TryFrom<&Operation>` 再 [`IRPrint`]。
pub trait OpUNO: Send + Sync {
    /// op 名，不含方言前缀
    fn name(&self) -> &str;

    /// 所属方言命名空间
    fn dialect(&self) -> &str;

    /// region 是否与外部隔离
    fn isolated(&self) -> bool;

    /// region 内 op 的默认方言
    fn default_dialect(&self) -> &str;

    /// op 的 trait 名（`Op::TRAITS`）
    fn traits(&self) -> &'static [&'static str];

    /// 槽位表（`Op::SLOTS`）
    fn slots(&self) -> &'static [Slot];

    /// 字节码里的指令编号（`Op::OPCODE`）
    fn opcode(&self) -> Option<u32>;

    /// 原始 `op` 能否转成此 op 结构体
    fn accepts(&self, op: &Operation<'_>) -> bool;

    /// 经结构体的 [`IRParse`] 读 custom 形式，写回成建 op 所需的状态
    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<OperationState<'a>, ParseError>;

    /// 经结构体的 [`IRPrint`] 打印 custom 形式；`op` 不是此结构体时为 `None`
    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> Option<String>;

    /// 结构体给出的结果名字
    fn result_names(&self, op: &Operation<'_>, ssa: &SsaCfg<'_>) -> Vec<Option<String>>;

    /// 结构体给出的第 `region` 个 region 入口块参数的名字
    fn arg_names(&self, op: &Operation<'_>, ssa: &SsaCfg<'_>, region: usize) -> Vec<Option<String>>;

    /// 把（临时拼出的）`op` 经结构体读一遍再写回：补齐缺省属性、整理分组；转不成结构体时为 `None`
    fn restate<'a>(&self, op: &Operation<'_>) -> Option<OperationState<'a>>;

    /// 结构体缺省值（`Default`）的状态：读入时补隐式终结符用（region 个数等）
    fn default_state<'a>(&self) -> OperationState<'a>;
}

/// op 结构体的汇编读写一面（实现了 [`AsmParse`] / [`AsmPrint`] 的 op 结构体自动实现），表里存的同样是结构体本身
pub trait AsmUNO: Send + Sync {
    /// 本 op 可能的助记符（含别名）
    fn mnemonics(&self) -> &'static [&'static str];

    /// 读一条指令，写回成建 op 所需的状态
    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<OperationState<'a>, ParseError>;

    /// 打印一条指令
    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError>;
}

/// op 结构体的机器码读写一面（实现了 [`MCParse`] / [`MCPrint`] 的 op 结构体自动实现），表里存的同样是结构体本身
pub trait McUNO: Send + Sync {
    /// 匹配模式：`(掩码, 固定位)`，对开头至多 8 字节按小端读成的 `u64`
    fn patterns(&self) -> &'static [(u64, u64)];

    /// 读一条指令，写回成建 op 所需的状态
    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<OperationState<'a>, ParseError>;

    /// 一条指令的字节写进 `out`
    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError>;
}

impl<T> OpUNO for T
where
    T: for<'a> Op<'a> + for<'a> IRParse<'a> + IRPrint + Send + Sync,
{
    fn name(&self) -> &str {
        <T as Op<'_>>::NAME
    }

    fn dialect(&self) -> &str {
        <T as Op<'_>>::DIALECT
    }

    fn isolated(&self) -> bool {
        <T as Op<'_>>::ISOLATED_FROM_ABOVE
    }

    fn default_dialect(&self) -> &str {
        <T as Op<'_>>::DEFAULT_DIALECT
    }

    fn traits(&self) -> &'static [&'static str] {
        <T as Op<'_>>::TRAITS
    }

    fn slots(&self) -> &'static [Slot] {
        <T as Op<'_>>::SLOTS
    }

    fn opcode(&self) -> Option<u32> {
        <T as Op<'_>>::OPCODE
    }

    fn accepts(&self, op: &Operation<'_>) -> bool {
        T::try_from(op).is_ok()
    }

    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<OperationState<'a>, ParseError> {
        let t = <T as IRParse<'a>>::ir_parse(ctx, ssa, p)?;
        Ok(<T as Op<'a>>::state(&t))
    }

    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> Option<String> {
        T::try_from(op).ok().filter(|t| t.custom(ssa)).map(|t| t.ir_print(ctx, ssa, p))
    }

    fn result_names(&self, op: &Operation<'_>, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        // 不起自己的名字的 op（绝大多数）不必为此转成结构体；debug 构建下照样转一次，核对常量没有漏设
        if !<T as Op<'_>>::CUSTOM_RESULT_NAMES {
            debug_assert!(
                T::try_from(op).map(|t| t.result_names(ssa)).unwrap_or_default().iter().all(Option::is_none),
                "{}.{} 覆盖了 result_names，但 Op::CUSTOM_RESULT_NAMES 为 false",
                <T as Op<'_>>::DIALECT,
                <T as Op<'_>>::NAME
            );
            return Vec::new();
        }
        T::try_from(op).map(|t| t.result_names(ssa)).unwrap_or_default()
    }

    fn arg_names(&self, op: &Operation<'_>, ssa: &SsaCfg<'_>, region: usize) -> Vec<Option<String>> {
        T::try_from(op).map(|t| t.arg_names(ssa, region)).unwrap_or_default()
    }

    fn restate<'a>(&self, op: &Operation<'_>) -> Option<OperationState<'a>> {
        T::try_from(op).ok().map(|t| <T as Op<'a>>::state(&t))
    }

    fn default_state<'a>(&self) -> OperationState<'a> {
        <T as Op<'a>>::state(&T::default())
    }
}

/// `op` 转不成结构体：IR 不合法
fn invalid(op: &Operation<'_>) -> PrintError {
    PrintError::new(alloc::format!("`{}` 的属性或类型不合法", &**op.name()))
}

impl<T> AsmUNO for T
where
    T: for<'a> Op<'a> + for<'a> AsmParse<'a> + AsmPrint + Send + Sync,
{
    fn mnemonics(&self) -> &'static [&'static str] {
        <T as AsmParse<'_>>::MNEMONICS
    }

    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<OperationState<'a>, ParseError> {
        let t = <T as AsmParse<'a>>::asm_parse(ctx, ssa, p)?;
        Ok(<T as Op<'a>>::state(&t))
    }

    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        T::try_from(op).map_err(|_| invalid(op))?.asm_print(ctx, ssa, p)
    }
}

impl<T> McUNO for T
where
    T: for<'a> Op<'a> + for<'a> MCParse<'a> + MCPrint + Send + Sync,
{
    fn patterns(&self) -> &'static [(u64, u64)] {
        <T as MCParse<'_>>::MATCH
    }

    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<OperationState<'a>, ParseError> {
        let t = <T as MCParse<'a>>::mc_parse(ctx, ssa, p)?;
        Ok(<T as Op<'a>>::state(&t))
    }

    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        T::try_from(op).map_err(|_| invalid(op))?.mc_print(ctx, ssa, out)
    }
}

/// 一个已注册的 op：IR 读写必有，汇编 / 机器码读写可选
struct OpEntry {
    ir: Box<dyn OpUNO>,
    asm: Option<Box<dyn AsmUNO>>,
    mc: Option<Box<dyn McUNO>>,
}

/// 方言已注册的 op：按 op 名（不含方言前缀）索引，保持注册次序。
#[derive(Default)]
pub struct OpTable {
    index: BTreeMap<&'static str, usize>,
    entries: Vec<OpEntry>,
}

impl OpTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// op 名（不含前缀）对应的已注册 op。
    pub fn get(&self, name: &str) -> Option<&dyn OpUNO> {
        self.index.get(name).map(|&i| &*self.entries[i].ir)
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    fn entry_mut(&mut self, name: &str) -> &mut OpEntry {
        let i = *self.index.get(name).unwrap_or_else(|| panic!("op `{name}` 须先 register_op 再登记汇编 / 机器码"));
        &mut self.entries[i]
    }
}

impl core::fmt::Debug for OpTable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_set().entries(self.index.keys()).finish()
    }
}

/// 方言：命名空间与它的 op 注册表。op 只能注册到方言里：`dialect.register_op::<AddOp>()`；
/// 注册后按完整 op 名（`dialect.op`）匹配前缀查找。
///
/// 注册的 op 结构体不带生命周期参数（数据为 `'static`），以便同一张表用于任意来源的文本。
/// 按能力分开登记：[`register_op`](Self::register_op) 是 IR 文字（必需），
/// [`register_asm`](Self::register_asm) / [`register_mc`](Self::register_mc) 分别加上汇编 / 机器码。
pub trait Dialect {
    /// 方言命名空间，即 op 名中 `.` 之前的部分。
    const NAMESPACE: &str;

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

    /// 本方言的 fixup 回填（SPEC 6.9）。默认没有：本方言的 op 不引用块地址。
    fn fixups(&self) -> Option<Box<dyn Fixups>> {
        None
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

    /// 注册 op 类型 `T`（重复注册覆盖原项，汇编 / 机器码登记一并清掉）。
    ///
    /// # Panics
    ///
    /// `T::DIALECT` 不是本方言时。
    fn register_op<T>(&mut self)
    where
        T: for<'a> Op<'a> + for<'a> IRParse<'a> + IRPrint + Send + Sync + 'static,
    {
        let (name, dialect) = (<T as Op<'_>>::NAME, <T as Op<'_>>::DIALECT);
        assert_eq!(dialect, Self::NAMESPACE, "op {dialect}.{name} 不属于方言 {}", Self::NAMESPACE);
        let entry = OpEntry { ir: Box::new(T::default()), asm: None, mc: None };
        let table = self.ops_mut();
        match table.index.get(name) {
            Some(&i) => table.entries[i] = entry,
            None => {
                table.index.insert(name, table.entries.len());
                table.entries.push(entry);
            }
        }
    }

    /// 给已注册的 op `T` 加上汇编读写。
    ///
    /// # Panics
    ///
    /// `T` 尚未 [`register_op`](Self::register_op) 时。
    fn register_asm<T>(&mut self)
    where
        T: for<'a> Op<'a> + for<'a> AsmParse<'a> + AsmPrint + Send + Sync + 'static,
    {
        self.ops_mut().entry_mut(<T as Op<'_>>::NAME).asm = Some(Box::new(T::default()));
    }

    /// 给已注册的 op `T` 加上机器码读写。
    ///
    /// # Panics
    ///
    /// `T` 尚未 [`register_op`](Self::register_op) 时。
    fn register_mc<T>(&mut self)
    where
        T: for<'a> Op<'a> + for<'a> MCParse<'a> + MCPrint + Send + Sync + 'static,
    {
        self.ops_mut().entry_mut(<T as Op<'_>>::NAME).mc = Some(Box::new(T::default()));
    }

    /// 完整 op 名是否带本方言前缀；带则返回去掉前缀后的 op 名。
    fn strip_prefix(name: &str) -> Option<&str> {
        name.strip_prefix(Self::NAMESPACE)?.strip_prefix('.')
    }

    /// 按完整 op 名查找已注册的 op。
    fn lookup(&self, name: &str) -> Option<&dyn OpUNO> {
        self.ops().get(Self::strip_prefix(name)?)
    }
}

/// [`Dialects`] 中的一个 op：完整名字 + 各项实现
struct Kind {
    name: String,
    entry: OpEntry,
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

    /// 全部模式
    fn patterns(&self) -> impl Iterator<Item = (u64, u64, u32)> + '_ {
        self.nodes.iter().filter_map(|n| if let Node::Leaf(v) = n { Some(v) } else { None }).flatten().copied()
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

/// 一个方言的汇编 / 机器码查找表
#[derive(Debug, Default)]
struct Machine {
    mnemonics: HashMap<&'static str, SmallVec<[u32; 4]>>,
    decoder: Decoder,
    fixups: Option<Box<dyn Fixups>>,
    /// [`Dialect::mode`]
    mode: u32,
    /// [`Dialect::mc_prefixes`]
    prefixes: McPrefixes,
}

impl core::fmt::Debug for dyn Fixups {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Fixups")
    }
}

/// 解析与打印时可用的全部方言。
#[derive(Default)]
pub struct Dialects {
    kinds: Vec<Kind>,
    /// 各方言给出的别名规则（属性文字的开头，基础名）
    aliases: Vec<(&'static str, &'static str)>,
    by_name: HashMap<String, u32>,
    machines: HashMap<&'static str, Machine>,
}

impl core::fmt::Debug for Dialects {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list().entries(self.kinds.iter().map(|k| &k.name)).finish()
    }
}

impl Dialects {
    pub fn new() -> Self {
        Self::default()
    }

    /// 加入方言 `d`（取走它已注册的 op）。同名 op 以后加入的为准。
    pub fn add<D: Dialect>(&mut self, mut d: D) {
        self.aliases.extend_from_slice(D::aliases());
        let table = core::mem::take(d.ops_mut());
        let mut patterns = Vec::new();
        let fixups = d.fixups();
        let machine = self.machines.entry(D::NAMESPACE).or_default();
        if fixups.is_some() {
            machine.fixups = fixups;
        }
        machine.mode = d.mode();
        machine.prefixes = d.mc_prefixes();
        for entry in table.entries {
            let name = alloc::format!("{}.{}", D::NAMESPACE, entry.ir.name());
            let kind = self.kinds.len() as u32;
            if let Some(asm) = &entry.asm {
                for &m in asm.mnemonics() {
                    machine.mnemonics.entry(m).or_default().push(kind);
                }
            }
            if let Some(mc) = &entry.mc {
                patterns.extend(mc.patterns().iter().map(|&(mask, bits)| (mask, bits, kind)));
            }
            self.by_name.insert(name.clone(), kind);
            self.kinds.push(Kind { name, entry });
        }
        if !patterns.is_empty() {
            // 同一方言多次加入时连同旧的模式一起重建
            patterns.extend(machine.decoder.patterns());
            machine.decoder = Decoder::build(&patterns);
        }
    }

    /// 完整 op 名（`dialect.op`）的编号
    /// 各方言给出的别名规则（打印时照此取别名）
    pub fn aliases(&self) -> &[(&'static str, &'static str)] {
        &self.aliases
    }

    /// 把已登记的每个 op 的 trait 记进 `ctx` 的位图表（按 op 编号）：之后 `ctx.has_trait(op, Traits::X)` 可查
    pub fn declare_traits(&self, ctx: &mut Context) {
        for (k, kind) in self.kinds.iter().enumerate() {
            ctx.declare_op(k as u32, kind.entry.ir.traits());
        }
    }

    pub fn kind_of(&self, name: &str) -> Option<u32> {
        self.by_name.get(name).copied()
    }

    /// 编号 `kind` 的完整 op 名
    pub fn name_of(&self, kind: u32) -> &str {
        &self.kinds[kind as usize].name
    }

    /// 注册过的全部 op（按编号）：完整 op 名与它的表项（槽位表、字节码编号等经它取）
    pub fn ops(&self) -> impl Iterator<Item = (&str, &dyn OpUNO)> + '_ {
        self.kinds.iter().map(|k| (&*k.name, &*k.entry.ir))
    }

    /// 编号 `kind` 的 op（解析时已知编号，免得再按名字查一遍）
    pub(crate) fn op(&self, kind: u32) -> Option<&dyn OpUNO> {
        self.kinds.get(kind as usize).map(|k| &*k.entry.ir)
    }

    /// 按完整 op 名查找
    pub fn lookup(&self, name: &str) -> Option<&dyn OpUNO> {
        self.kind_of(name).map(|k| &*self.kinds[k as usize].entry.ir)
    }

    /// `op` 的编号：优先用它记下的编号（名字核对一致才用），否则按名字查
    pub fn kind_of_op(&self, op: &Operation<'_>) -> Option<u32> {
        match op.kind() {
            Some(k) if self.kinds.get(k as usize).is_some_and(|e| e.name == **op.name()) => Some(k),
            _ => self.kind_of(op.name()),
        }
    }

    /// `op` 的 IR 读写实现
    pub fn entry(&self, op: &Operation<'_>) -> Option<&dyn OpUNO> {
        self.kind_of_op(op).map(|k| &*self.kinds[k as usize].entry.ir)
    }

    /// 编号 `kind` 的汇编读写实现
    pub fn asm(&self, kind: u32) -> Option<&dyn AsmUNO> {
        self.kinds.get(kind as usize)?.entry.asm.as_deref()
    }

    /// 编号 `kind` 的机器码读写实现
    pub fn mc(&self, kind: u32) -> Option<&dyn McUNO> {
        self.kinds.get(kind as usize)?.entry.mc.as_deref()
    }

    /// 方言 `ns` 的 fixup 回填
    pub fn fixups(&self, ns: &str) -> Option<&dyn Fixups> {
        self.machines.get(ns)?.fixups.as_deref()
    }

    /// 完整名为 `name` 的 op 已注册（扩展是否启用就看它的 op 有没有注册）
    pub fn has_op(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// 方言 `ns` 的机器模式（[`Dialect::mode`]；没有这个方言为 0）
    pub fn mode(&self, ns: &str) -> u32 {
        self.machines.get(ns).map_or(0, |t| t.mode)
    }

    /// 各机器方言的模式（不是 0 的）
    pub(crate) fn modes(&self) -> impl Iterator<Item = (&'static str, u32)> + '_ {
        self.machines.iter().filter(|(_, m)| m.mode != 0).map(|(ns, m)| (*ns, m.mode))
    }

    /// 方言 `ns` 中助记符 `m` 的候选 op（注册次序）
    pub fn by_mnemonic(&self, ns: &str, m: &str) -> &[u32] {
        self.machines.get(ns).and_then(|t| t.mnemonics.get(m)).map_or(&[], |v| v.as_slice())
    }

    /// 方言 `ns` 中与机器码字 `word`（开头至多 8 字节的小端值）匹配的 op，按优先次序
    /// 方言 `ns` 查判定表用的字（去掉可跳过的前缀，见 [`Dialect::mc_prefixes`]）
    pub(crate) fn mc_word(&self, ns: &str, b: &[u8]) -> u64 {
        self.machines.get(ns).map_or(0, |t| t.prefixes.word(b))
    }

    pub fn by_word(&self, ns: &str, word: u64) -> impl Iterator<Item = u32> + '_ {
        self.machines.get(ns).into_iter().flat_map(move |t| t.decoder.candidates(word))
    }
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
        assert_eq!(d.patterns().count(), pats.len());
        assert_eq!(Decoder::default().candidates(0).count(), 0);
    }
}
