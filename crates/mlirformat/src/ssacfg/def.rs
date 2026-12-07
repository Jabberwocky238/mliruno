//! [`Def`]：值在哪里定义
use mlircontext::{BlockId, OpId};

/// Where a value is defined: an op's result, a block's argument
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Def {
    Result(OpId, u32),
    Arg(BlockId, u32),
    /// Used before it is defined (a reader meeting `%x` before the op that makes it): a
    /// placeholder until [`SsaCfg::define`] puts the real value in its place
    Forward,
}
