#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertUToPtr`: Bit pattern-preserving conversion of an unsigned scalar integer     to a pointer.
///
/// Result Type must be a physical pointer type.
///
/// Integer Value must be a scalar of integer type, whose Signedness
/// operand is 0. If the bit width of Integer Value is smaller
/// than that of Result Type, the conversion zero extends Integer Value.
/// If the bit width of Integer Value is larger than that of Result Type,
/// the conversion truncates Integer Value.
///
/// For same-width Integer Value and Result Type, this is the same as OpBitcast.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertUToPtr %0 :  i32 to !spirv.ptr<i32, Generic>
/// ```
#[mlir::op(
    "spirv.ConvertUToPtr",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(UnsignedOp),
    kinds(operands = [K::Integer]),
    types(
        "operand" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "result" = Tp::Dialect("spirv.ptr")
    )
)]
pub struct ConvertUToPtrOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convertutoptr_accept_0 {
            input: r#"spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses], []> {
  spirv.func @covert_u_to_ptr_PhysicalStorageBuffer(%arg0 : i32) "None" {
    %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, PhysicalStorageBuffer>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses], []> {
    spirv.func @covert_u_to_ptr_PhysicalStorageBuffer(%arg0: i32) "None" {
      %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, PhysicalStorageBuffer>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "covert_u_to_ptr_PhysicalStorageBuffer"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.ConvertUToPtr"(%arg0) : (i32) -> !spirv.ptr<i32, PhysicalStorageBuffer>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertutoptr_accept_1 {
            input: r#"spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses, Linkage], [SPV_EXT_physical_storage_buffer]> {
  spirv.func @covert_u_to_ptr_PhysicalStorageBuffer(%arg0 : i32) "None" {
    %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, PhysicalStorageBuffer>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses, Linkage], [SPV_EXT_physical_storage_buffer]> {
    spirv.func @covert_u_to_ptr_PhysicalStorageBuffer(%arg0: i32) "None" {
      %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, PhysicalStorageBuffer>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses, Linkage], [SPV_EXT_physical_storage_buffer]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "covert_u_to_ptr_PhysicalStorageBuffer"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.ConvertUToPtr"(%arg0) : (i32) -> !spirv.ptr<i32, PhysicalStorageBuffer>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertutoptr_accept_2 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses], []> {
  spirv.func @covert_u_to_ptr(%arg0 : i32) "None" {
    %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, Generic>
    spirv.Return
  }
  spirv.func @covert_u_to_ptr_truncate(%arg0 : i64) "None" {
    %0 = spirv.ConvertUToPtr %arg0 : i64 to !spirv.ptr<i32, Generic>
    spirv.Return
  }
  spirv.func @covert_u_to_ptr_extend(%arg0 : i32) "None" {
    %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i64, Generic>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses], []> {
    spirv.func @covert_u_to_ptr(%arg0: i32) "None" {
      %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, Generic>
      spirv.Return
    }
    spirv.func @covert_u_to_ptr_truncate(%arg0: i64) "None" {
      %0 = spirv.ConvertUToPtr %arg0 : i64 to !spirv.ptr<i32, Generic>
      spirv.Return
    }
    spirv.func @covert_u_to_ptr_extend(%arg0: i32) "None" {
      %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i64, Generic>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "covert_u_to_ptr"}> ({
    ^bb0(%arg2: i32):
      %2 = "spirv.ConvertUToPtr"(%arg2) : (i32) -> !spirv.ptr<i32, Generic>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i64) -> (), sym_name = "covert_u_to_ptr_truncate"}> ({
    ^bb0(%arg1: i64):
      %1 = "spirv.ConvertUToPtr"(%arg1) : (i64) -> !spirv.ptr<i32, Generic>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "covert_u_to_ptr_extend"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.ConvertUToPtr"(%arg0) : (i32) -> !spirv.ptr<i64, Generic>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
