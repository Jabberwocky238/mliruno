//! 机器码 / 字节码模式：[`MCParse`] / [`MCPrint`]，以及读机器码用的游标 [`McCursor`]。
//!
//! 寄存器状态与 [`AsmCursor`](crate::AsmCursor) 相同：读寄存器取当前值（没有则作为块参数引入），
//! op 建好后它的结果成为所写寄存器的当前值。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, RegionId, Traits, Type, ValueId};

use crate::sdm_table::SdmTable;
use crate::fixup::{McOut, Target};
use crate::flow::Flow;
use crate::{At, Dialects, ParseError, PrintError, SsaCfg};

/// 机器码 / 字节码模式的解析：从游标读出一条指令。
///
/// 不是本 op 的编码时返回错误且不前进；调用方再试别的 op。
pub trait MCParse<'a> {
    /// 匹配模式 `(掩码, 固定位)`：对开头至多 8 字节按小端读成的 `u64`。整段读入时按它分桶查出候选，再逐个试
    const MATCH: &'static [(u64, u64)];
    /// 不定长编码（x86）的编码串：判定模式、助记符在它解析出的编码表里（第一次用到时解析，读写时设到游标 / 打印器上）；
    /// 定长编码的为 `None`
    const VARLEN: Option<crate::SdmSrc> = None;

    fn mc_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 机器码 / 字节码模式的打印：一条指令的字节写进 `out`。可做成 `dyn`。
///
/// 块 / 符号地址一律经 [`McOut::fixup`] 登记、字段先填 0（SPEC 6.9）；不跳转时落到的块用 [`McOut::falls_to`] 声明。
/// 寄存器未分配、立即数越界等编不出来的情况返回 [`PrintError`]。
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError>;
}

/// 机器码 / 字节码模式的聚合 trait：同时实现 [`MCParse`] 与 [`MCPrint`] 的任意类型。
pub trait MC<'a>: MCParse<'a> + MCPrint {}

impl<'a, T: MCParse<'a> + MCPrint> MC<'a> for T {}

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

impl<'s> McCursor<'s> {
    /// 读 `src` 里的单条指令，落在块 `block`
    pub fn new(src: &'s [u8], block: BlockId) -> Self {
        Self { src, pos: 0, insn: 0, flow: Flow::new(block, None), targets: Targets::Alone(BTreeMap::new()), mode: 0, sdm: None }
    }

    /// 同 [`new`](Self::new)，按机器模式 `mode` 读
    pub fn with_mode(src: &'s [u8], block: BlockId, mode: u32) -> Self {
        Self { mode, ..Self::new(src, block) }
    }

