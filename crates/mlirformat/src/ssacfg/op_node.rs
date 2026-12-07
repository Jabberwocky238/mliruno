//! [`OpNode`]：存起来的 op 与它的位置
use mlircontext::Operation;

use super::links::Links;

#[derive(Debug, Clone)]
pub(super) struct OpNode<'a> {
    pub(super) op: Operation<'a>,
    pub(super) links: Links,
}
