//! [`ValueData`]：存起来的值
use mlircontext::{Ids, Str, Ty};

use super::def::Def;
use super::value_use::Use;

#[derive(Debug, Clone)]
pub(super) struct ValueData<'a> {
    /// 类型的驻留句柄（S3a 过渡：指向 `Interners` 里旧结构化类型的表，S4 起指向 `TypeData`）
    pub(super) ty: Ty,
    pub(super) def: Def,
    pub(super) uses: Ids<Use>,
    pub(super) loc: Option<Str<'a>>,
}
