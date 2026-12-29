//! 机器码 / 字节码模式：[`MCParse`] / [`MCPrint`]，非寄存器字段 [`McBits`]，以及读机器码用的游标 [`McCursor`]。
//!
//! 寄存器状态与 [`AsmCursor`](crate::AsmCursor) 相同：读寄存器取当前值（没有则作为块参数引入），
//! op 建好后它的结果成为所写寄存器的当前值。
//!
//! 机器码输出与 fixup（SPEC 6.9）：op 编码时不知道任何地址，地址字段先填 0，登记一条 [`Fixup`]；
//! 整段编码（[`print_mc`](crate::print_mc)）排好布局后，目标是块的 fixup 由方言的 [`Fixups`] 回填，
//! 目标是符号的留在 [`McOut`] 里交给 mlirtarget 成为重定位。目标是某条 op（[`Target::Op`]，如 RISC-V
//! `%pcrel_lo` 指向配对的 `auipc`）的，整段编码后换成那条指令在输出里的偏移（[`Target::Here`]），也交给 mlirtarget。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use mlircontext::{At, BlockId, Context, Op, OpId, RegionId, StaticSingleAssignment, Traits};

use crate::machine::{Flow, SdmTable};
use crate::{Dialects, ParseError, PrintError, Reg};

/// 机器码 / 字节码模式的解析：从游标读出一条指令。
///
/// 不是本 op 的编码时返回错误且不前进；调用方再试别的 op。
pub trait MCParse<'a> {
    /// 匹配模式 `(掩码, 固定位)`：对开头至多 8 字节按小端读成的 `u64`。整段读入时按它分桶查出候选，再逐个试
    const MATCH: &'static [(u64, u64)];
    /// 不定长编码（x86）的编码串：判定模式、助记符在它解析出的编码表里（第一次用到时解析，读写时设到游标 / 打印器上）；
    /// 定长编码的为 `None`
    const VARLEN: Option<crate::SdmSrc> = None;

    fn mc_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 机器码 / 字节码模式的打印：一条指令的字节写进 `out`。可做成 `dyn`。
///
/// 块 / 符号地址一律经 [`McOut::fixup`] 登记、字段先填 0（SPEC 6.9）；不跳转时落到的块用 [`McOut::falls_to`] 声明。
/// 寄存器未分配、立即数越界等编不出来的情况返回 [`PrintError`]。
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError>;
}

/// 机器码 / 字节码模式的聚合 trait：同时实现 [`MCParse`] 与 [`MCPrint`] 的任意类型。
pub trait MC<'a>: MCParse<'a> + MCPrint {}

impl<'a, T: MCParse<'a> + MCPrint> MC<'a> for T {}

/// 机器码里的一个非寄存器字段。
pub trait McBits: Sized {
    /// 解码时从最高覆盖位符号扩展；编码时按有符号检查范围
    const SIGNED: bool;

    /// 要编进去的数；`None`：是符号，位填 0、经 [`McBits::target`] 登记 fixup
    fn to_bits(&self) -> Option<i64>;

    /// 解码出的数还原成字段；不合法的值（保留编码）为 `None`
    fn from_bits(v: i64) -> Option<Self>;

    /// 符号目标与加数（[`McBits::to_bits`] 为 `None` 时）
    fn target(&self) -> Option<(Target, i64)> {
        None
    }

    /// 同 [`McBits::SIGNED`]（给只有值、写不出类型的地方用）
    fn signed(&self) -> bool {
        Self::SIGNED
    }

    /// 解码：覆盖到位 `hi` 的原始位 `raw` 还原成字段
    fn from_raw(raw: u64, hi: u32) -> Option<Self> {
        Self::from_bits(if Self::SIGNED { sext(raw, hi) } else { raw as i64 })
    }
}

impl McBits for bool {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(i64::from(*self))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Some(v != 0)
    }
}

/// `raw` 在位 `hi` 处符号扩展
fn sext(raw: u64, hi: u32) -> i64 {
    let shift = 63 - hi;
    ((raw << shift) as i64) >> shift
}

/// 跳转目标怎么变成块
#[derive(Debug)]
enum Targets {
    /// 单条指令读入：每个不同的目标偏移建一个空块
    Alone(BTreeMap<i64, BlockId>),
    /// 整段读入第一遍：只记下目标偏移，返回当前块
    Scan(Vec<usize>),
    /// 整段读入第二遍：块边界已定
    Placed(BTreeMap<usize, BlockId>),
}

