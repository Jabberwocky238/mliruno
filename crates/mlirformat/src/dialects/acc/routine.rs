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
#[mlir::op(
    "acc.routine",
    format = "$sym_name `func` `(` $func_name `)` oilist (`bind` `(` custom<BindName>($bindIdName, $bindStrName ,$bindIdNameDeviceType, $bindStrNameDeviceType) `)` | `gang` `` custom<RoutineGangClause>($gang, $gangDim, $gangDimDeviceType) | `worker` custom<DeviceTypeArrayAttr>($worker) | `vector` custom<DeviceTypeArrayAttr>($vector) | `seq` custom<DeviceTypeArrayAttr>($seq) | `nohost` $nohost | `implicit` $implicit) attr-dict-with-keyword",
    traits(IsIsolatedFromAbove),
    ods(
        "sym_name" = C::Str,
        "func_name" = C::SymbolRef,
        "nohost" = C::Unit,
        "implicit" = C::Unit
    )
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept routine_accept_0 {
            input: r#"acc.routine @routine_gang func(@host_gang) gang
func.func @host_gang() {
  return
}
"#,
            custom: r#"module {
  acc.routine @routine_gang func(@host_gang) gang
  func.func @host_gang() {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @host_gang, gang = [#acc.device_type<none>], sym_name = "routine_gang"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "host_gang"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept routine_accept_1 {
            input: r#"acc.routine @r_a func(@f_a) seq
acc.routine @r_b func(@f_a) vector
func.func @f_a() {
  return
}
"#,
            custom: r#"module {
  acc.routine @r_a func(@f_a) seq 
  acc.routine @r_b func(@f_a) vector 
  func.func @f_a() {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @f_a, seq = [#acc.device_type<none>], sym_name = "r_a"}> : () -> ()
  "acc.routine"() <{func_name = @f_a, sym_name = "r_b", vector = [#acc.device_type<none>]}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "f_a"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept routine_accept_2 {
            input: r#"acc.routine @routine_bind func(@host_bind) seq bind("myname")
func.func @host_bind() {
  return
}
"#,
            custom: r#"module {
  acc.routine @routine_bind func(@host_bind) bind("myname") seq 
  func.func @host_bind() {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{bindIdName = [], bindIdNameDeviceType = [], bindStrName = ["myname"], bindStrNameDeviceType = [#acc.device_type<none>], func_name = @host_bind, seq = [#acc.device_type<none>], sym_name = "routine_bind"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "host_bind"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept routine_cover_0 {
            input: r#"func.func @host_worker(%x: i32) {
  return
}
acc.routine @routine_worker func(@host_worker) worker
"#,
            custom: r#"module {
  func.func @host_worker(%arg0: i32) {
    return
  }
  acc.routine @routine_worker func(@host_worker) worker 
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "host_worker"}> ({
  ^bb0(%arg0: i32):
    "func.return"() : () -> ()
  }) : () -> ()
  "acc.routine"() <{func_name = @host_worker, sym_name = "routine_worker", worker = [#acc.device_type<none>]}> : () -> ()
}) : () -> ()

"#,
        }
        accept routine_cover_1 {
            input: r#"module {
  acc.routine @acc_routine_0 func(@nohost_vec) vector nohost
  func.func @nohost_vec(%arg0: i32) attributes {acc.specialized_routine = #acc.specialized_routine<@acc_routine_0, <vector>, "nohost_vec">} {
    return
  }
}
"#,
            custom: r#"module {
  acc.routine @acc_routine_0 func(@nohost_vec) vector  nohost
  func.func @nohost_vec(%arg0: i32) attributes {acc.specialized_routine = #acc.specialized_routine<@acc_routine_0, <vector>, "nohost_vec">} {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @nohost_vec, nohost, sym_name = "acc_routine_0", vector = [#acc.device_type<none>]}> : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "nohost_vec"}> ({
  ^bb0(%arg0: i32):
    "func.return"() : () -> ()
  }) {acc.specialized_routine = #acc.specialized_routine<@acc_routine_0, <vector>, "nohost_vec">} : () -> ()
}) : () -> ()

"#,
        }
        accept routine_cover_2 {
            input: r#"func.func @device_func_gang_dim2() attributes {acc.specialized_routine = #acc.specialized_routine<@routine_gang_dim2, <gang_dim2>, "host_func_gang_dim2">} {
  return
}
acc.routine @routine_gang_dim2 func(@device_func_gang_dim2) gang(dim: 2 : i64)
"#,
            custom: r#"module {
  func.func @device_func_gang_dim2() attributes {acc.specialized_routine = #acc.specialized_routine<@routine_gang_dim2, <gang_dim2>, "host_func_gang_dim2">} {
    return
  }
  acc.routine @routine_gang_dim2 func(@device_func_gang_dim2) gang(dim: 2 : i64)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "device_func_gang_dim2"}> ({
    "func.return"() : () -> ()
  }) {acc.specialized_routine = #acc.specialized_routine<@routine_gang_dim2, <gang_dim2>, "host_func_gang_dim2">} : () -> ()
  "acc.routine"() <{func_name = @device_func_gang_dim2, gang = [], gangDim = [2], gangDimDeviceType = [#acc.device_type<none>], sym_name = "routine_gang_dim2"}> : () -> ()
}) : () -> ()

"#,
        }
        accept routine_cover_3 {
            input: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @host_gang, gang = [#acc.device_type<none>], sym_name = "routine_gang", implicit = unit}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "host_gang"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.routine @routine_gang func(@host_gang) gang implicit
  func.func @host_gang() {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @host_gang, gang = [#acc.device_type<none>], implicit, sym_name = "routine_gang"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "host_gang"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for RoutineOp<'a> {}
