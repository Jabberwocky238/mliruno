#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.routine`: acc routine operation
///
/// The `acc.routine` operation is used to capture the clauses of acc
/// routine directive, including the associated function name. The associated
/// function keeps track of its corresponding routine declaration through
/// the `RoutineInfoAttr`.
///
/// Example:
///
/// ```mlir
/// func.func @acc_func(%a : i64) -> () attributes
///     {acc.routine_info = #acc.routine_info<[@acc_func_rout1]>} {
///   return
/// }
/// acc.routine @acc_func_rout1 func(@acc_func) gang
/// ```
///
/// `bind`, `gang`, `worker`, `vector` and `seq` operands are supported with
/// `device_type` information. They should only be accessed by the extra
/// provided getters. If modified, the corresponding `device_type` attributes
/// must be modified as well.
#[mlir::op("acc.routine", format = "$sym_name `func` `(` $func_name `)` oilist ( `bind` `(` custom<BindName>($bindIdName, $bindStrName ,$bindIdNameDeviceType, $bindStrNameDeviceType) `)` | `gang` `` custom<RoutineGangClause>($gang, $gangDim, $gangDimDeviceType) | `worker` custom<DeviceTypeArrayAttr>($worker) | `vector` custom<DeviceTypeArrayAttr>($vector) | `seq` custom<DeviceTypeArrayAttr>($seq) | `nohost` $nohost | `implicit` $implicit ) attr-dict-with-keyword", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str, "func_name" = C::SymbolRef, "nohost" = C::Unit, "implicit" = C::Unit))]
pub struct RoutineOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub func_name: Attribute<'a>,
    #[attr(name = "bindIdName")]
    pub bind_id_name: Option<Attribute<'a>>,
    #[attr(name = "bindStrName")]
    pub bind_str_name: Option<Attribute<'a>>,
    #[attr(name = "bindIdNameDeviceType")]
    pub bind_id_name_device_type: Option<Attribute<'a>>,
    #[attr(name = "bindStrNameDeviceType")]
    pub bind_str_name_device_type: Option<Attribute<'a>>,
    pub worker: Option<Attribute<'a>>,
    pub vector: Option<Attribute<'a>>,
    pub seq: Option<Attribute<'a>>,
    pub nohost: bool,
    pub implicit: bool,
    pub gang: Option<Attribute<'a>>,
    #[attr(name = "gangDim")]
    pub gang_dim: Option<Attribute<'a>>,
    #[attr(name = "gangDimDeviceType")]
    pub gang_dim_device_type: Option<Attribute<'a>>,
}