/// 读机器码的游标：字节位置 + 寄存器 / 控制流状态。
#[derive(Debug)]
pub struct McCursor<'s> {
    src: &'s [u8],
    pos: usize,
    /// 本条指令的开头
    insn: usize,
    flow: Flow,
    targets: Targets,
    /// 方言的机器模式（[`Dialect::mode`](crate::Dialect::mode)）
    mode: u32,
    /// 当前 op 的 x86 编码表（[`Dialects`](crate::Dialects) 分派时设上）
    sdm: Option<Arc<SdmTable>>,
}

crate::machine::flow_cursor!(McCursor);

impl<'s> McCursor<'s> {
    /// 读 `src` 里的单条指令，落在块 `block`
    pub fn new(src: &'s [u8], block: BlockId) -> Self {
        Self { src, pos: 0, insn: 0, flow: Flow::new(block, None), targets: Targets::Alone(BTreeMap::new()), mode: 0, sdm: None }
    }

    /// 同 [`new`](Self::new)，按机器模式 `mode` 读
    pub fn with_mode(src: &'s [u8], block: BlockId, mode: u32) -> Self {
        Self { mode, ..Self::new(src, block) }
    }

    /// 读到末尾了
    pub fn done(&self) -> bool {
        self.pos >= self.src.len()
    }

    /// 回到 `pos`（换一个 op 再试时用），并丢弃本条指令已登记的写寄存器
    pub fn reset(&mut self, pos: usize) {
        self.pos = pos;
        self.insn = pos;
        self.flow.begin();
    }

    /// 看一眼当前位置开头至多 8 字节的小端值（不足补 0，不前进）
    pub fn peek_u64_le(&self) -> u64 {
        let rest = &self.src[self.pos.min(self.src.len())..];
        let mut b = [0u8; 8];
        let n = rest.len().min(8);
        b[..n].copy_from_slice(&rest[..n]);
        u64::from_le_bytes(b)
    }

