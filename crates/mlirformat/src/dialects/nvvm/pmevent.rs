#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.pmevent`: Trigger one or more Performance Monitor events.
///
/// Triggers one or more of a fixed number of performance monitor events, with
/// event index or mask specified by immediate operand.
///
/// Without `mask` it triggers a single performance monitor event indexed by
/// immediate operand a, in the range 0..15.
///
/// With `mask` it triggers one or more of the performance monitor events. Each
/// bit in the 16-bit immediate operand controls an event.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#miscellaneous-instructions-pmevent)
#[mlir::op(
    "nvvm.pmevent",
    format = "attr-dict (`id` `=` $eventId^)? (`mask` `=` $maskedEventId^)?",
    ods(
        "maskedEventId" = C::Int {
            width: 16,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "eventId" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct PMEventOp<'a> {
    #[attr(name = "maskedEventId", int = "i16")]
    pub masked_event_id: Option<Attribute<'a>>,
    #[attr(name = "eventId", int = "i32")]
    pub event_id: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pmevent_accept_0 {
            input: r#"llvm.func @nvvm_pmevent_mask() {
  nvvm.pmevent mask = 15000
  nvvm.pmevent mask = 4
  llvm.return
}

llvm.func @nvvm_pmevent_id() {
  nvvm.pmevent id = 10
  nvvm.pmevent id = 4
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_pmevent_mask() {
    nvvm.pmevent mask = 15000
    nvvm.pmevent mask = 4
    llvm.return
  }
  llvm.func @nvvm_pmevent_id() {
    nvvm.pmevent id = 10
    nvvm.pmevent id = 4
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_pmevent_mask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.pmevent"() <{maskedEventId = 15000 : i16}> : () -> ()
    "nvvm.pmevent"() <{maskedEventId = 4 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_pmevent_id", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.pmevent"() <{eventId = 10 : i32}> : () -> ()
    "nvvm.pmevent"() <{eventId = 4 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
