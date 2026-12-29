//! 行为"全局数据"：模块里定义全局变量 / 常量的 op（`memref.global` 等）在目标文件里成为什么。
//!
//! 和 mlirpass 的行为一样：按具体 op 实现 Rust trait [`GlobalData`]，注册表 [`DataTable`] 由用到它的
//! [`ObjectBuilder`](crate::ObjectBuilder) 保存，外部可以再登记自己方言的 op。

mod encode;
mod llvm;
mod memref;
#[cfg(test)]
mod test_data;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Op, OpId, StaticSingleAssignment};
use mlirformat::{Entry, Linkage, Table, Typed};

use crate::{Layout, TargetError};

pub(crate) use encode::{elem_size, encode_dense, push_bits};
pub(crate) use llvm::symbol_of;

/// 全局数据的初值
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Init {
    /// 只有声明，定义在别处：未定义符号
    External,
    /// 全零，`size` 字节（可写的放 `.bss`）
    Zero(u64),
    /// 这些字节；`relocs` 是其中要由链接器填的地址
    Bytes { bytes: Vec<u8>, relocs: Vec<DataReloc> },
}

impl Init {
    /// 没有地址的初值：可写的全零为 [`Init::Zero`]
    fn of_bytes(bytes: Vec<u8>, constant: bool) -> Self {
        if !constant && bytes.iter().all(|&b| b == 0) { Init::Zero(bytes.len() as u64) } else { Init::Bytes { bytes, relocs: Vec::new() } }
    }
}

/// 数据里的一处地址：`offset` 处放符号 `symbol` 的地址加 `addend`，宽度为 [`Layout::ptr_bytes`]；
/// `pcrel32` 时放的是 32 位的 `symbol + addend − 这一处的地址`（相对偏移表的一格，链接时算定，不留动态重定位）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataReloc {
    pub(crate) offset: u64,
    pub(crate) symbol: String,
    pub(crate) addend: i64,
    pub(crate) pcrel32: bool,
}

impl DataReloc {
    /// 数据里偏移 `offset` 处放符号 `symbol` 的地址加 `addend`（指针大小）。外部 crate 建 [`Init::Bytes`] 时用
    pub fn new(offset: u64, symbol: impl Into<String>, addend: i64) -> Self {
        Self { offset, symbol: symbol.into(), addend, pcrel32: false }
    }

    /// 数据里偏移 `offset` 处放 32 位的 `symbol + addend − 这一处的地址`
    pub fn pcrel32(offset: u64, symbol: impl Into<String>, addend: i64) -> Self {
        Self { offset, symbol: symbol.into(), addend, pcrel32: true }
    }
}

/// 一个全局变量 / 常量
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Global {
    pub(crate) name: String,
    /// 链接属性：决定符号绑定（[`Binding::of`]），可合并的（linkonce / weak）单独成节并放进 COMDAT 节组
    pub(crate) linkage: Linkage,
    pub(crate) init: Init,
    /// 对齐（字节）
    pub(crate) align: u64,
    /// 只读：放 `.rodata`
    pub(crate) read_only: bool,
    /// 指定的节名；`None` 按种类放 `.data` / `.rodata` / `.bss`
    pub(crate) section: Option<String>,
    /// 线程局部：放 `.tdata` / `.tbss`，符号为 `STT_TLS`
    pub(crate) thread_local: bool,
}

impl Global {
    /// 名为 `name`、链接属性 `linkage`、初值 `init`、对齐 `align`（字节）的全局数据：可写、按种类放 `.data` / `.bss`、
    /// 不是线程局部（其余用 [`Global::read_only`] / [`Global::section`] / [`Global::thread_local`] 改）。外部 crate 实现
    /// [`GlobalData`] 时经它建
    pub fn new(name: impl Into<String>, linkage: Linkage, init: Init, align: u64) -> Self {
        Self { name: name.into(), linkage, init, align, read_only: false, section: None, thread_local: false }
    }

    /// 只读：放 `.rodata`
    pub fn read_only(mut self, on: bool) -> Self {
        self.read_only = on;
        self
    }

    /// 指定的节名；`None` 按种类放 `.data` / `.rodata` / `.bss`
    pub fn section(mut self, name: Option<String>) -> Self {
        self.section = name;
        self
    }

    /// 线程局部：放 `.tdata` / `.tbss`，符号为 `STT_TLS`
    pub fn thread_local(mut self, on: bool) -> Self {
        self.thread_local = on;
        self
    }
}

/// 行为"全局数据"：按具体 op 实现
pub trait GlobalData: Op {
    /// `self`（位于 `op`）定义的全局数据
    fn global(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, layout: &Layout) -> Result<Global, TargetError>;
}

/// 表里的一项：知道具体类型 `T`，取出结构体后调 `T::global`
trait Handler: Send + Sync {
    /// `op` 不是登记时的类型时返回 `None`
    fn global(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, layout: &Layout) -> Option<Result<Global, TargetError>>;
}

impl<T: GlobalData> Handler for Typed<T> {
    fn global(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, layout: &Layout) -> Option<Result<Global, TargetError>> {
        Some(ssa.op(op).get::<T>()?.global(ssa, op, layout))
    }
}

impl<T: GlobalData + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// "全局数据"的注册表：完整 op 名 → 实现
#[derive(Default)]
pub struct DataTable {
    by_name: Table<dyn Handler>,
}

impl DataTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        t.add::<mlirformat::dialects::memref::GlobalOp>();
        t.add::<mlirformat::dialects::llvm::GlobalOp>();
        t
    }

    /// 登记 `T`（同名的旧登记被替换）
    pub fn add<T: GlobalData + 'static>(&mut self) -> &mut Self {
        self.by_name.add::<T>();
        self
    }

    /// `op` 定义的全局数据；不是登记过的 op 时返回 `None`
    pub fn global(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, layout: &Layout) -> Option<Result<Global, TargetError>> {
        self.by_name.handler(ssa, op)?.global(ssa, op, layout)
    }
}