    /// 看一眼当前位置的小端 32 位字（不前进）
    pub fn peek_u32_le(&self) -> Option<u32> {
        let b = self.src.get(self.pos..self.pos + 4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// 看一眼当前位置起的全部剩余字节（不前进；x86 这类变长指令用）
    pub fn peek_bytes(&self) -> &'s [u8] {
        &self.src[self.pos.min(self.src.len())..]
    }

    /// 前进 `n` 字节
    pub fn advance(&mut self, n: usize) {
        self.pos += n;
    }

    /// 跳转目标：相对本条指令开头 `pc_rel` 字节处的块（落空目标就是 `+指令长度`）
    pub fn target(&mut self, ssa: &mut StaticSingleAssignment<'_>, pc_rel: i64) -> Result<BlockId, ParseError> {
        let at = self.insn as i64 + pc_rel;
        match &mut self.targets {
            Targets::Alone(m) => Ok(*m.entry(at).or_insert_with(|| ssa.create_block())),
            _ if at < 0 || at as usize > self.src.len() => self.err(format!("跳转目标 {pc_rel:+} 超出解码范围")),
            Targets::Scan(v) => {
                v.push(at as usize);
                Ok(self.flow.block())
            }
            Targets::Placed(m) => match m.get(&(at as usize)) {
                Some(&b) => Ok(b),
                None => self.err(format!("跳转目标 {pc_rel:+} 不在指令边界上")),
            },
        }
    }

    /// 开头 `n` 字节（2 或 4）按小端读成的字；不足为 `None`
    pub fn word_le(&self, n: usize) -> Option<u64> {
        let b = self.peek_bytes();
        (b.len() >= n).then(|| b[..n].iter().rev().fold(0u64, |w, &x| w << 8 | u64::from(x)))
    }

    /// 解码出的编号 `n` 装进寄存器 `r`
    pub fn reg<R: Reg>(&self, r: R, n: u64) -> Result<R, ParseError> {
        u32::try_from(n).ok().and_then(|n| r.with_num(n)).map_or_else(|| self.err(format!("寄存器编号 {n} 无效")), Ok)
    }

    /// 跳转目标：原始位 `raw` 在位 `hi` 处符号扩展得到相对本条指令的字节位移
    pub fn target_raw(&mut self, ssa: &mut StaticSingleAssignment<'_>, raw: u64, hi: u32) -> Result<mlircontext::BlockId, ParseError> {
        self.target(ssa, sext(raw, hi))
    }
}

/// 解码一条指令并建进当前块：按判定表查出候选 op，逐个试，第一个读得通的为准
fn decode_one(dialects: &Dialects, ns: &str, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<OpId, ParseError> {
    let start = p.pos();
    let word = dialects.mc_word(ns, p.peek_bytes());
    let mut last = None;
    for kind in dialects.by_word(ns, word) {
        p.reset(start);
        let mc = dialects.mc(kind).expect("判定表只收有机器码读写的 op");
        p.set_sdm(dialects.sdm(kind));
        match (mc.parse)(ctx, ssa, p) {
            Ok(mut state) => {
                dialects.stamp_as(ssa.cfg().interners(), &mut state, Some(kind));
                let op = ssa.create(state);
                ssa.op_mut(op).insert(At::End(p.flow.block()));
                p.commit(ssa, op);
                return Ok(op);
            }
            Err(e) => last = Some(e),
        }
    }
    p.reset(start);
    Err(last.unwrap_or_else(|| ParseError::new(start, format!("方言 {ns} 没有匹配 {word:#010x} 的指令"))))
}

fn is_terminator(dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    dialects.entry(ssa.cfg().interners(), ssa.op(op).data()).is_some_and(|e| e.traits.contains(&Traits::IS_TERMINATOR))
}

impl Dialects {
    /// 读方言 `ns` 的一段机器码，建进 region `region`（没有块时先建入口块；SPEC 6.9）。
    ///
    /// 读两遍：第一遍解码进临时 IR，记下各指令的位置与跳转目标，在目标处和终结指令之后切块；
    /// 第二遍正式解码。块内先用后定义的寄存器成为块参数，读完后沿各条边传播并填进 successor operand。
    pub fn parse_mc(&self, ns: &str, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, region: RegionId, src: &[u8]) -> Result<Vec<OpId>, ParseError> {
        // 第一遍
        let mut scratch = ssa.cfg().fork();
        let mut scratch = StaticSingleAssignment::new(&mut scratch);
        let sr = scratch.create_region();
        let sb = scratch.region_mut(sr).add_block();
        let mode = self.mode(ns);
        let mut p = McCursor { src, pos: 0, insn: 0, flow: Flow::new(sb, None), targets: Targets::Scan(Vec::new()), mode, sdm: None };
        let mut starts = BTreeSet::new();
        let mut cuts = BTreeSet::new();
        while !p.done() {
            starts.insert(p.pos());
            let op = decode_one(self, ns, ctx, &mut scratch, &mut p)?;
            if is_terminator(self, &scratch, op) && !p.done() {
                cuts.insert(p.pos());
            }
        }
        starts.insert(src.len());
        let Targets::Scan(targets) = p.targets else { unreachable!() };
        cuts.extend(targets);
        cuts.remove(&0);
        if let Some(&bad) = cuts.iter().find(|c| !starts.contains(c)) {
            return Err(ParseError::new(bad, "跳转目标不在指令边界上"));
        }
        // 第二遍
        let entry = match ssa.region(region).blocks().first() {
            Some(&b) => b,
            None => ssa.region_mut(region).add_block(),
        };
        let mut blocks: BTreeMap<usize, BlockId> = cuts.iter().map(|&c| (c, ssa.create_block())).collect();
        blocks.insert(0, entry);
        let mut p = McCursor { src, pos: 0, insn: 0, flow: Flow::new(entry, Some(region)), targets: Targets::Placed(blocks.clone()), mode, sdm: None };
        let mut ops = Vec::new();
        while !p.done() {
            let start = p.pos();
            if start != 0
                && let Some(&b) = blocks.get(&start)
            {
                p.flow.enter(ssa, self, ns, b).map_err(|e| ParseError::new(start, e))?;
            }
            ops.push(decode_one(self, ns, ctx, ssa, &mut p)?);
        }
        // 跳到末尾的目标：末尾一个空块
        if let Some(&b) = blocks.get(&src.len())
            && !src.is_empty()
        {
            p.flow.enter(ssa, self, ns, b).map_err(|e| ParseError::new(src.len(), e))?;
        }
        p.flow.finish(ssa, src.len())?;
        Ok(ops)
    }
}

impl Dialects {
    /// region `region` 编成机器码（SPEC 6.9）：各 op 依次编码，按长度定出块的地址，
    /// 目标是块的 fixup 由方言回填（越界报错），目标是符号的留在返回的 [`McOut`] 里，目标是 op 的换成它的偏移后留下。
    ///
    /// `loop_align` 大于 1 时最内层环的环头（布局上后面有块跳回它、跳回的那段里没有别的环头）先用方言的空操作
    /// （[`Dialect::mc_nop`]）填到 `loop_align` 字节的整数倍（相对段首；调用方让段首至少同样对齐），同 LLVM 的
    /// prefLoopAlignment。0 / 1 不填。`loop_max_pad` 大于 0 时要填的字节超过它就不填（同 LLVM MaxBytesForLoopAlignment）
    pub fn print_mc<'d>(&'d self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, region: RegionId, loop_align: usize, loop_max_pad: usize) -> Result<McOut<'d>, PrintError> {
        let blocks = ssa.region(region).blocks();
        let mut out = McOut::with_dialects(self);
        let mut addr = BTreeMap::new();
        let heads = if loop_align > 1 { inner_loop_heads(ssa, blocks) } else { Vec::new() };
        for (i, &b) in blocks.iter().enumerate() {
            if heads.get(i) == Some(&true)
                && let Some(op) = ssa.block(b).ops().next()
            {
                let nop = self.mc_nop(ssa.op(op).dialect());
                let need = (loop_align - out.len() % loop_align) % loop_align;
                if !nop.is_empty() && (loop_max_pad == 0 || need <= loop_max_pad) {
                    while out.len() % loop_align != 0 && out.len() % nop.len() == 0 {
                        out.bytes(nop);
                    }
                }
            }
            addr.insert(b, out.len());
            let mut falls = None;
            for op in ssa.block(b).ops() {
                let o = ssa.op(op).data();
                let kind = self.kind_of_op(ssa.cfg().interners(), o);
                let mc = kind.and_then(|k| self.mc(k)).ok_or_else(|| PrintError::new(format!("`{}` 没有机器码形式", ssa.op(op).name())))?;
                out.set_sdm(kind.and_then(|k| self.sdm(k)));
                out.begin(op);
                (mc.print)(o, ctx, ssa, &mut out)?;
                falls = out.end();
            }
            if let Some(f) = falls
                && blocks.get(i + 1) != Some(&f)
            {
                return Err(PrintError::new(format!("块 {i} 落空的目标不是布局上的下一块")));
            }
        }
        out.resolve(|f, insn| {
            let Target::Block(b) = f.target else { return Ok(false) };
            let &to = addr.get(&b).ok_or_else(|| PrintError::new("跳转目标不在本 region"))?;
            let op = ssa.op(f.op.expect("整段编码的 fixup 都有 op"));
            let fx = self.fixups(self.machine_of(op.dialect())).ok_or_else(|| PrintError::new(format!("方言 {} 没有 fixup 回填", op.dialect())))?;
            fx.apply(f, to as i64 + f.addend, insn).map_err(|e| PrintError::new(format!("`{}`：{e}", op.name())))?;
            Ok(true)
        })?;
        out.place_ops()?;
        Ok(out)
    }
}

