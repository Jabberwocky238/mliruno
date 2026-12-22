//! 机器码输出与 fixup（SPEC 6.9）：op 编码时不知道任何地址，地址字段先填 0，登记一条 [`Fixup`]；
//! 整段编码（[`print_mc`](crate::print_mc)）排好布局后，目标是块的 fixup 由方言的 [`Fixups`] 回填，
//! 目标是符号的留在 [`McOut`] 里交给 mlirtarget 成为重定位。目标是某条 op（[`Target::Op`]，如 RISC-V
//! `%pcrel_lo` 指向配对的 `auipc`）的，整段编码后换成那条指令在输出里的偏移（[`Target::Here`]），也交给 mlirtarget。

use alloc::sync::Arc;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId};

use crate::sdm_table::SdmTable;
use crate::PrintError;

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
    /// 不知道方言集合：[`McOut::has_op`] 一律为 `false`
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

    /// 完整名为 `name` 的 op 已注册（扩展是否启用就看它的 op 有没有注册）
    pub fn has_op(&self, name: &str) -> bool {
        self.dialects.is_some_and(|d| d.has_op(name))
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
}