    /// 方言的机器模式（[`Dialect::mode`](crate::Dialect::mode)）
    pub fn mode(&self) -> u32 {
        self.mode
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


    pub fn pos(&self) -> usize {
        self.pos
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

    pub fn err<T>(&self, msg: impl Into<String>) -> Result<T, ParseError> {
        Err(ParseError::new(self.pos, msg))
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

    /// 当前读到的块（op 要插进的块）：一条指令要附带建别的 op（如立即数伪 op）时插在这里，排在指令之前
    pub fn block(&self) -> BlockId {
        self.flow.block()
    }

    /// 读寄存器单元 `unit`（类型 `ty`）的当前值
    pub fn read_reg<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> ValueId {
        self.flow.read(ssa, unit, ty)
    }

    /// 本条指令的下一个结果写寄存器单元 `unit`（`None`：不写寄存器）
    pub fn def_reg(&mut self, unit: Option<u32>) {
        self.flow.def(unit);
    }

    /// op 建好后调用：登记它的结果为所写寄存器的当前值
    pub fn commit(&mut self, ssa: &SsaCfg<'_>, op: OpId) {
        self.flow.commit(ssa, op);
    }

    /// 跳转目标：相对本条指令开头 `pc_rel` 字节处的块（落空目标就是 `+指令长度`）
    pub fn target(&mut self, ssa: &mut SsaCfg<'_>, pc_rel: i64) -> Result<BlockId, ParseError> {
        let at = self.insn as i64 + pc_rel;
        match &mut self.targets {
            Targets::Alone(m) => Ok(*m.entry(at).or_insert_with(|| ssa.create_block())),
            _ if at < 0 || at as usize > self.src.len() => self.err(alloc::format!("跳转目标 {pc_rel:+} 超出解码范围")),
            Targets::Scan(v) => {
                v.push(at as usize);
                Ok(self.flow.block())
            }
            Targets::Placed(m) => match m.get(&(at as usize)) {
                Some(&b) => Ok(b),
                None => self.err(alloc::format!("跳转目标 {pc_rel:+} 不在指令边界上")),
            },
        }
    }
}

/// 解码一条指令并建进当前块：按判定表查出候选 op，逐个试，第一个读得通的为准
fn decode_one<'a>(dialects: &Dialects, ns: &str, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<OpId, ParseError> {
    let start = p.pos();
    let word = dialects.mc_word(ns, p.peek_bytes());
    let mut last = None;
    for kind in dialects.by_word(ns, word) {
        p.reset(start);
        let mc = dialects.mc(kind).expect("判定表只收有机器码读写的 op");
        p.set_sdm(dialects.sdm(kind));
        match (mc.parse)(ctx, ssa, p) {
            Ok(mut state) => {
                state.kind = Some(kind);
                let op = ssa.create(dialects.op(kind).expect("判定表里的编号已注册").full_name(), state);
                ssa.op_mut(op).insert(At::End(p.flow.block()));
                p.commit(ssa, op);
                return Ok(op);
            }
            Err(e) => last = Some(e),
        }
    }
    p.reset(start);
    Err(last.unwrap_or_else(|| ParseError::new(start, alloc::format!("方言 {ns} 没有匹配 {word:#010x} 的指令"))))
}

fn is_terminator(dialects: &Dialects, ssa: &SsaCfg<'_>, op: OpId) -> bool {
    dialects.entry(ssa.op(op).data()).is_some_and(|e| e.traits.contains(&Traits::IS_TERMINATOR))
}

impl Dialects {
    /// 读方言 `ns` 的一段机器码，建进 region `region`（没有块时先建入口块；SPEC 6.9）。
    ///
    /// 读两遍：第一遍解码进临时 IR，记下各指令的位置与跳转目标，在目标处和终结指令之后切块；
    /// 第二遍正式解码。块内先用后定义的寄存器成为块参数，读完后沿各条边传播并填进 successor operand。
    pub fn parse_mc<'a>(&self, ns: &str, ctx: &Context, ssa: &mut SsaCfg<'a>, region: RegionId, src: &[u8]) -> Result<Vec<OpId>, ParseError> {
        // 第一遍
        let mut scratch = ssa.fork();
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
    pub fn print_mc<'d>(&'d self, ctx: &Context, ssa: &SsaCfg<'_>, region: RegionId, loop_align: usize, loop_max_pad: usize) -> Result<McOut<'d>, PrintError> {
        let blocks = ssa.region(region).blocks();
        let mut out = McOut::with_dialects(self);
        let mut addr = BTreeMap::new();
        let heads = if loop_align > 1 { inner_loop_heads(ssa, blocks) } else { Vec::new() };
        for (i, &b) in blocks.iter().enumerate() {
            if heads.get(i) == Some(&true)
                && let Some(op) = ssa.block(b).ops().next()
            {
                let nop = self.mc_nop(ssa.op(op).data().dialect());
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
                let kind = self.kind_of_op(o);
                let mc = kind.and_then(|k| self.mc(k)).ok_or_else(|| PrintError::new(alloc::format!("`{}` 没有机器码形式", &**o.name())))?;
                out.set_sdm(kind.and_then(|k| self.sdm(k)));
                out.begin(op);
                (mc.print)(o, ctx, ssa, &mut out)?;
                falls = out.end();
            }
            if let Some(f) = falls
                && blocks.get(i + 1) != Some(&f)
            {
                return Err(PrintError::new(alloc::format!("块 {i} 落空的目标不是布局上的下一块")));
            }
        }
        out.resolve(|f, insn| {
            let Target::Block(b) = f.target else { return Ok(false) };
            let &to = addr.get(&b).ok_or_else(|| PrintError::new("跳转目标不在本 region"))?;
            let op = ssa.op(f.op.expect("整段编码的 fixup 都有 op")).data();
            let fx = self.fixups(self.machine_of(op.dialect())).ok_or_else(|| PrintError::new(alloc::format!("方言 {} 没有 fixup 回填", op.dialect())))?;
            fx.apply(f, to as i64 + f.addend, insn).map_err(|e| PrintError::new(alloc::format!("`{}`：{e}", &**op.name())))?;
            Ok(true)
        })?;
        out.place_ops()?;
        Ok(out)
    }
}

/// 布局次序下各块是不是最内层环的环头：块 `j` 有布局上不在它前面的块 `i`（`i ≥ j`）跳回来，且 `j` 之后到最后一处
/// 回边之间没有别的环头
fn inner_loop_heads(ssa: &SsaCfg<'_>, blocks: &[mlircontext::BlockId]) -> Vec<bool> {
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
