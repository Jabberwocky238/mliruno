//! [`ValueData`]：存起来的值
use mlircontext::{Ids, Str};

use super::def::Def;
use super::value_use::Use;

#[derive(Debug, Clone)]
pub(super) struct ValueData<'a> {
    /// 类型在 `Interners::legacy_types` 里的编号（S2 过渡：S4 起改存 `Ty`）
    pub(super) ty: u32,
    pub(super) def: Def,
    pub(super) uses: Ids<Use>,
    pub(super) loc: Option<Str<'a>>,
}