/// 布局次序下各块是不是最内层环的环头：块 `j` 有布局上不在它前面的块 `i`（`i ≥ j`）跳回来，且 `j` 之后到最后一处
/// 回边之间没有别的环头
fn inner_loop_heads(ssa: &StaticSingleAssignment<'_>, blocks: &[mlircontext::BlockId]) -> Vec<bool> {
    let index: BTreeMap<mlircontext::BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    // 环头 → 最后一处回边所在块
    let mut latch: Vec<Option<usize>> = alloc::vec![None; blocks.len()];
    for (i, &b) in blocks.iter().enumerate() {
        let Some(t) = ssa.block(b).ops().last() else { continue };
        for s in ssa.op(t).successors() {
            if let Some(&j) = index.get(s)
                && j <= i
            {
                latch[j] = Some(latch[j].map_or(i, |l| l.max(i)));
            }
        }
    }
    (0..blocks.len()).map(|j| latch[j].is_some_and(|l| j > 0 && !(j + 1..=l).any(|k| latch[k].is_some()))).collect()
}

// ---- 机器码输出与 fixup ----

/// fixup 种类：由方言定义编号与含义，与输出格式（ELF / Mach-O / COFF）无关。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FixupKind(pub u16);

impl FixupKind {
    /// 数据里的 8 字节绝对地址（各架构共用，mlirtarget 出数据 / 指针表时用；方言的指令 fixup 编号都小于 `0xFF00`）
    pub const ABS64: Self = Self(0xFF01);
    /// 数据里的 4 字节绝对地址（各架构共用）
    pub const ABS32: Self = Self(0xFF02);
    /// 数据里的 4 字节 PC 相对地址，以字段本身为基准（各架构共用，`.eh_frame` 用）
    pub const PREL32: Self = Self(0xFF03);
}

