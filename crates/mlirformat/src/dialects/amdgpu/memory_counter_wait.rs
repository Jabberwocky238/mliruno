#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.memory_counter_wait`: Wait for specified hardware counters
///
/// Wait for the specified counters to be less-than or equal-to the provided
/// values before continuing.
///
/// Counters can lower to different instructions on different architectires,
/// including clamping to the some HW supported max value or combining multiple
/// counters into one.
#[mlir::op(
    "amdgpu.memory_counter_wait",
    format = "oilist(`load` `(` $load `)` | `store` `(` $store `)` | `ds` `(` $ds `)` | `exp` `(` $exp `)` | `tensor` `(` $tensor `)`) attr-dict",
    ods(
        "load" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "store" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "ds" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "exp" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "tensor" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct MemoryCounterWaitOp<'a> {
    #[attr(int = "i32")]
    pub load: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub store: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub ds: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub exp: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub tensor: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memory_counter_wait_accept_0 {
            input: r#"func.func @memory_counter_wait_tensor() {
  amdgpu.memory_counter_wait tensor(3)

  return
}
"#,
            custom: r#"module {
  func.func @memory_counter_wait_tensor() {
    amdgpu.memory_counter_wait tensor(3)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memory_counter_wait_tensor"}> ({
    "amdgpu.memory_counter_wait"() <{tensor = 3 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memory_counter_wait_accept_1 {
            input: r#"func.func @memory_counter_wait() {
  amdgpu.memory_counter_wait

  amdgpu.memory_counter_wait load(0)

  amdgpu.memory_counter_wait store(0)

  amdgpu.memory_counter_wait exp(0)

  amdgpu.memory_counter_wait ds(0)

  return
}
"#,
            custom: r#"module {
  func.func @memory_counter_wait() {
    amdgpu.memory_counter_wait
    amdgpu.memory_counter_wait load(0)
    amdgpu.memory_counter_wait store(0)
    amdgpu.memory_counter_wait exp(0)
    amdgpu.memory_counter_wait ds(0)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memory_counter_wait"}> ({
    "amdgpu.memory_counter_wait"() : () -> ()
    "amdgpu.memory_counter_wait"() <{load = 0 : i32}> : () -> ()
    "amdgpu.memory_counter_wait"() <{store = 0 : i32}> : () -> ()
    "amdgpu.memory_counter_wait"() <{exp = 0 : i32}> : () -> ()
    "amdgpu.memory_counter_wait"() <{ds = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memory_counter_wait_accept_2 {
            input: r#"func.func @fuse_memory_counter_wait() {
  amdgpu.memory_counter_wait load(1) store(2) ds(3) exp(4) tensor(5)
  amdgpu.memory_counter_wait load(4) store(3) ds(2) exp(1) tensor(0)
  return
}

func.func @fuse_memory_counter_wait_different_counters() {
  amdgpu.memory_counter_wait load(1) store(2)
  amdgpu.memory_counter_wait ds(3) exp(4)
  return
}

func.func private @use()

func.func @fuse_memory_counter_wait_not_adjacent() {
  amdgpu.memory_counter_wait load(1) store(2) ds(3) exp(4)
  func.call @use() : () -> ()
  amdgpu.memory_counter_wait load(4) store(3) ds(2) exp(1)
  return
}
"#,
            custom: r#"module {
  func.func @fuse_memory_counter_wait() {
    amdgpu.memory_counter_wait load(1) store(2) ds(3) exp(4) tensor(5)
    amdgpu.memory_counter_wait load(4) store(3) ds(2) exp(1) tensor(0)
    return
  }
  func.func @fuse_memory_counter_wait_different_counters() {
    amdgpu.memory_counter_wait load(1) store(2)
    amdgpu.memory_counter_wait ds(3) exp(4)
    return
  }
  func.func private @use()
  func.func @fuse_memory_counter_wait_not_adjacent() {
    amdgpu.memory_counter_wait load(1) store(2) ds(3) exp(4)
    call @use() : () -> ()
    amdgpu.memory_counter_wait load(4) store(3) ds(2) exp(1)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "fuse_memory_counter_wait"}> ({
    "amdgpu.memory_counter_wait"() <{ds = 3 : i32, exp = 4 : i32, load = 1 : i32, store = 2 : i32, tensor = 5 : i32}> : () -> ()
    "amdgpu.memory_counter_wait"() <{ds = 2 : i32, exp = 1 : i32, load = 4 : i32, store = 3 : i32, tensor = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "fuse_memory_counter_wait_different_counters"}> ({
    "amdgpu.memory_counter_wait"() <{load = 1 : i32, store = 2 : i32}> : () -> ()
    "amdgpu.memory_counter_wait"() <{ds = 3 : i32, exp = 4 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "use", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "fuse_memory_counter_wait_not_adjacent"}> ({
    "amdgpu.memory_counter_wait"() <{ds = 3 : i32, exp = 4 : i32, load = 1 : i32, store = 2 : i32}> : () -> ()
    "func.call"() <{callee = @use}> : () -> ()
    "amdgpu.memory_counter_wait"() <{ds = 2 : i32, exp = 1 : i32, load = 4 : i32, store = 3 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
