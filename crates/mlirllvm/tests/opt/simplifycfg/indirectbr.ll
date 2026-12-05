; indirectbr: on a select of two addresses a branch; of a known address a branch; the
; destinations whose address is not taken dropped; a block gone, its address `inttoptr 1`
@anchor = constant [5 x ptr] [ptr blockaddress(@on_select, %a), ptr blockaddress(@on_select, %b), ptr blockaddress(@on_select, %z), ptr blockaddress(@same, %a), ptr blockaddress(@same, %b)]

declare void @use(i32)

define void @on_select(i1 %c) {
entry:
  %d = select i1 %c, ptr blockaddress(@on_select, %a), ptr blockaddress(@on_select, %b)
  indirectbr ptr %d, [label %a, label %b, label %z]

a:
  call void @use(i32 1)
  ret void

b:
  call void @use(i32 2)
  ret void

z:
  call void @use(i32 3)
  ret void
}

define void @same(i1 %c) {
entry:
  %d = select i1 %c, ptr blockaddress(@same, %a), ptr blockaddress(@same, %a)
  indirectbr ptr %d, [label %a, label %b]

a:
  call void @use(i32 1)
  ret void

b:
  call void @use(i32 2)
  ret void
}

define void @not_taken(ptr %p) {
entry:
  call void @use(i32 0)
  indirectbr ptr %p, [label %a, label %a]

a:
  call void @use(i32 1)
  ret void
}

define void @constant() {
entry:
  indirectbr ptr blockaddress(@constant, %b), [label %a, label %b]

a:
  call void @use(i32 1)
  ret void

b:
  call void @use(i32 2)
  ret void
}
