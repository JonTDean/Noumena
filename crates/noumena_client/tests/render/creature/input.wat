(data (i32.const 0) "ND01\00\00\00\00")
(func (export "present") (param i64) (param $row i32) (param $rows i32)
    (param $event i32) (param $events i32) (result i32)
    (if (local.get $events) (then
        (if (i32.eq (i32.load offset=4 (local.get $event)) (i32.const 1)) (then
            (block $done (loop $next
                (br_if $done (i32.eqz (local.get $rows)))
                (if (i64.eq (i64.load (local.get $row)) (i64.const ENTITY)) (then
                    (if (i32.ne (i32.load offset=32 (local.get $row)) (i32.const 2)) (then unreachable))
                    (if (i32.ne (i32.load8_u (i32.load offset=28 (local.get $row))) (i32.const 1)) (then unreachable))
                    (i32.store (i32.const 4) (i32.const 1))
                    (i64.store (i32.const 8) (i64.load (local.get $row)))
                    (memory.copy (i32.const 16) (i32.add (local.get $row) (i32.const 16)) (i32.const 12))
                    (i32.store (i32.const 28) (i32.load offset=12 (local.get $row)))
                    (if (i32.eq (i32.load (local.get $event)) (i32.const 2))
                        (then (i32.store (i32.const 28) (i32.const -1))))
                    (i32.store (i32.const 32) (i32.const 65535))
                    (return (call $pub_draws (i32.const 0) (i32.const 38)))))
                (local.set $row (i32.add (local.get $row) (i32.const 40)))
                (local.set $rows (i32.sub (local.get $rows) (i32.const 1)))
                (br $next)))))))
    (call $pub_draws (i32.const 0) (i32.const 8)))
