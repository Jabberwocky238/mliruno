//! 向量化时的插入点。

use mlircontext::{BlockId, OpId};
use mlircontext::{At, StaticSingleAssignment};

/// 插入点：某 op 之前，或块末尾
#[derive(Debug, Clone, Copy)]
pub(super) enum Cursor {
    Before(OpId),
    End(BlockId),
}

impl Cursor {
    pub(super) fn at(self) -> At {
        match self {
            Cursor::Before(o) => At::Before(o),
            Cursor::End(b) => At::End(b),
        }
    }

    pub(super) fn block(self, ssa: &StaticSingleAssignment<'_>) -> Option<BlockId> {
        match self {
            Cursor::Before(o) => ssa.op(o).parent_block(),
            Cursor::End(b) => Some(b),
        }
    }

    /// 块首
    pub(super) fn start(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Self {
        ssa.block(b).first_op().map_or(Cursor::End(b), Cursor::Before)
    }

    /// 紧跟 `o` 之后
    pub(super) fn after(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Self {
        match ssa.op(o).next() {
            Some(n) => Cursor::Before(n),
            None => Cursor::End(ssa.op(o).parent_block().expect("op 在块里")),
        }
    }
}
