#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.clusterlaunchcontrol.query.cancel`: Query the response of a clusterlaunchcontrol.try.cancel operation
///
/// `clusterlaunchcontrol.query.cancel` queries the response of a
/// `clusterlaunchcontrol.try.cancel` operation specified by operand
/// `try_cancel_response`.
///
/// Operand `query_type` specifies the type of query to perform and can be one
/// of the following:
/// - `is_canceled` : Returns true if the try cancel request succeeded,
/// and false otherwise.
/// - `get_first_cta_id_{x/y/z}` : Returns the x, y, or z coordinate of the
/// first CTA in the canceled cluster. Behaviour is defined only if the try
/// cancel request succeeded.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-clusterlaunchcontrol-query-cancel)
#[mlir::op(
    "nvvm.clusterlaunchcontrol.query.cancel",
    format = "`query` `=` $query_type `,` $try_cancel_response attr-dict `:` type($res)",
    results(res),
    traits(NVVMRequiresSM = [1000]),
    ods("query_type" = C::Dialect("nvvm.cluster_launch_control_query_type")),
    kinds(operands = [K::Integer]),
    types(
        "try_cancel_response" = Tp::Int(
            Some(128),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
        ])
    )
)]
pub struct ClusterLaunchControlQueryCancelOp<'a> {
    #[slot(try_cancel_response_ty)]
    pub try_cancel_response: ValueId,
    #[attr(dialect = "nvvm<cluster_launch_control_query_type")]
    pub query_type: Attribute<'a>,
    #[dtype(is = i128)]
    pub try_cancel_response_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept clusterlaunchcontrol_query_cancel_accept_0 {
            input: r#"llvm.func @clusterlaunchcontrol_try_cancel(%addr: !llvm.ptr<3>, %mbar: !llvm.ptr<3>) {
  nvvm.clusterlaunchcontrol.try.cancel %addr, %mbar
  llvm.return
}

llvm.func @clusterlaunchcontrol_try_cancel_multicast(%addr: !llvm.ptr<3>, %mbar: !llvm.ptr<3>) {
  nvvm.clusterlaunchcontrol.try.cancel multicast, %addr, %mbar
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_is_canceled(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = is_canceled, %try_cancel_response : i1
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_x(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_x, %try_cancel_response : i32
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_y(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_y, %try_cancel_response : i32
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_z(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_z, %try_cancel_response : i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @clusterlaunchcontrol_try_cancel(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    nvvm.clusterlaunchcontrol.try.cancel %arg0, %arg1
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_try_cancel_multicast(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    nvvm.clusterlaunchcontrol.try.cancel multicast, %arg0, %arg1
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_is_canceled(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = is_canceled, %arg0 : i1
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_x(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_x, %arg0 : i32
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_y(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_y, %arg0 : i32
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_z(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_z, %arg0 : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_try_cancel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr<3>, %arg7: !llvm.ptr<3>):
    "nvvm.clusterlaunchcontrol.try.cancel"(%arg6, %arg7) : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_try_cancel_multicast", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>, %arg5: !llvm.ptr<3>):
    "nvvm.clusterlaunchcontrol.try.cancel"(%arg4, %arg5) <{multicast}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_is_canceled", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i128):
    %3 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg3) <{query_type = #nvvm<cluster_launch_control_query_type is_canceled>}> : (i128) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_get_first_cta_id_x", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: i128):
    %2 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg2) <{query_type = #nvvm<cluster_launch_control_query_type get_first_cta_id_x>}> : (i128) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_get_first_cta_id_y", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i128):
    %1 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg1) <{query_type = #nvvm<cluster_launch_control_query_type get_first_cta_id_y>}> : (i128) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_get_first_cta_id_z", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i128):
    %0 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg0) <{query_type = #nvvm<cluster_launch_control_query_type get_first_cta_id_z>}> : (i128) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
