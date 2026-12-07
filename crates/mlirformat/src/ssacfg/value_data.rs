//! [`ValueData`]：存起来的值
use mlircontext::{Ids, Str, Type};

use super::def::Def;
use super::value_use::Use;

#[derive(Debug, Clone)]
pub(super) struct ValueData<'a> {
    pub(super) ty: Type<'a>,
    pub(super) def: Def,
    pub(super) uses: Ids<Use>,
    pub(super) loc: Option<Str<'a>>,
}
