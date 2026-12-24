//! 缓存里的名字表：函数的入口槽、数据对象、跳板、GOT 槽。只有普通数据，查符号的各线程共用一份只读引用

use alloc::string::String;
use alloc::vec::Vec;
use std::collections::HashMap;

use super::names::Names;
use super::{CodeId, CodeReloc};
use crate::LinkArch;

#[derive(Debug, Default)]
pub(super) struct Symbols {
    /// 函数名 → 入口槽的下标
    pub(super) functions: HashMap<String, u32>,
    /// 入口槽，每个函数一个
    pub(super) slots: Vec<Slot>,
    /// 数据对象：名字 →（地址，属于哪一块）
    pub(super) objects: HashMap<String, (u64, CodeId)>,
    /// 调宿主函数用的跳板：名字 → 桩地址
    pub(super) trampolines: HashMap<String, u64>,
    /// GOT 槽：名字 →（槽地址，槽里的值）
    pub(super) got: HashMap<String, (u64, u64)>,
}

/// 一个函数的入口槽
#[derive(Debug)]
pub(super) struct Slot {
    /// 入口桩的地址
    pub(super) stub: u64,
    /// 槽指向的那块（指向解析 / 编译桩或陷阱时为 `None`）
    pub(super) owner: Option<CodeId>,
}

/// 一条重定位要填的地址
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Found {
    /// 符号地址；还没找到为 `None`
    pub(super) symbol: Option<u64>,
    /// GOT 槽；不用、还没有或值过时了为 0
    pub(super) got_slot: u64,
    /// 是只在块内用的名字：别的块可以有同名的
    pub(super) local: bool,
}

impl Symbols {
    /// 函数 `name` 的入口桩
    pub(super) fn stub(&self, name: &str) -> Option<u64> {
        self.functions.get(name).map(|&i| self.slots[i as usize].stub)
    }

    /// 不改任何东西就能找到的：块内（`names`，块装在 `base`）→ 本次装入的数据对象（`batch`）→ 缓存里（函数取入口桩，
    /// 数据对象取地址）→ 已有的跳板与 GOT 槽。经 GOT 取本块的函数也得到入口桩：GOT 槽各块共用，不能指着某个版本
    pub(super) fn find(&self, arch: &impl LinkArch, names: &Names<'_>, base: u64, batch: &HashMap<&str, u64>, r: &CodeReloc) -> Found {
        let name = r.symbol.as_str();
        let uses_got = arch.uses_got(r.r_type);
        if let Some((off, local)) = names.get(name)
            && (local || !uses_got)
        {
            return Found { symbol: Some(base + off), got_slot: 0, local };
        }
        let symbol = batch
            .get(name)
            .copied()
            .or_else(|| self.stub(name))
            .or_else(|| self.objects.get(name).map(|&(a, _)| a))
            .or_else(|| if arch.is_call(r.r_type) { self.trampolines.get(name).copied() } else { None });
        let got_slot = match self.got.get(name) {
            Some(&(slot, value)) if uses_got && symbol == Some(value) => slot,
            _ => 0,
        };
        Found { symbol, got_slot, local: false }
    }
}