/// fixup 指向的地址
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// 同一 region 里的块
    Block(BlockId),
    /// 符号（不带 `@`）
    Symbol(String),
    /// 同一 region 里某条 op 的开头（op 编码时登记）
    Op(OpId),
    /// 本段输出里的字节偏移（整段编码时由 [`Target::Op`] 换算而来；mlirtarget 在那里生成局部标签）
    Here(usize),
}

/// 一处待回填的地址字段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixup {
    /// 登记它的 op（单条编码时为 `None`）
    pub op: Option<OpId>,
    /// 所在指令在输出中的字节偏移
    pub insn: usize,
    /// 所在指令的字节数
    pub len: usize,
    /// 地址字段在指令内的字节偏移
    pub at: usize,
    pub kind: FixupKind,
    pub target: Target,
    pub addend: i64,
}

/// 方言的 fixup 回填：把目标地址写进一条指令的字节。PC 基准、移位、范围检查都由方言决定。
pub trait Fixups: Send + Sync {
    /// `target`、`f.insn` 都是相对整段输出开头的字节地址；`insn` 是这条指令的字节。越界返回错误。
    fn apply(&self, f: &Fixup, target: i64, insn: &mut [u8]) -> Result<(), PrintError>;
}

/// 机器码输出：字节 + fixup。op 的 [`MCPrint`](crate::MCPrint) 往里写一条指令。
#[derive(Debug, Default)]
pub struct McOut<'d> {
    bytes: Vec<u8>,
    fixups: Vec<Fixup>,
    /// 当前指令的开头与 op
    insn: usize,
    op: Option<OpId>,
    /// 当前指令声明的落空目标
    falls_to: Option<BlockId>,
    /// 编码所用的方言集合：op 据此查别的 op 是否注册（如 riscv 的压缩形式）
    dialects: Option<&'d crate::Dialects>,
    /// 当前 op 的 x86 编码表（[`Dialects`](crate::Dialects) 分派时设上）
    sdm: Option<Arc<SdmTable>>,
    /// 各 op 的开头（整段编码时登记，换算 [`Target::Op`] 用）
    starts: Vec<(OpId, usize)>,
}

impl<'d> McOut<'d> {
    /// 不知道方言集合：[`McOut::has`] 一律为 `false`
    pub fn new() -> Self {
        Self::default()
    }

    /// 按方言集合 `ds` 编码
    pub fn with_dialects(ds: &'d crate::Dialects) -> Self {
        Self { dialects: Some(ds), ..Self::default() }
    }

    /// 当前 op 的 x86 编码表
    #[cfg(feature = "dialect-x86")]
    pub(crate) fn sdm(&self) -> Option<Arc<SdmTable>> {
        self.sdm.clone()
    }

    /// 设当前 op 的 x86 编码表（分派时；单测取注册的表设上）
    pub(crate) fn set_sdm(&mut self, t: Option<Arc<SdmTable>>) {
        self.sdm = t;
    }

    /// 方言 `ns` 的机器模式（[`Dialect::mode`](crate::Dialect::mode)；不知道方言集合时为 0）
    pub fn mode(&self, ns: &str) -> u32 {
        self.dialects.map_or(0, |d| d.mode(ns))
    }

    /// op 类型 `T` 已注册（扩展是否启用就看它的 op 有没有注册）
    pub fn has<T: Op>(&self) -> bool {
        self.dialects.is_some_and(|d| d.has::<T>())
    }

