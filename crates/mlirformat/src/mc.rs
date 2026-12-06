//! 机器码 / 字节码模式：[`MCParse`] / [`MCPrint`]，以及读机器码用的游标 [`McCursor`]。
//!
//! 寄存器状态与 [`AsmCursor`](crate::AsmCursor) 相同：读寄存器取当前值（没有则作为块参数引入），
//! op 建好后它的结果成为所写寄存器的当前值。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, Type, ValueId};

use crate::asm::Regs;
use crate::{At, Dialects, ParseError, PrintError, SsaCfg};

/// 机器码 / 字节码模式的解析：从游标读出一条指令。
///
/// 不是本 op 的编码时返回错误且不前进；调用方再试别的 op。
pub trait MCParse<'a> {
    /// 匹配模式 `(掩码, 固定位)`：对开头至多 8 字节按小端读成的 `u64`。整段读入时按它分桶查出候选，再逐个试
    const MATCH: &'static [(u64, u64)];

    fn mc_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 机器码 / 字节码模式的打印：一条指令的字节。可做成 `dyn`。
///
/// 寄存器未分配、立即数越界等编不出来的情况返回 [`PrintError`]。
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError>;
}

/// 机器码 / 字节码模式的聚合 trait：同时实现 [`MCParse`] 与 [`MCPrint`] 的任意类型。
pub trait MC<'a>: MCParse<'a> + MCPrint {}

impl<'a, T: MCParse<'a> + MCPrint> MC<'a> for T {}

/// 读机器码的游标：字节位置 + 寄存器状态。
#[derive(Debug)]
pub struct McCursor<'s> {
    src: &'s [u8],
    pos: usize,
    regs: Regs,
}

impl<'s> McCursor<'s> {
    /// 读 `src`，指令落在块 `block`
    pub fn new(src: &'s [u8], block: BlockId) -> Self {
        Self { src, pos: 0, regs: Regs::new(block) }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    /// 读到末尾了
    pub fn done(&self) -> bool {
        self.pos >= self.src.len()
    }

    /// 回到 `pos`，并丢弃本条指令已登记的写寄存器
    pub fn reset(&mut self, pos: usize) {
        self.pos = pos;
        self.regs.begin();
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

    /// 前进 `n` 字节
    pub fn advance(&mut self, n: usize) {
        self.pos += n;
    }

    /// 读寄存器单元 `unit`（类型 `ty`）的当前值
    pub fn read_reg<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> ValueId {
        self.regs.read(ssa, unit, ty)
    }

    /// 本条指令的下一个结果写寄存器单元 `unit`（`None`：不写寄存器）
    pub fn def_reg(&mut self, unit: Option<u32>) {
        self.regs.def(unit);
    }

    /// op 建好后调用：登记它的结果为所写寄存器的当前值
    pub fn commit(&mut self, ssa: &SsaCfg<'_>, op: OpId) {
        self.regs.commit(ssa, op);
    }
}

/// 读方言 `ns` 的一段机器码，逐条建进块 `block` 末尾；读到还没有值的寄存器作为 `block` 的参数引入。
///
/// 每条指令按判定表查出与当前字匹配的 op，逐个试，第一个读得通的为准。
pub fn parse_mc<'a>(dialects: &Dialects, ns: &str, ctx: &Context, ssa: &mut SsaCfg<'a>, block: BlockId, src: &[u8]) -> Result<Vec<OpId>, ParseError> {
    let mut p = McCursor::new(src, block);
    let mut ops = Vec::new();
    while !p.done() {
        let start = p.pos();
        let word = p.peek_u64_le();
        let mut last = None;
        let mut built = None;
        for kind in dialects.by_word(ns, word) {
            p.reset(start);
            let mc = dialects.mc(kind).expect("判定表只收有机器码读写的 op");
            match mc.parse(ctx, ssa, &mut p) {
                Ok(mut state) => {
                    state.kind = Some(kind);
                    built = Some(ssa.create(String::from(dialects.name_of(kind)), state));
                    break;
                }
                Err(e) => last = Some(e),
            }
        }
        let Some(op) = built else {
            p.reset(start);
            return Err(last.unwrap_or_else(|| ParseError::new(start, alloc::format!("方言 {ns} 没有匹配 {word:#010x} 的指令"))));
        };
        ssa.insert(op, At::End(block));
        p.commit(ssa, op);
        ops.push(op);
    }
    Ok(ops)
}

/// 块 `block` 打印成机器码；op 按注册编号直接取实现。
pub fn print_mc(dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, block: BlockId) -> Result<Vec<u8>, PrintError> {
    let mut out = Vec::new();
    for op in ssa.block_ops(block) {
        let o = ssa.op(op);
        let mc = dialects
            .kind_of_op(o)
            .and_then(|k| dialects.mc(k))
            .ok_or_else(|| PrintError::new(alloc::format!("`{}` 没有机器码形式", &**o.name())))?;
        out.extend_from_slice(&mc.print(o, ctx, ssa)?);
    }
    Ok(out)
}
