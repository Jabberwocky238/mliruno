//! 输出类型的 trait

use functable::MultiThreadExecutor;

use crate::{TargetEmitter, TargetError};

/// 输出类型：把输入（构造时给）按自己的格式写进一个 [`TargetEmitter`]，不关心写到文件还是内存。可 `dyn`。
///
/// 只做容器（SPEC 8.1）：单条指令的编码交给 op 的 `MCPrint` / `AsmPrint`；`exec` 按函数并行，编好一块按顺序写一块。
pub trait Target {
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError>;
}