    /// 写字节
    pub fn bytes(&mut self, b: &[u8]) {
        self.bytes.extend_from_slice(b);
    }

    /// 写一个小端 32 位字
    pub fn u32_le(&mut self, w: u32) {
        self.bytes(&w.to_le_bytes());
    }

    /// 写一个小端 16 位字
    pub fn u16_le(&mut self, w: u16) {
        self.bytes(&w.to_le_bytes());
    }

    /// 当前指令在 `at`（指令内字节偏移）处有一个地址字段，指向 `target + addend`
    pub fn fixup(&mut self, at: usize, kind: FixupKind, target: Target, addend: i64) {
        self.fixups.push(Fixup { op: self.op, insn: self.insn, len: 0, at, kind, target, addend });
    }

    /// 当前指令执行完不跳转时落到块 `b`：整段编码时检查 `b` 是布局上的下一块
    pub fn falls_to(&mut self, b: BlockId) {
        self.falls_to = Some(b);
    }

    /// 已写出的字节
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// 还没回填的 fixup（整段编码后只剩目标是符号的）
    pub fn fixups(&self) -> &[Fixup] {
        &self.fixups
    }

    /// 各 op 的开头偏移（整段编码时登记，按编码次序；0 字节的伪 op 也在内）
    pub fn op_offsets(&self) -> &[(OpId, usize)] {
        &self.starts
    }

    pub fn into_parts(self) -> (Vec<u8>, Vec<Fixup>) {
        (self.bytes, self.fixups)
    }

    /// 开始编一条指令（op `op`）
    pub(crate) fn begin(&mut self, op: OpId) {
        self.insn = self.bytes.len();
        self.op = Some(op);
        self.starts.push((op, self.insn));
        self.falls_to = None;
    }

    /// 一条指令编完：补上本条 fixup 的指令长度，交回它声明的落空目标
    pub(crate) fn end(&mut self) -> Option<BlockId> {
        let len = self.bytes.len() - self.insn;
        for f in self.fixups.iter_mut().rev().take_while(|f| f.insn == self.insn && f.op == self.op) {
            f.len = len;
        }
        self.falls_to.take()
    }

    /// 回填目标是块的 fixup（`addr` 给出块的地址），其余留下
    pub(crate) fn resolve(&mut self, mut apply: impl FnMut(&Fixup, &mut [u8]) -> Result<bool, PrintError>) -> Result<(), PrintError> {
        let fixups = core::mem::take(&mut self.fixups);
        for f in fixups {
            let insn = &mut self.bytes[f.insn..f.insn + f.len];
            if !apply(&f, insn)? {
                self.fixups.push(f);
            }
        }
        Ok(())
    }

    /// 把目标是 op 的 fixup 换成那条 op 的输出偏移；op 不在本段时报错
    pub(crate) fn place_ops(&mut self) -> Result<(), PrintError> {
        if !self.fixups.iter().any(|f| matches!(f.target, Target::Op(_))) {
            return Ok(());
        }
        let starts: alloc::collections::BTreeMap<OpId, usize> = self.starts.iter().copied().collect();
        for f in &mut self.fixups {
            if let Target::Op(op) = f.target {
                let &at = starts.get(&op).ok_or_else(|| PrintError::new("fixup 指向的 op 不在本段"))?;
                f.target = Target::Here(at);
            }
        }
        Ok(())
    }

    pub(crate) fn len(&self) -> usize {
        self.bytes.len()
    }

    /// 字段 `field` 的值 `v` 编进覆盖位 `lo..=hi`：低于 `lo` 的位须为 0，按有无符号检查范围；返回补码（只取 `lo..=hi` 用）
    pub fn field(&self, v: i64, lo: u32, hi: u32, signed: bool, op: &str, field: &str) -> Result<u64, PrintError> {
        let ok = if signed {
            let lim = 1i128 << hi;
            (-lim..lim).contains(&i128::from(v))
        } else {
            v >= 0 && (v as u128) < 1u128 << (hi + 1)
        };
        if !ok || v & ((1i64 << lo) - 1) != 0 {
            return Err(PrintError::new(format!("{op}: `{field}` = {v} 放不进位 [{hi}:{lo}]")));
        }
        Ok(v as u64)
    }
}
