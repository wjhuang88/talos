(module
  (memory (export "memory") 1)
  (func (export "talos_language_abi_version") (result i32) i32.const 2)
  (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
  (data (i32.const 2048) "\22PlainText\22")
  (data (i32.const 4096) "{\22Unavailable\22:\22wrong language\22}")
  ;; Only the two fixed release probes with source text "42" are used here.
  ;; Find the quoted token "rust" independently of JSON field order.
  (func (export "talos_language_run") (param $ptr i32) (param $size i32) (result i64)
    (block $missing
      (loop $scan
        (br_if $missing (i32.lt_u (local.get $size) (i32.const 6)))
        (if (i32.and
              (i32.eq (i32.load (local.get $ptr)) (i32.const 0x73757222))
              (i32.eq (i32.load16_u offset=4 (local.get $ptr)) (i32.const 0x2274)))
          (then (return (i64.or (i64.shl (i64.const 2048) (i64.const 32)) (i64.const 11)))))
        (local.set $ptr (i32.add (local.get $ptr) (i32.const 1)))
        (local.set $size (i32.sub (local.get $size) (i32.const 1)))
        (br $scan)))
    (i64.or (i64.shl (i64.const 4096) (i64.const 32)) (i64.const 32))))
