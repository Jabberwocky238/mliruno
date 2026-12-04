#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.push_back`: Pushes a value to the back of a given buffer
///
/// Pushes `value` to the end of the given sparse tensor storage buffer
/// `inBuffer` as indicated by the value of `curSize` and returns the
/// new size of the buffer in `newSize` (`newSize = curSize + n`).
/// The capacity of the buffer is recorded in the memref type of `inBuffer`.
/// If the current buffer is full, then `inBuffer.realloc` is called before
/// pushing the data to the buffer. This is similar to std::vector push_back.
///
/// The optional input `n` specifies the number of times to repeately push
/// the value to the back of the tensor. When `n` is a compile-time constant,
/// its value can't be less than 1. If `n` is a runtime value that is less
/// than 1, the behavior is undefined. Although using input `n` is semantically
/// equivalent to calling push_back n times, it gives compiler more chances to
/// to optimize the memory reallocation and the filling of the memory with the
/// same value.
///
/// The `inbounds` attribute tells the compiler that the insertion won't go
/// beyond the current storage buffer. This allows the compiler to not generate
/// the code for capacity check and reallocation. The typical usage will be for
/// "dynamic" sparse tensors for which a capacity can be set beforehand.
///
/// Note that this operation is "impure" in the sense that even though
/// the result is modeled through an SSA value, referencing the memref
/// through the old SSA value after this operation is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %buf, %newSize = sparse_tensor.push_back %curSize, %buffer, %val
///    : index, memref<?xf64>, f64
/// ```
///
/// ```mlir
/// %buf, %newSize = sparse_tensor.push_back inbounds %curSize, %buffer, %val
///    : xindex, memref<?xf64>, f64
/// ```
///
/// ```mlir
/// %buf, %newSize = sparse_tensor.push_back inbounds %curSize, %buffer, %val, %n
///    : xindex, memref<?xf64>, f64
/// ```
#[mlir::op(
    "sparse_tensor.push_back",
    format = "(`inbounds` $inbounds^)? $curSize `,` $inBuffer `,` $value (`,` $n^)? attr-dict `:` type($curSize) `,` type($inBuffer) `,` type($value) (`,` type($n)^)?",
    results(
        out_buffer,
        new_size
    ),
    ods("inbounds" = C::Unit),
    kinds(results = [
        K::MemRef,
        K::Index
    ]),
    types(
        "curSize" = Tp::Index,
        "inBuffer" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "value" = Tp::Not(&Tp::Token),
        "n" = Tp::Index,
        "outBuffer" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "newSize" = Tp::Index
    ),
    matches(
        "value type matches element type of inBuffer" = With(
            "inBuffer",
            "value",
            Xf::Elem
        ),
        "all of {inBuffer, outBuffer} have same type" = Same(
            What::Type,
            &[
                "inBuffer",
                "outBuffer"
            ]
        )
    )
)]
pub struct PushBackOp<'a> {
    #[slot(cur_size_ty, name = "curSize")]
    pub cur_size: ValueId,
    #[slot(out_buffer, name = "inBuffer")]
    pub in_buffer: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(n_ty)]
    pub n: Vec<ValueId>,
    pub inbounds: bool,
    #[dtype(is = index)]
    pub cur_size_ty: Type<'a>,
    #[dtype(el = out_buffer)]
    pub value_ty: Type<'a>,
    #[dtype(is = index)]
    pub n_ty: Type<'a>,
    #[dtype(name = "outBuffer")]
    pub out_buffer: Type<'a>,
    #[dtype(name = "newSize", is = index)]
    pub new_size: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept push_back_accept_0 {
            input: r#"func.func @sparse_push_back(%arg0: index, %arg1: memref<?xf64>, %arg2: f64) -> (memref<?xf64>, index) {
  %0:2 = sparse_tensor.push_back %arg0, %arg1, %arg2 : index, memref<?xf64>, f64
  return %0#0, %0#1 : memref<?xf64>, index
}
"#,
            custom: r#"module {
  func.func @sparse_push_back(%arg0: index, %arg1: memref<?xf64>, %arg2: f64) -> (memref<?xf64>, index) {
    %outBuffer, %newSize = sparse_tensor.push_back %arg0, %arg1, %arg2 : index, memref<?xf64>, f64
    return %outBuffer, %newSize : memref<?xf64>, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xf64>, f64) -> (memref<?xf64>, index), sym_name = "sparse_push_back"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xf64>, %arg2: f64):
    %0:2 = "sparse_tensor.push_back"(%arg0, %arg1, %arg2) : (index, memref<?xf64>, f64) -> (memref<?xf64>, index)
    "func.return"(%0#0, %0#1) : (memref<?xf64>, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept push_back_accept_1 {
            input: r#"func.func @sparse_push_back_inbound(%arg0: index, %arg1: memref<?xf64>, %arg2: f64) -> (memref<?xf64>, index) {
  %0:2 = sparse_tensor.push_back inbounds %arg0, %arg1, %arg2 : index, memref<?xf64>, f64
  return %0#0, %0#1 : memref<?xf64>, index
}
"#,
            custom: r#"module {
  func.func @sparse_push_back_inbound(%arg0: index, %arg1: memref<?xf64>, %arg2: f64) -> (memref<?xf64>, index) {
    %outBuffer, %newSize = sparse_tensor.push_back inbounds %arg0, %arg1, %arg2 : index, memref<?xf64>, f64
    return %outBuffer, %newSize : memref<?xf64>, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xf64>, f64) -> (memref<?xf64>, index), sym_name = "sparse_push_back_inbound"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xf64>, %arg2: f64):
    %0:2 = "sparse_tensor.push_back"(%arg0, %arg1, %arg2) <{inbounds}> : (index, memref<?xf64>, f64) -> (memref<?xf64>, index)
    "func.return"(%0#0, %0#1) : (memref<?xf64>, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept push_back_accept_2 {
            input: r#"func.func @sparse_push_back_n(%arg0: index, %arg1: memref<?xf64>, %arg2: f64, %arg3: index) -> (memref<?xf64>, index) {
  %0:2 = sparse_tensor.push_back %arg0, %arg1, %arg2, %arg3 : index, memref<?xf64>, f64, index
  return %0#0, %0#1 : memref<?xf64>, index
}
"#,
            custom: r#"module {
  func.func @sparse_push_back_n(%arg0: index, %arg1: memref<?xf64>, %arg2: f64, %arg3: index) -> (memref<?xf64>, index) {
    %outBuffer, %newSize = sparse_tensor.push_back %arg0, %arg1, %arg2, %arg3 : index, memref<?xf64>, f64, index
    return %outBuffer, %newSize : memref<?xf64>, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xf64>, f64, index) -> (memref<?xf64>, index), sym_name = "sparse_push_back_n"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xf64>, %arg2: f64, %arg3: index):
    %0:2 = "sparse_tensor.push_back"(%arg0, %arg1, %arg2, %arg3) : (index, memref<?xf64>, f64, index) -> (memref<?xf64>, index)
    "func.return"(%0#0, %0#1) : (memref<?xf64>, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
