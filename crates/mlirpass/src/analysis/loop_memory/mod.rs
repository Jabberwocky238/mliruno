//! 循环里的访存 [`LoopMemory`]：循环写了什么 [`LoopWrites`]，一个读能不能提到循环外。

use alloc::vec::Vec;

use mlircontext::{Context, OpId, Traits};
use mlircontext::StaticSingleAssignment;
use mlirformat::{Access, AccessKind, AccessResource, Dialects};

use super::{AliasResult, Cfg, FuncAlias, Loop};
use crate::layout::PtrWidth;

/// 判断读能不能提要用的
pub(crate) struct LoopMemory<'m, P> {
    pub(crate) ctx: &'m Context,
    pub(crate) fa: &'m FuncAlias<P>,
    pub(crate) dialects: &'m Dialects,
}

/// 循环里的写
pub(crate) struct LoopWrites {
    /// 声明了访存事实的写
    pub(crate) known: Vec<Access>,
    /// 有访存不明的 op
    pub(crate) unknown: bool,
    /// 有不指明地址的写（调用、屏障等改写任意内存的 op）
    pub(crate) blind: bool,
    /// 有 volatile / 原子的访存
    pub(crate) ordered: bool,
}

impl<P: PtrWidth> LoopMemory<'_, P> {
    pub(crate) fn writes(&self, ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, l: &Loop) -> LoopWrites {
        let mut w = LoopWrites { known: Vec::new(), unknown: false, blind: false, ordered: false };
        for &b in &l.body {
            for o in ssa.block(cfg.blocks[b]).ops() {
                for x in ssa.op(o).preorder() {
                    // 机器方言的普通跳转（条件 / 无条件 / 落空）只声明了终结符、没声明访存，但不读写内存；不算访存不明
                    // （尾调用等会调函数的终结符照旧算）
                    if plain_branch(self.ctx, ssa, x) {
                        continue;
                    }
                    match self.dialects.mem_access(self.ctx, ssa, x) {
                        Some(acc) => {
                            w.ordered |= acc.iter().any(|a| a.ordered);
                            w.blind |= acc.iter().any(|a| a.kind == AccessKind::Write && a.resource == AccessResource::Memory && a.addr.is_none());
                            // 易变状态的读写不碰内存；释放算写
                            w.known.extend(acc.into_iter().filter(|a| matches!(a.kind, AccessKind::Write | AccessKind::Free) && a.resource == AccessResource::Memory));
                        }
                        None => w.unknown = true,
                    }
                }
            }
        }
        w
    }

    /// 读 `o` 提到循环外后读到的值不变、提前读不会出错。`always`：`o` 每次进循环都一定执行（见 [`always_runs`]），
    /// 地址证不出一定能访问也能提——原本就要读，只是提前到前置块
    pub(crate) fn load_hoistable(&self, ssa: &StaticSingleAssignment<'_>, o: OpId, w: &LoopWrites, always: bool) -> bool {
        if w.ordered {
            return false;
        }
        let Some(acc) = self.dialects.mem_access(self.ctx, ssa, o) else { return false };
        let [a] = acc.as_slice() else { return false };
        if a.kind != AccessKind::Read || a.ordered || ssa.op(o).results().len() != 1 {
            return false;
        }
        let loc = self.fa.loc(ssa, a);
        if !(self.fa.dereferenceable(&loc) || always && !w.unknown) || (w.unknown && self.fa.unknown_clobbers(&loc)) {
            return false;
        }
        w.known.iter().all(|x| self.fa.alias(ssa, x, a) == AliasResult::No)
    }
}

/// 机器方言里不调用、不读写内存的跳转类终结符（`b` / `b.cond` / `cbz` / `cbnz` / `tbz` / `tbnz` / `fallthrough`，riscv
/// 的条件跳转 / `j` 同理）：终结符、没有 region、名字不是调用 / 返回 / 跳转表一类
fn plain_branch(ctx: &Context, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    let name = op.name();
    op.data().dialect(ctx) != "llvm"
        && ctx.has_trait(op.data(), Traits::IS_TERMINATOR)
        && op.regions().is_empty()
        && !["tail", "ret", "invoke", "call", "table", "svc", "brk", "ecall", "ebreak", "trap", "unreachable"].iter().any(|k| name.contains(k))
}
