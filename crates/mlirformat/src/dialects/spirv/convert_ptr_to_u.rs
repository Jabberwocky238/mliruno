#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertPtrToU`: Bit pattern-preserving conversion of a pointer to     an unsigned scalar integer of possibly different bit width.
///
/// Result Type must be a scalar of integer type, whose Signedness operand is 0.
///
/// Pointer must be a physical pointer type. If the bit width of Pointer is
/// smaller than that of Result Type, the conversion zero extends Pointer.
/// If the bit width of Pointer is larger than that of Result Type,
/// the conversion truncates Pointer.
///
/// For same bit width Pointer and Result Type, this is the same as OpBitcast.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertPtrToU %0 : !spirv.ptr<i32, Generic> to i32
/// ```
#[mlir::op(
    "spirv.ConvertPtrToU",
    format = "$pointer attr-dict `:` type($pointer) `to` type($result)",
    results(result),
    kinds(results = [K::Integer]),
    types(
        "pointer" = Tp::Dialect("spirv.ptr"),
        "result" = Tp::Or(&[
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
        ])
    )
)]
pub struct ConvertPtrToUOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    pub pointer_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convertptrtou_accept_0 {
            input: r#"spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses], []> {
  spirv.func @covert_ptr_to_u_PhysicalStorageBuffer(%arg0 : !spirv.ptr<i32, PhysicalStorageBuffer> { spirv.decoration = #spirv.decoration<Aliased> }) "None" {
    %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, PhysicalStorageBuffer> to i32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses], []> {
    spirv.func @covert_ptr_to_u_PhysicalStorageBuffer(%arg0: !spirv.ptr<i32, PhysicalStorageBuffer> {spirv.decoration = #spirv.decoration<Aliased>}) "None" {
      %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, PhysicalStorageBuffer> to i32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses], []>}> ({
    "spirv.func"() <{arg_attrs = [{spirv.decoration = #spirv.decoration<Aliased>}], function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, PhysicalStorageBuffer>) -> (), sym_name = "covert_ptr_to_u_PhysicalStorageBuffer"}> ({
    ^bb0(%arg0: !spirv.ptr<i32, PhysicalStorageBuffer>):
      %0 = "spirv.ConvertPtrToU"(%arg0) : (!spirv.ptr<i32, PhysicalStorageBuffer>) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertptrtou_accept_1 {
            input: r#"spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses, Linkage], [SPV_EXT_physical_storage_buffer]> {  
  spirv.func @covert_ptr_to_u_PhysicalStorageBuffer(%arg0 : !spirv.ptr<i32, PhysicalStorageBuffer> { spirv.decoration = #spirv.decoration<Aliased>} ) "None" {
    %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, PhysicalStorageBuffer> to i32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module PhysicalStorageBuffer64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses, Linkage], [SPV_EXT_physical_storage_buffer]> {
    spirv.func @covert_ptr_to_u_PhysicalStorageBuffer(%arg0: !spirv.ptr<i32, PhysicalStorageBuffer> {spirv.decoration = #spirv.decoration<Aliased>}) "None" {
      %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, PhysicalStorageBuffer> to i32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses, PhysicalStorageBufferAddresses, Linkage], [SPV_EXT_physical_storage_buffer]>}> ({
    "spirv.func"() <{arg_attrs = [{spirv.decoration = #spirv.decoration<Aliased>}], function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, PhysicalStorageBuffer>) -> (), sym_name = "covert_ptr_to_u_PhysicalStorageBuffer"}> ({
    ^bb0(%arg0: !spirv.ptr<i32, PhysicalStorageBuffer>):
      %0 = "spirv.ConvertPtrToU"(%arg0) : (!spirv.ptr<i32, PhysicalStorageBuffer>) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertptrtou_accept_2 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses], []> {
  spirv.func @covert_ptr_to_u(%arg0 : !spirv.ptr<i32, Generic>) "None" {
    %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, Generic> to i32
    spirv.Return
  }
  spirv.func @covert_ptr_to_u_truncate(%arg0 : !spirv.ptr<i64, Generic>) "None" {
    %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i64, Generic> to i32
    spirv.Return
  }
  spirv.func @covert_ptr_to_u_extend(%arg0 : !spirv.ptr<i32, Generic>) "None" {
    %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, Generic> to i64
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses], []> {
    spirv.func @covert_ptr_to_u(%arg0: !spirv.ptr<i32, Generic>) "None" {
      %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, Generic> to i32
      spirv.Return
    }
    spirv.func @covert_ptr_to_u_truncate(%arg0: !spirv.ptr<i64, Generic>) "None" {
      %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i64, Generic> to i32
      spirv.Return
    }
    spirv.func @covert_ptr_to_u_extend(%arg0: !spirv.ptr<i32, Generic>) "None" {
      %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, Generic> to i64
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, Generic>) -> (), sym_name = "covert_ptr_to_u"}> ({
    ^bb0(%arg2: !spirv.ptr<i32, Generic>):
      %2 = "spirv.ConvertPtrToU"(%arg2) : (!spirv.ptr<i32, Generic>) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i64, Generic>) -> (), sym_name = "covert_ptr_to_u_truncate"}> ({
    ^bb0(%arg1: !spirv.ptr<i64, Generic>):
      %1 = "spirv.ConvertPtrToU"(%arg1) : (!spirv.ptr<i64, Generic>) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, Generic>) -> (), sym_name = "covert_ptr_to_u_extend"}> ({
    ^bb0(%arg0: !spirv.ptr<i32, Generic>):
      %0 = "spirv.ConvertPtrToU"(%arg0) : (!spirv.ptr<i32, Generic>) -> i64
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
