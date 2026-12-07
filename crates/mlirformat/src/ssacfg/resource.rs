//! [`Resource`]：方言资源
use mlircontext::Str;

/// A dialect resource (`{-# dialect_resources: { builtin: { key: "0x.." } } #-}`): the IR keeps
/// them, as MLIR's context does
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource<'a> {
    pub dialect: Str<'a>,
    pub key: Str<'a>,
    pub value: Str<'a>,
}
