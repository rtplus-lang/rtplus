(module ;; counter
  (type (;0;) (func (param i32) (result i32)))
  (type (;1;) (func (param i32) (param i32) (result i32)))
  (type (;2;) (func (param i32) (param i32)))
  (type (;3;) (func (param i32) (param i32) (param i32)))
  (type (;4;) (func (param i32)))
  (type (;5;) (func (param i32) (param i32) (param i32) (param i32) (param i32)))
  (type (;6;) (func (param i32) (param i32) (param i32) (result i32)))
  (type (;7;) (func (param i32) (param i32) (param i32) (param i32) (result i32)))
  (type (;8;) (func))
  (type (;9;) (func (param i32) (param i32) (param i32) (param i32)))
  (type (;10;) (func (param i32) (param i32) (param i32) (param i32) (param i32) (result i32)))
  (type (;11;) (func (result i32)))
  (import "rt" "dom_query" (func $dom_query (;0;) (type 0) (param i32) (result i32)))
  (import "rt" "dom_create_in" (func $dom_create_in (;1;) (type 1) (param i32) (param i32) (result i32)))
  (import "rt" "dom_append" (func $dom_append (;2;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_insert_before" (func $dom_insert_before (;3;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "dom_remove" (func $dom_remove (;4;) (type 4) (param i32)))
  (import "rt" "dom_set_click_fn" (func $dom_set_click_fn (;5;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_input_fn" (func $dom_set_input_fn (;6;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_keydown_fn" (func $dom_set_keydown_fn (;7;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_submit_fn" (func $dom_set_submit_fn (;8;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_clear_fn" (func $dom_clear_fn (;9;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_event_fn" (func $dom_set_event_fn (;10;) (type 5) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "dom_clear_events" (func $dom_clear_events (;11;) (type 2) (param i32) (param i32)))
  (import "rt" "app_try" (func $app_try (;12;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "__rt_trap" (func $__rt_trap (;13;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "dom_flush" (func $dom_flush (;14;) (type 2) (param i32) (param i32)))
  (table 10 10 funcref)
  (memory 1 8192)
  (global $g0 (mut i32) (i32.const 1600))
  (global $g1 (mut i32) (i32.const 0))
  (global $g2 (mut i32) (i32.const 0))
  (global $g3 (mut i32) (i32.const 0))
  (global $g4 (mut i32) (i32.const 0))
  (global $g5 (mut i32) (i32.const 0))
  (global $g6 (mut i32) (i32.const 0))
  (global $g7 (mut i32) (i32.const 4194304))
  (global $g8 (mut i32) (i32.const 0))
  (global $g9 (mut i32) (i32.const 0))
  (export "memory" (memory 0))
  (export "fib" (func $fib))
  (export "init" (func $init))
  (export "__rt_invoke_void" (func $f54))
  (export "__rt_invoke_str" (func $f55))
  (export "__rt_alloc_str" (func $f56))
  (export "__rt_gc_due" (func $f58))
  (export "__rt_gc_begin" (func $f59))
  (export "__rt_gc_mark" (func $f60))
  (export "__rt_gc_end" (func $f61))
  (elem (i32.const 0) func $__rt_lambda_95 $__rt_lambda_96 $__rt_wrap_80 $__rt_wrap_82 $__rt_lambda_100 $__rt_lambda_102 $__rt_lambda_102 $__rt_lambda_106 $__rt_lambda_107 $__rt_lambda_109)
  (func $ui_el (;15;) (type 6) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32)
    i32.const 12
    call $f48
    local.set 3
    i32.const 16
    call $f48
    local.set 4
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 4
    i32.store offset=8
    local.get 3
    local.set 4
    i32.const 48
    call $f48
    local.tee 3
    local.get 0
    i32.store
    local.get 3
    i32.const 1032
    i32.store offset=4
    local.get 3
    local.get 1
    i32.store offset=8
    local.get 3
    i32.const 1032
    i32.store offset=12
    local.get 3
    i32.const 1032
    i32.store offset=16
    local.get 3
    local.get 4
    i32.store offset=20
    local.get 3
    local.get 2
    i32.store offset=24
    local.get 3
    i32.const 1036
    i32.store offset=28
    local.get 3
    i32.const 1036
    i32.store offset=32
    local.get 3
    i32.const 1036
    i32.store offset=36
    local.get 3
    i32.const 1036
    i32.store offset=40
    local.get 3
    i32.const 1036
    i32.store offset=44
    local.get 3
  )
  (func $ui_leaf (;16;) (type 6) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    i32.const 12
    call $f48
    local.set 3
    i32.const 16
    call $f48
    local.set 4
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 4
    i32.store offset=8
    local.get 3
    local.set 4
    i32.const 12
    call $f48
    local.set 3
    i32.const 16
    call $f48
    local.set 5
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 5
    i32.store offset=8
    local.get 3
    local.set 5
    i32.const 48
    call $f48
    local.tee 3
    local.get 0
    i32.store
    local.get 3
    i32.const 1032
    i32.store offset=4
    local.get 3
    local.get 1
    i32.store offset=8
    local.get 3
    local.get 2
    i32.store offset=12
    local.get 3
    i32.const 1032
    i32.store offset=16
    local.get 3
    local.get 4
    i32.store offset=20
    local.get 3
    local.get 5
    i32.store offset=24
    local.get 3
    i32.const 1036
    i32.store offset=28
    local.get 3
    i32.const 1036
    i32.store offset=32
    local.get 3
    i32.const 1036
    i32.store offset=36
    local.get 3
    i32.const 1036
    i32.store offset=40
    local.get 3
    i32.const 1036
    i32.store offset=44
    local.get 3
  )
  (func $ui_btn (;17;) (type 6) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    i32.const 12
    call $f48
    local.set 3
    i32.const 16
    call $f48
    local.set 4
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 4
    i32.store offset=8
    local.get 3
    local.set 4
    i32.const 12
    call $f48
    local.set 3
    i32.const 16
    call $f48
    local.set 5
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 5
    i32.store offset=8
    local.get 3
    local.set 5
    i32.const 48
    call $f48
    local.tee 3
    i32.const 1052
    i32.store
    local.get 3
    i32.const 1032
    i32.store offset=4
    local.get 3
    local.get 0
    i32.store offset=8
    local.get 3
    local.get 1
    i32.store offset=12
    local.get 3
    i32.const 1032
    i32.store offset=16
    local.get 3
    local.get 4
    i32.store offset=20
    local.get 3
    local.get 5
    i32.store offset=24
    local.get 3
    i32.const 16
    call $f48
    local.tee 0
    i32.const 1
    i32.store
    local.get 0
    local.get 2
    i32.store offset=8
    local.get 0
    i32.store offset=28
    local.get 3
    i32.const 1036
    i32.store offset=32
    local.get 3
    i32.const 1036
    i32.store offset=36
    local.get 3
    i32.const 1036
    i32.store offset=40
    local.get 3
    i32.const 1036
    i32.store offset=44
    local.get 3
  )
  (func $ui_find_attr (;18;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i64)
    block
      local.get 0
      local.set 2
      i32.const 0
      local.set 0
      block
        loop
          local.get 0
          local.get 2
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 0
          local.get 2
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 0
            local.get 2
            call $__rt_trap
            i32.const -3
            i32.const 1
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 2
          i32.load offset=8
          local.get 0
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 3
          local.get 0
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 4
          local.get 4
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 2
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 4
          i32.wrap_i64
          local.set 0
          local.get 3
          i32.load
          local.get 1
          call $f50
          if
            i32.const 16
            call $f48
            local.tee 0
            i32.const 1
            i32.store
            local.get 0
            local.get 3
            i32.load offset=4
            i32.store offset=8
            local.get 0
            return
          end
          br 0
        end
      end
    end
    i32.const 1036
  )
  (func $ui_mounted (;19;) (type 7) (param i32) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64)
    block
      local.get 3
      i32.load
      i32.const 1
      i32.eq
      if (result i32)
        local.get 3
        i32.load offset=8
        local.set 3
        i32.const 24
        call $f48
        local.tee 4
        local.get 3
        i32.load offset=32
        i32.store
        local.get 4
        local.get 3
        i32.load offset=36
        i32.store offset=4
        local.get 4
        local.get 3
        i32.load offset=40
        i32.store offset=8
        local.get 4
        local.get 3
        i32.load offset=44
        i32.store offset=12
        local.get 4
        local.get 3
        i32.load offset=48
        i32.store offset=16
        local.get 4
      else
        i32.const 24
        call $f48
        local.tee 3
        i32.const 0
        i32.store
        local.get 3
        i32.const 0
        i32.store offset=4
        local.get 3
        i32.const 0
        i32.store offset=8
        local.get 3
        i32.const 0
        i32.store offset=12
        local.get 3
        i32.const 0
        i32.store offset=16
        local.get 3
      end
      local.tee 3
      i32.load
      local.set 4
      local.get 3
      i32.load offset=4
      local.set 5
      local.get 3
      i32.load offset=8
      local.set 7
      local.get 3
      i32.load offset=12
      local.set 6
      local.get 3
      i32.load offset=16
      local.set 11
    end
    local.get 1
    i32.load offset=28
    local.tee 3
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get 3
      i32.load offset=8
      local.set 3
      block (result i32)
        local.get 0
        local.get 3
        call $dom_set_click_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set 8
    local.get 4
    if (result i32)
      local.get 8
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get 0
      i32.const 0
      call $dom_clear_fn
    end
    local.get 1
    i32.load offset=32
    local.tee 3
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get 3
      i32.load offset=8
      local.set 3
      block (result i32)
        local.get 0
        local.get 3
        call $dom_set_input_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set 9
    local.get 5
    if (result i32)
      local.get 9
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get 0
      i32.const 1
      call $dom_clear_fn
    end
    local.get 1
    i32.load offset=36
    local.tee 3
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get 3
      i32.load offset=8
      local.set 3
      block (result i32)
        local.get 0
        local.get 3
        call $dom_set_keydown_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set 10
    local.get 7
    if (result i32)
      local.get 10
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get 0
      i32.const 2
      call $dom_clear_fn
    end
    local.get 1
    i32.load offset=40
    local.tee 3
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get 3
      i32.load offset=8
      local.set 3
      block (result i32)
        local.get 0
        local.get 3
        call $dom_set_submit_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set 7
    local.get 6
    if (result i32)
      local.get 7
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get 0
      i32.const 3
      call $dom_clear_fn
    end
    i32.const 0
    local.set 4
    local.get 1
    i32.load offset=44
    local.tee 3
    i32.load
    i32.const 1
    i32.eq
    if
      local.get 3
      i32.load offset=8
      local.set 6
      block
        block
          i32.const 0
          local.set 3
          block
            loop
              local.get 3
              local.get 6
              i32.load
              i32.lt_s
              i32.eqz
              br_if 1
              local.get 6
              local.set 5
              local.get 3
              local.get 5
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 3
                local.get 5
                call $__rt_trap
                i32.const -3
                i32.const 3
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 5
              i32.load offset=8
              local.get 3
              i32.const 4
              i32.mul
              i32.add
              i32.load
              local.set 5
              local.get 3
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 12
              local.get 12
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const 0
                i32.const 4
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 12
              i32.wrap_i64
              local.set 3
              local.get 0
              local.get 4
              local.get 5
              i32.load
              local.get 5
              i32.load offset=4
              local.get 5
              i32.load offset=8
              call $dom_set_event_fn
              local.get 4
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 12
              local.get 12
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const 0
                i32.const 5
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 12
              i32.wrap_i64
              local.set 4
              br 0
            end
          end
        end
      end
    else
      block
      end
    end
    local.get 11
    local.get 4
    i32.gt_s
    if
      local.get 0
      local.get 4
      call $dom_clear_events
    end
    i32.const 56
    call $f48
    local.tee 3
    local.get 0
    i32.store
    local.get 3
    local.get 1
    i32.load
    i32.store offset=4
    local.get 3
    local.get 1
    i32.load offset=4
    i32.store offset=8
    local.get 3
    local.get 1
    i32.load offset=8
    i32.store offset=12
    local.get 3
    local.get 1
    i32.load offset=12
    i32.store offset=16
    local.get 3
    local.get 1
    i32.load offset=16
    i32.store offset=20
    local.get 3
    local.get 1
    i32.load offset=20
    i32.store offset=24
    local.get 3
    local.get 2
    i32.store offset=28
    local.get 3
    local.get 8
    i32.store offset=32
    local.get 3
    local.get 9
    i32.store offset=36
    local.get 3
    local.get 10
    i32.store offset=40
    local.get 3
    local.get 7
    i32.store offset=44
    local.get 3
    local.get 4
    i32.store offset=48
    local.get 3
  )
  (func $ui_same_options (;20;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i64)
    local.get 0
    i32.load
    local.get 1
    i32.load
    i32.ne
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set 2
    block
      loop
        local.get 2
        local.get 0
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        local.get 2
        local.get 0
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 2
          local.get 0
          call $__rt_trap
          i32.const -3
          i32.const 6
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 0
        i32.load offset=8
        local.get 2
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set 3
        local.get 2
        local.get 1
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 2
          local.get 1
          call $__rt_trap
          i32.const -3
          i32.const 7
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 1
        i32.load offset=8
        local.get 2
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set 4
        local.get 3
        i32.load offset=8
        local.get 4
        i32.load offset=4
        call $f50
        i32.eqz
        if (result i32)
          i32.const 1
        else
          local.get 3
          i32.load offset=16
          local.get 4
          i32.load offset=12
          call $f50
          i32.eqz
        end
        if (result i32)
          i32.const 1
        else
          local.get 3
          i32.load offset=24
          local.get 4
          i32.load offset=20
          call $__rt_eq_LS0
          i32.eqz
        end
        if
          i32.const 0
          return
        end
        local.get 3
        i32.load offset=28
        local.get 4
        i32.load offset=24
        call $ui_same_options
        i32.eqz
        if
          i32.const 0
          return
        end
        local.get 2
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 5
        local.get 5
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 8
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 5
        i32.wrap_i64
        local.set 2
        br 0
      end
    end
    i32.const 1
  )
  (func $ui_mount_before (;21;) (type 6) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i64)
    local.get 0
    local.get 1
    i32.load
    call $dom_create_in
    local.set 3
    local.get 2
    i32.const 0
    i32.ne
    if
      local.get 0
      local.get 3
      local.get 2
      call $dom_insert_before
    else
      block
        local.get 0
        local.get 3
        call $dom_append
      end
    end
    local.get 1
    i32.load offset=8
    i32.const 1032
    call $f50
    i32.eqz
    if
      global.get $g1
      i32.const 13
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $f53
      end
      i32.const 16
      global.get $g1
      i32.add
      local.tee 0
      i32.const 6
      i32.store8
      global.get $g1
      i32.const 13
      i32.add
      global.set $g1
      local.get 0
      local.get 3
      i32.store offset=1
      local.get 0
      i32.const 1360
      i32.store offset=5
      local.get 0
      local.get 1
      i32.load offset=8
      i32.store offset=9
    end
    block
      local.get 1
      i32.load offset=20
      local.set 4
      i32.const 0
      local.set 0
      block
        loop
          local.get 0
          local.get 4
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 4
          local.set 2
          local.get 0
          local.get 2
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 0
            local.get 2
            call $__rt_trap
            i32.const -3
            i32.const 9
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 2
          i32.load offset=8
          local.get 0
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 5
          local.get 0
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 6
          local.get 6
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 10
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 6
          i32.wrap_i64
          local.set 0
          global.get $g1
          i32.const 13
          i32.add
          i32.const 1008
          i32.gt_s
          if
            call $f53
          end
          i32.const 16
          global.get $g1
          i32.add
          local.tee 2
          i32.const 6
          i32.store8
          global.get $g1
          i32.const 13
          i32.add
          global.set $g1
          local.get 2
          local.get 3
          i32.store offset=1
          local.get 2
          local.get 5
          i32.load
          i32.store offset=5
          local.get 2
          local.get 5
          i32.load offset=4
          i32.store offset=9
          br 0
        end
      end
    end
    local.get 1
    i32.load offset=24
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get 1
      i32.load offset=12
      i32.const 1032
      call $f50
      i32.eqz
    else
      i32.const 0
    end
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $f53
      end
      i32.const 16
      global.get $g1
      i32.add
      local.tee 0
      i32.const 1
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 0
      local.get 3
      i32.store offset=1
      local.get 0
      local.get 1
      i32.load offset=12
      i32.store offset=5
    end
    i32.const 12
    call $f48
    local.set 0
    i32.const 16
    call $f48
    local.set 2
    local.get 0
    i32.const 0
    i32.store
    local.get 0
    i32.const 4
    i32.store offset=4
    local.get 0
    local.get 2
    i32.store offset=8
    local.get 0
    local.set 4
    block
      local.get 1
      i32.load offset=24
      local.set 2
      i32.const 0
      local.set 0
      block
        loop
          local.get 0
          local.get 2
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 0
          local.get 2
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 0
            local.get 2
            call $__rt_trap
            i32.const -3
            i32.const 11
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 2
          i32.load offset=8
          local.get 0
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 5
          local.get 0
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 6
          local.get 6
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 12
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 6
          i32.wrap_i64
          local.set 0
          local.get 4
          local.get 3
          local.get 5
          i32.const 0
          call $ui_mount_before
          call $f52
          br 0
        end
      end
    end
    local.get 1
    i32.load offset=16
    i32.const 1032
    call $f50
    i32.eqz
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $f53
      end
      i32.const 16
      global.get $g1
      i32.add
      local.tee 0
      i32.const 10
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 0
      local.get 3
      i32.store offset=1
      local.get 0
      local.get 1
      i32.load offset=16
      i32.store offset=5
    end
    local.get 3
    local.get 1
    local.get 4
    i32.const 1036
    return_call $ui_mounted
  )
  (func $ui_unmount (;22;) (type 4) (param i32)
    (local i32) (local i32) (local i32) (local i64)
    block
      local.get 0
      i32.load offset=28
      local.set 2
      i32.const 0
      local.set 1
      block
        loop
          local.get 1
          local.get 2
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 1
          local.get 2
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 1
            local.get 2
            call $__rt_trap
            i32.const -3
            i32.const 13
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 2
          i32.load offset=8
          local.get 1
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 3
          local.get 1
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 4
          local.get 4
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 14
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 4
          i32.wrap_i64
          local.set 1
          local.get 3
          call $ui_unmount
          br 0
        end
      end
    end
    local.get 0
    i32.load
    call $dom_remove
  )
  (func $ui_key_hash (;23;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i64)
    i32.const 7
    local.set 2
    i32.const 0
    local.set 1
    block
      loop
        local.get 1
        local.get 0
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        local.get 2
        i64.extend_i32_s
        i64.const 31
        i64.mul
        local.tee 3
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 15
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        local.get 0
        local.get 1
        i32.add
        i32.load8_u offset=4
        i64.extend_i32_s
        i64.add
        local.tee 3
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 16
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 3
        i32.wrap_i64
        i32.const 1000003
        i32.rem_s
        local.set 2
        local.get 1
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 3
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 17
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 3
        i32.wrap_i64
        local.set 1
        br 0
      end
    end
    local.get 2
  )
  (func $ui_index_keys (;24;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i64)
    i32.const 12
    call $f48
    local.set 4
    i32.const 16
    call $f48
    local.set 2
    local.get 4
    i32.const 0
    i32.store
    local.get 4
    i32.const 4
    i32.store offset=4
    local.get 4
    local.get 2
    i32.store offset=8
    local.get 0
    i32.load
    i64.extend_i32_s
    i64.const 2
    i64.mul
    local.tee 7
    local.get 7
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const 0
      i32.const 18
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 7
    i32.wrap_i64
    i64.extend_i32_s
    i64.const 1
    i64.add
    local.tee 7
    local.get 7
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const 0
      i32.const 18
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 7
    i32.wrap_i64
    local.set 5
    i32.const 0
    local.set 2
    block
      loop
        local.get 2
        local.get 5
        i32.lt_s
        i32.eqz
        br_if 1
        local.get 4
        i32.const -1
        call $f52
        local.get 2
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 7
        local.get 7
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 19
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 7
        i32.wrap_i64
        local.set 2
        br 0
      end
    end
    block
      local.get 0
      local.set 3
      i32.const 0
      local.set 2
      block
        loop
          local.get 2
          local.get 3
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 2
          local.get 3
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 3
            call $__rt_trap
            i32.const -3
            i32.const 20
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 3
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          drop
          local.get 2
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 7
          local.get 7
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 21
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 7
          i32.wrap_i64
          local.set 2
          local.get 1
          i32.const -1
          call $f52
          br 0
        end
      end
    end
    local.get 0
    i32.load
    local.set 2
    block
      loop
        local.get 2
        i32.const 0
        i32.gt_s
        i32.eqz
        br_if 1
        local.get 2
        i64.extend_i32_s
        i64.const 1
        i64.sub
        local.tee 7
        local.get 7
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 22
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 7
        i32.wrap_i64
        local.tee 2
        local.get 0
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 2
          local.get 0
          call $__rt_trap
          i32.const -3
          i32.const 23
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 0
        i32.load offset=8
        local.get 2
        i32.const 4
        i32.mul
        i32.add
        i32.load
        i32.load offset=8
        call $ui_key_hash
        local.set 3
        local.get 5
        i32.eqz
        if
          i32.const 0
          i32.const 24
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 3
        local.get 5
        i32.rem_s
        local.tee 3
        local.get 4
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 3
          local.get 4
          call $__rt_trap
          i32.const -3
          i32.const 25
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 4
        i32.load offset=8
        local.get 3
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set 6
        local.get 2
        local.get 1
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 2
          local.get 1
          call $__rt_trap
          i32.const -3
          i32.const 26
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 1
        i32.load offset=8
        local.get 2
        i32.const 4
        i32.mul
        i32.add
        local.get 6
        i32.store
        local.get 3
        local.get 4
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 3
          local.get 4
          call $__rt_trap
          i32.const -3
          i32.const 27
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 4
        i32.load offset=8
        local.get 3
        i32.const 4
        i32.mul
        i32.add
        local.get 2
        i32.store
        br 0
      end
    end
    local.get 4
  )
  (func $ui_patch_same (;25;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64)
    local.get 0
    i32.load
    local.set 10
    local.get 0
    i32.load offset=12
    local.get 1
    i32.load offset=8
    call $f50
    i32.eqz
    if
      local.get 1
      i32.load offset=8
      i32.const 1032
      call $f50
      if
        global.get $g1
        i32.const 9
        i32.add
        i32.const 1008
        i32.gt_s
        if
          call $f53
        end
        i32.const 16
        global.get $g1
        i32.add
        local.tee 2
        i32.const 9
        i32.store8
        global.get $g1
        i32.const 9
        i32.add
        global.set $g1
        local.get 2
        local.get 10
        i32.store offset=1
        local.get 2
        i32.const 1360
        i32.store offset=5
      else
        block
          global.get $g1
          i32.const 13
          i32.add
          i32.const 1008
          i32.gt_s
          if
            call $f53
          end
          i32.const 16
          global.get $g1
          i32.add
          local.tee 2
          i32.const 6
          i32.store8
          global.get $g1
          i32.const 13
          i32.add
          global.set $g1
          local.get 2
          local.get 10
          i32.store offset=1
          local.get 2
          i32.const 1360
          i32.store offset=5
          local.get 2
          local.get 1
          i32.load offset=8
          i32.store offset=9
        end
      end
    end
    block
      local.get 0
      i32.load offset=24
      local.set 4
      i32.const 0
      local.set 2
      block
        loop
          local.get 2
          local.get 4
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 2
          local.get 4
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 4
            call $__rt_trap
            i32.const -3
            i32.const 28
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 4
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 5
          local.get 2
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 29
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set 2
          local.get 1
          i32.load offset=20
          local.get 5
          i32.load
          call $ui_find_attr
          i32.load
          i32.const 1
          i32.eq
          if
            block
            end
          else
            global.get $g1
            i32.const 9
            i32.add
            i32.const 1008
            i32.gt_s
            if
              call $f53
            end
            i32.const 16
            global.get $g1
            i32.add
            local.tee 3
            i32.const 9
            i32.store8
            global.get $g1
            i32.const 9
            i32.add
            global.set $g1
            local.get 3
            local.get 10
            i32.store offset=1
            local.get 3
            local.get 5
            i32.load
            i32.store offset=5
          end
          br 0
        end
      end
    end
    block
      local.get 1
      i32.load offset=20
      local.set 3
      i32.const 0
      local.set 2
      block
        loop
          local.get 2
          local.get 3
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 3
          local.set 4
          local.get 2
          local.get 4
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 4
            call $__rt_trap
            i32.const -3
            i32.const 30
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 4
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 4
          local.get 2
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 31
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set 2
          local.get 0
          i32.load offset=24
          local.get 4
          i32.load
          call $ui_find_attr
          local.tee 5
          i32.load
          i32.const 1
          i32.eq
          if (result i32)
            local.get 5
            i32.load offset=8
            local.get 4
            i32.load offset=4
            call $f50
            i32.eqz
          else
            i32.const 1
          end
          if
            global.get $g1
            i32.const 13
            i32.add
            i32.const 1008
            i32.gt_s
            if
              call $f53
            end
            i32.const 16
            global.get $g1
            i32.add
            local.tee 5
            i32.const 6
            i32.store8
            global.get $g1
            i32.const 13
            i32.add
            global.set $g1
            local.get 5
            local.get 10
            i32.store offset=1
            local.get 5
            local.get 4
            i32.load
            i32.store offset=5
            local.get 5
            local.get 4
            i32.load offset=4
            i32.store offset=9
          end
          br 0
        end
      end
    end
    local.get 0
    i32.load offset=28
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get 0
      i32.load offset=16
    else
      block (result i32)
        i32.const 1032
      end
    end
    local.set 4
    local.get 1
    i32.load offset=24
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get 1
      i32.load offset=12
    else
      block (result i32)
        i32.const 1032
      end
    end
    local.set 2
    local.get 4
    local.get 2
    call $f50
    i32.eqz
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $f53
      end
      i32.const 16
      global.get $g1
      i32.add
      local.tee 4
      i32.const 1
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 4
      local.get 10
      i32.store offset=1
      local.get 4
      local.get 2
      i32.store offset=5
      local.get 1
      i32.load offset=24
      i32.load
      i32.const 0
      i32.gt_s
      if
        call $f53
      end
    end
    i32.const 0
    local.set 2
    block
      local.get 0
      i32.load offset=28
      local.set 5
      i32.const 0
      local.set 4
      block
        loop
          local.get 4
          local.get 5
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 4
          local.get 5
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 4
            local.get 5
            call $__rt_trap
            i32.const -3
            i32.const 32
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 5
          i32.load offset=8
          local.get 4
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 3
          local.get 4
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 33
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set 4
          local.get 3
          i32.load offset=8
          i32.const 1032
          call $f50
          i32.eqz
          if
            i32.const 1
            local.set 2
            br 2
          end
          br 0
        end
      end
    end
    local.get 2
    i32.eqz
    if
      block
        local.get 1
        i32.load offset=24
        local.set 5
        i32.const 0
        local.set 4
        block
          loop
            local.get 4
            local.get 5
            i32.load
            i32.lt_s
            i32.eqz
            br_if 1
            local.get 4
            local.get 5
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 4
              local.get 5
              call $__rt_trap
              i32.const -3
              i32.const 34
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 5
            i32.load offset=8
            local.get 4
            i32.const 4
            i32.mul
            i32.add
            i32.load
            local.set 3
            local.get 4
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 16
            local.get 16
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const 0
              i32.const 35
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 16
            i32.wrap_i64
            local.set 4
            local.get 3
            i32.load offset=4
            i32.const 1032
            call $f50
            i32.eqz
            if
              i32.const 1
              local.set 2
              br 2
            end
            br 0
          end
        end
      end
    end
    local.get 0
    i32.load offset=28
    i32.load
    local.set 4
    local.get 1
    i32.load offset=24
    i32.load
    local.set 5
    i32.const 12
    call $f48
    local.set 11
    i32.const 16
    call $f48
    local.set 3
    local.get 11
    i32.const 0
    i32.store
    local.get 11
    i32.const 4
    i32.store offset=4
    local.get 11
    local.get 3
    i32.store offset=8
    local.get 2
    i32.eqz
    if
      local.get 4
      local.get 5
      i32.lt_s
      if (result i32)
        local.get 4
      else
        block (result i32)
          local.get 5
        end
      end
      local.set 6
      i32.const 0
      local.set 2
      block
        loop
          local.get 2
          local.get 6
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 11
          local.get 10
          local.get 0
          i32.load offset=28
          local.set 3
          local.get 2
          local.get 3
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 3
            call $__rt_trap
            i32.const -3
            i32.const 36
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 3
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.get 1
          i32.load offset=24
          local.set 3
          local.get 2
          local.get 3
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 3
            call $__rt_trap
            i32.const -3
            i32.const 37
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 3
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          call $ui_patch
          call $f52
          local.get 2
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 38
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set 2
          br 0
        end
      end
      block
        loop
          local.get 2
          local.get 5
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 11
          local.get 10
          local.get 1
          i32.load offset=24
          local.set 3
          local.get 2
          local.get 3
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 3
            call $__rt_trap
            i32.const -3
            i32.const 39
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 3
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          i32.const 0
          call $ui_mount_before
          call $f52
          local.get 2
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 40
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set 2
          br 0
        end
      end
      block
        loop
          local.get 5
          local.get 4
          i32.lt_s
          i32.eqz
          br_if 1
          local.get 0
          i32.load offset=28
          local.set 2
          local.get 5
          local.get 2
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 5
            local.get 2
            call $__rt_trap
            i32.const -3
            i32.const 41
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 2
          i32.load offset=8
          local.get 5
          i32.const 4
          i32.mul
          i32.add
          i32.load
          call $ui_unmount
          local.get 5
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const 0
            i32.const 42
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set 5
          br 0
        end
      end
    else
      block
        i32.const 12
        call $f48
        local.set 6
        i32.const 16
        call $f48
        local.set 2
        local.get 6
        i32.const 0
        i32.store
        local.get 6
        i32.const 4
        i32.store offset=4
        local.get 6
        local.get 2
        i32.store offset=8
        i32.const 0
        local.set 2
        block
          loop
            local.get 2
            local.get 4
            i32.lt_s
            i32.eqz
            br_if 1
            local.get 6
            i32.const 0
            call $f52
            local.get 2
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 16
            local.get 16
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const 0
              i32.const 43
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 16
            i32.wrap_i64
            local.set 2
            br 0
          end
        end
        i32.const 12
        call $f48
        local.set 2
        i32.const 16
        call $f48
        local.set 3
        local.get 2
        i32.const 0
        i32.store
        local.get 2
        i32.const 4
        i32.store offset=4
        local.get 2
        local.get 3
        i32.store offset=8
        local.get 2
        local.set 14
        i32.const 0
        local.set 2
        i32.const 12
        call $f48
        local.set 8
        i32.const 16
        call $f48
        local.set 3
        local.get 8
        i32.const 0
        i32.store
        local.get 8
        i32.const 4
        i32.store offset=4
        local.get 8
        local.get 3
        i32.store offset=8
        i32.const 12
        call $f48
        local.set 3
        i32.const 16
        call $f48
        local.set 7
        local.get 3
        i32.const 0
        i32.store
        local.get 3
        i32.const 4
        i32.store offset=4
        local.get 3
        local.get 7
        i32.store offset=8
        local.get 3
        local.set 15
        i32.const 0
        local.set 13
        block
          loop
            local.get 13
            local.get 5
            i32.lt_s
            i32.eqz
            br_if 1
            local.get 1
            i32.load offset=24
            local.set 3
            local.get 13
            local.get 3
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 13
              local.get 3
              call $__rt_trap
              i32.const -3
              i32.const 44
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 3
            i32.load offset=8
            local.get 13
            i32.const 4
            i32.mul
            i32.add
            i32.load
            local.set 12
            block
              loop
                local.get 2
                local.get 4
                i32.lt_s
                if (result i32)
                  local.get 2
                  local.get 6
                  i32.load
                  i32.ge_u
                  if
                    i32.const -4
                    local.get 2
                    local.get 6
                    call $__rt_trap
                    i32.const -3
                    i32.const 45
                    i32.const 0
                    call $__rt_trap
                    unreachable
                  end
                  local.get 6
                  i32.load offset=8
                  local.get 2
                  i32.const 4
                  i32.mul
                  i32.add
                  i32.load
                else
                  i32.const 0
                end
                i32.eqz
                br_if 1
                local.get 2
                i64.extend_i32_s
                i64.const 1
                i64.add
                local.tee 16
                local.get 16
                i32.wrap_i64
                i64.extend_i32_s
                i64.ne
                if
                  i32.const 0
                  i32.const 46
                  i32.const 0
                  call $__rt_trap
                  unreachable
                end
                local.get 16
                i32.wrap_i64
                local.set 2
                br 0
              end
            end
            i32.const -1
            local.set 7
            local.get 2
            local.get 4
            i32.lt_s
            if
              block (result i32)
                local.get 0
                i32.load offset=28
                local.set 3
                local.get 2
                local.get 3
                i32.load
                i32.ge_u
                if
                  i32.const -4
                  local.get 2
                  local.get 3
                  call $__rt_trap
                  i32.const -3
                  i32.const 47
                  i32.const 0
                  call $__rt_trap
                  unreachable
                end
                local.get 3
                i32.load offset=8
                local.get 2
                i32.const 4
                i32.mul
                i32.add
                i32.load
                local.tee 3
                i32.load offset=8
                local.get 12
                i32.load offset=4
                call $f50
                if (result i32)
                  local.get 3
                  i32.load offset=4
                  local.get 12
                  i32.load
                  call $f50
                else
                  i32.const 0
                end
              end
              if
                local.get 2
                local.set 7
              else
                block
                  local.get 8
                  i32.load
                  i32.const 0
                  i32.eq
                  if
                    local.get 0
                    i32.load offset=28
                    local.get 15
                    call $ui_index_keys
                    local.set 8
                  end
                  local.get 12
                  i32.load offset=4
                  call $ui_key_hash
                  local.set 3
                  local.get 8
                  i32.load
                  local.tee 9
                  i32.eqz
                  if
                    i32.const 0
                    i32.const 48
                    i32.const 0
                    call $__rt_trap
                    unreachable
                  end
                  local.get 3
                  local.get 9
                  i32.rem_s
                  local.tee 3
                  local.get 8
                  i32.load
                  i32.ge_u
                  if
                    i32.const -4
                    local.get 3
                    local.get 8
                    call $__rt_trap
                    i32.const -3
                    i32.const 49
                    i32.const 0
                    call $__rt_trap
                    unreachable
                  end
                  local.get 8
                  i32.load offset=8
                  local.get 3
                  i32.const 4
                  i32.mul
                  i32.add
                  i32.load
                  local.set 3
                  block
                    loop
                      local.get 3
                      i32.const 0
                      i32.ge_s
                      i32.eqz
                      br_if 1
                      local.get 3
                      local.get 6
                      i32.load
                      i32.ge_u
                      if
                        i32.const -4
                        local.get 3
                        local.get 6
                        call $__rt_trap
                        i32.const -3
                        i32.const 50
                        i32.const 0
                        call $__rt_trap
                        unreachable
                      end
                      local.get 6
                      i32.load offset=8
                      local.get 3
                      i32.const 4
                      i32.mul
                      i32.add
                      i32.load
                      i32.eqz
                      if (result i32)
                        block (result i32)
                          local.get 0
                          i32.load offset=28
                          local.set 9
                          local.get 3
                          local.get 9
                          i32.load
                          i32.ge_u
                          if
                            i32.const -4
                            local.get 3
                            local.get 9
                            call $__rt_trap
                            i32.const -3
                            i32.const 51
                            i32.const 0
                            call $__rt_trap
                            unreachable
                          end
                          local.get 9
                          i32.load offset=8
                          local.get 3
                          i32.const 4
                          i32.mul
                          i32.add
                          i32.load
                          local.tee 9
                          i32.load offset=8
                          local.get 12
                          i32.load offset=4
                          call $f50
                          if (result i32)
                            local.get 9
                            i32.load offset=4
                            local.get 12
                            i32.load
                            call $f50
                          else
                            i32.const 0
                          end
                        end
                      else
                        i32.const 0
                      end
                      if
                        local.get 3
                        local.set 7
                        br 2
                      end
                      local.get 15
                      local.set 9
                      local.get 3
                      local.get 9
                      i32.load
                      i32.ge_u
                      if
                        i32.const -4
                        local.get 3
                        local.get 9
                        call $__rt_trap
                        i32.const -3
                        i32.const 52
                        i32.const 0
                        call $__rt_trap
                        unreachable
                      end
                      local.get 9
                      i32.load offset=8
                      local.get 3
                      i32.const 4
                      i32.mul
                      i32.add
                      i32.load
                      local.set 3
                      br 0
                    end
                  end
                end
              end
            end
            local.get 7
            i32.const 0
            i32.ge_s
            if
              i32.const 1
              local.set 3
              local.get 7
              local.get 6
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 7
                local.get 6
                call $__rt_trap
                i32.const -3
                i32.const 53
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 6
              i32.load offset=8
              local.get 7
              i32.const 4
              i32.mul
              i32.add
              local.get 3
              i32.store
            end
            local.get 14
            local.get 7
            call $f52
            local.get 13
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 16
            local.get 16
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const 0
              i32.const 54
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 16
            i32.wrap_i64
            local.set 13
            br 0
          end
        end
        i32.const 0
        local.set 2
        block
          loop
            local.get 2
            local.get 4
            i32.lt_s
            i32.eqz
            br_if 1
            local.get 2
            local.get 6
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 2
              local.get 6
              call $__rt_trap
              i32.const -3
              i32.const 55
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 6
            i32.load offset=8
            local.get 2
            i32.const 4
            i32.mul
            i32.add
            i32.load
            i32.eqz
            if
              local.get 0
              i32.load offset=28
              local.set 3
              local.get 2
              local.get 3
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 2
                local.get 3
                call $__rt_trap
                i32.const -3
                i32.const 56
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 3
              i32.load offset=8
              local.get 2
              i32.const 4
              i32.mul
              i32.add
              i32.load
              call $ui_unmount
            end
            local.get 2
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 16
            local.get 16
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const 0
              i32.const 57
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 16
            i32.wrap_i64
            local.set 2
            br 0
          end
        end
        i32.const 12
        call $f48
        local.set 2
        i32.const 16
        call $f48
        local.set 3
        local.get 2
        i32.const 0
        i32.store
        local.get 2
        i32.const 4
        i32.store offset=4
        local.get 2
        local.get 3
        i32.store offset=8
        local.get 2
        local.set 3
        i32.const 0
        local.set 2
        local.get 4
        local.set 7
        block
          loop
            local.get 5
            i32.const 0
            i32.gt_s
            i32.eqz
            br_if 1
            local.get 5
            i64.extend_i32_s
            i64.const 1
            i64.sub
            local.tee 16
            local.get 16
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const 0
              i32.const 58
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 16
            i32.wrap_i64
            local.set 5
            local.get 14
            local.set 4
            local.get 5
            local.get 4
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 5
              local.get 4
              call $__rt_trap
              i32.const -3
              i32.const 59
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 4
            i32.load offset=8
            local.get 5
            i32.const 4
            i32.mul
            i32.add
            i32.load
            local.tee 4
            i32.const 0
            i32.ge_s
            if (result i32)
              local.get 0
              i32.load offset=28
              local.set 6
              local.get 4
              local.get 6
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 4
                local.get 6
                call $__rt_trap
                i32.const -3
                i32.const 60
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 6
              i32.load offset=8
              local.get 4
              i32.const 4
              i32.mul
              i32.add
              i32.load
              local.get 1
              i32.load offset=24
              local.set 6
              local.get 5
              local.get 6
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 5
                local.get 6
                call $__rt_trap
                i32.const -3
                i32.const 61
                i32.const 0
                call $__rt_trap
                unreachable
              end
              local.get 6
              i32.load offset=8
              local.get 5
              i32.const 4
              i32.mul
              i32.add
              i32.load
              call $ui_patch_same
              local.set 6
              local.get 4
              local.get 7
              i32.lt_s
              if
                local.get 4
                local.set 7
              else
                block
                  local.get 10
                  local.get 6
                  i32.load
                  local.get 2
                  call $dom_insert_before
                end
              end
              local.get 6
            else
              block (result i32)
                local.get 10
                local.get 1
                i32.load offset=24
                local.set 4
                local.get 5
                local.get 4
                i32.load
                i32.ge_u
                if
                  i32.const -4
                  local.get 5
                  local.get 4
                  call $__rt_trap
                  i32.const -3
                  i32.const 62
                  i32.const 0
                  call $__rt_trap
                  unreachable
                end
                local.get 4
                i32.load offset=8
                local.get 5
                i32.const 4
                i32.mul
                i32.add
                i32.load
                local.get 2
                call $ui_mount_before
              end
            end
            local.set 2
            local.get 3
            local.get 2
            call $f52
            local.get 2
            i32.load
            local.set 2
            br 0
          end
        end
        local.get 3
        i32.load
        local.set 2
        block
          loop
            local.get 2
            i32.const 0
            i32.gt_s
            i32.eqz
            br_if 1
            local.get 2
            i64.extend_i32_s
            i64.const 1
            i64.sub
            local.tee 16
            local.get 16
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const 0
              i32.const 63
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 16
            i32.wrap_i64
            local.set 2
            local.get 11
            local.get 2
            local.get 3
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 2
              local.get 3
              call $__rt_trap
              i32.const -3
              i32.const 64
              i32.const 0
              call $__rt_trap
              unreachable
            end
            local.get 3
            i32.load offset=8
            local.get 2
            i32.const 4
            i32.mul
            i32.add
            i32.load
            call $f52
            br 0
          end
        end
      end
    end
    local.get 1
    i32.load
    i32.const 1372
    call $f50
    if (result i32)
      local.get 1
      i32.load offset=16
      i32.const 1032
      call $f50
      i32.eqz
    else
      i32.const 0
    end
    if (result i32)
      local.get 0
      i32.load offset=28
      local.get 1
      i32.load offset=24
      call $ui_same_options
      i32.eqz
    else
      i32.const 0
    end
    local.set 2
    local.get 0
    i32.load offset=20
    local.get 1
    i32.load offset=16
    call $f50
    i32.eqz
    if (result i32)
      i32.const 1
    else
      local.get 2
    end
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $f53
      end
      i32.const 16
      global.get $g1
      i32.add
      local.tee 2
      i32.const 10
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 2
      local.get 10
      i32.store offset=1
      local.get 2
      local.get 1
      i32.load offset=16
      i32.store offset=5
    end
    local.get 10
    local.get 1
    local.get 11
    i32.const 16
    call $f48
    local.tee 1
    i32.const 1
    i32.store
    local.get 1
    local.get 0
    i32.store offset=8
    local.get 1
    return_call $ui_mounted
  )
  (func $ui_patch (;26;) (type 6) (param i32) (param i32) (param i32) (result i32)
    local.get 1
    i32.load offset=4
    local.get 2
    i32.load
    call $f50
    i32.eqz
    if (result i32)
      i32.const 1
    else
      local.get 1
      i32.load offset=8
      local.get 2
      i32.load offset=4
      call $f50
      i32.eqz
    end
    if
      local.get 0
      local.get 2
      local.get 1
      i32.load
      call $ui_mount_before
      local.set 0
      local.get 1
      call $ui_unmount
      local.get 0
      return
    end
    local.get 1
    local.get 2
    return_call $ui_patch_same
  )
  (func $ui_render (;27;) (type 6) (param i32) (param i32) (param i32) (result i32)
    i32.const 0
    global.set $g1
    local.get 1
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get 1
      i32.load offset=8
      local.set 1
      local.get 0
      local.get 1
      local.get 2
      call $ui_patch
    else
      block (result i32)
        local.get 0
        local.get 2
        i32.const 0
        call $ui_mount_before
      end
    end
    local.set 0
    call $f53
    local.get 0
  )
  (func $app_clear (;28;) (type 4) (param i32)
    (local i32)
    i32.const 0
    global.set $g1
    global.get $g1
    i32.const 5
    i32.add
    i32.const 1008
    i32.gt_s
    if
      call $f53
    end
    i32.const 16
    global.get $g1
    i32.add
    local.tee 1
    i32.const 7
    i32.store8
    global.get $g1
    i32.const 5
    i32.add
    global.set $g1
    local.get 1
    local.get 0
    i32.store offset=1
    call $f53
  )
  (func $fib (;29;) (type 0) (param i32) (result i32)
    (local i64)
    local.get 0
    i32.const 1
    i32.le_s
    if (result i32)
      local.get 0
    else
      block (result i32)
        local.get 0
        i64.extend_i32_s
        i64.const 1
        i64.sub
        local.tee 1
        local.get 1
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 65
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 1
        i32.wrap_i64
        call $fib
        i64.extend_i32_s
        local.get 0
        i64.extend_i32_s
        i64.const 2
        i64.sub
        local.tee 1
        local.get 1
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 66
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 1
        i32.wrap_i64
        call $fib
        i64.extend_i32_s
        i64.add
        local.tee 1
        local.get 1
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 67
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 1
        i32.wrap_i64
      end
    end
  )
  (func $metric (;30;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32)
    i32.const 1384
    i32.const 1392
    i32.const 12
    call $f48
    local.set 2
    i32.const 16
    call $f48
    local.set 3
    local.get 2
    i32.const 2
    i32.store
    local.get 2
    i32.const 4
    i32.store offset=4
    local.get 2
    local.get 3
    i32.store offset=8
    local.get 3
    i32.const 1384
    i32.const 1404
    local.get 0
    call $ui_leaf
    i32.store
    local.get 3
    i32.const 1384
    i32.const 1416
    local.get 1
    call $f51
    call $ui_leaf
    i32.store offset=4
    local.get 2
    return_call $ui_el
  )
  (func $view (;31;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32)
    i32.const 1428
    i32.const 1032
    i32.const 12
    call $f48
    local.set 4
    i32.const 16
    call $f48
    local.set 2
    local.get 4
    i32.const 3
    i32.store
    local.get 4
    i32.const 4
    i32.store offset=4
    local.get 4
    local.get 2
    i32.store offset=8
    local.get 2
    i32.const 1436
    i32.const 1032
    i32.const 1444
    call $ui_leaf
    i32.store
    local.get 2
    i32.const 1384
    i32.const 1488
    i32.const 12
    call $f48
    local.set 3
    i32.const 16
    call $f48
    local.set 5
    local.get 3
    i32.const 2
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 5
    i32.store offset=8
    local.get 5
    i32.const 1500
    local.get 0
    call $metric
    i32.store
    local.get 5
    i32.const 1512
    local.get 0
    call $fib
    call $metric
    i32.store offset=4
    local.get 3
    call $ui_el
    i32.store offset=4
    local.get 2
    i32.const 1384
    i32.const 1532
    i32.const 12
    call $f48
    local.set 0
    i32.const 16
    call $f48
    local.set 2
    local.get 0
    i32.const 2
    i32.store
    local.get 0
    i32.const 4
    i32.store offset=4
    local.get 0
    local.get 2
    i32.store offset=8
    local.get 2
    i32.const 1032
    i32.const 1544
    i32.const 8
    call $f48
    local.tee 3
    i32.const 0
    i32.store
    local.get 3
    local.get 1
    i32.store offset=4
    local.get 3
    call $ui_btn
    i32.store
    local.get 2
    i32.const 1560
    i32.const 1576
    i32.const 8
    call $f48
    local.tee 2
    i32.const 1
    i32.store
    local.get 2
    local.get 1
    i32.store offset=4
    local.get 2
    call $ui_btn
    i32.store offset=4
    local.get 0
    call $ui_el
    i32.store offset=8
    local.get 4
    return_call $ui_el
  )
  (func $init (;32;) (type 8)
    (local i32) (local i32) (local i32) (local i32)
    block (result i32)
      i32.const 1592
      local.set 0
      i32.const 0
      local.set 3
      i32.const 8
      call $f48
      local.tee 1
      i32.const 2
      i32.store
      i32.const 8
      call $f48
      local.tee 2
      i32.const 3
      i32.store
      local.get 0
      local.get 3
      local.get 1
      local.get 2
      i32.const 8
      call $f48
      local.tee 0
      i32.const 4
      i32.store
      local.get 0
      call $app_run_fx__i32_E0
    end
    drop
  )
  (func $__rt_eq_LS0 (;33;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i64)
    local.get 0
    i32.load
    local.get 1
    i32.load
    i32.ne
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set 2
    block
      loop
        local.get 2
        local.get 0
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        block (result i32)
          local.get 2
          local.get 0
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 0
            call $__rt_trap
            i32.const -3
            i32.const 68
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 0
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 3
          local.get 2
          local.get 1
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 2
            local.get 1
            call $__rt_trap
            i32.const -3
            i32.const 68
            i32.const 0
            call $__rt_trap
            unreachable
          end
          local.get 1
          i32.load offset=8
          local.get 2
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set 4
          local.get 3
          i32.load
          local.get 4
          i32.load
          call $f50
          if (result i32)
            local.get 3
            i32.load offset=4
            local.get 4
            i32.load offset=4
            call $f50
          else
            i32.const 0
          end
        end
        i32.eqz
        if
          i32.const 0
          return
        end
        local.get 2
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 5
        local.get 5
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 69
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 5
        i32.wrap_i64
        local.set 2
        br 0
      end
    end
    i32.const 1
  )
  (func $__rt_lambda_95 (;34;) (type 4) (param i32)
    (local i32)
    local.get 0
    i32.load offset=4
    local.tee 0
    i32.const 8
    call $f48
    local.tee 1
    i32.const 0
    i32.store
    local.get 1
    local.get 0
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_96 (;35;) (type 4) (param i32)
    (local i32)
    local.get 0
    i32.load offset=4
    local.tee 0
    i32.const 8
    call $f48
    local.tee 1
    i32.const 1
    i32.store
    local.get 1
    local.get 0
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_wrap_80 (;36;) (type 6) (param i32) (param i32) (param i32) (result i32)
    (local i64)
    block (result i32)
      local.get 2
      i32.load
      i32.const 0
      i32.eq
      if (result i32)
        local.get 1
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 3
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const 0
          i32.const 70
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 3
        i32.wrap_i64
      else
        i32.const 0
      end
    end
  )
  (func $__rt_wrap_82 (;37;) (type 6) (param i32) (param i32) (param i32) (result i32)
    local.get 1
    local.get 2
    return_call $view
  )
  (func $__rt_lambda_100 (;38;) (type 9) (param i32) (param i32) (param i32) (param i32)
    block
    end
  )
  (func $app_run_fx__i32_E0 (;39;) (type 10) (param i32) (param i32) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    i32.const 1036
    local.set 7
    i32.const 24
    call $f48
    local.tee 5
    local.get 0
    call $dom_query
    i32.store
    local.get 5
    i32.const 12
    call $f48
    local.set 0
    i32.const 16
    call $f48
    local.set 6
    local.get 0
    i32.const 1
    i32.store
    local.get 0
    i32.const 4
    i32.store offset=4
    local.get 0
    local.get 6
    i32.store offset=8
    local.get 6
    local.get 1
    i32.store
    local.get 0
    i32.store offset=4
    local.get 5
    i32.const 12
    call $f48
    local.set 0
    i32.const 16
    call $f48
    local.set 6
    local.get 0
    i32.const 1
    i32.store
    local.get 0
    i32.const 4
    i32.store offset=4
    local.get 0
    local.get 6
    i32.store offset=8
    local.get 6
    local.get 7
    i32.store
    local.get 0
    i32.store offset=8
    local.get 5
    local.get 2
    i32.store offset=12
    local.get 5
    local.get 3
    i32.store offset=16
    local.get 5
    local.get 4
    i32.store offset=20
    i32.const 8
    call $f48
    local.tee 0
    i32.const 5
    i32.store
    local.get 0
    local.get 5
    i32.store offset=4
    local.get 5
    local.get 1
    local.get 0
    call $app_draw__i32_E0
    local.get 0
  )
  (func $__rt_lambda_102 (;40;) (type 2) (param i32) (param i32)
    local.get 0
    i32.load offset=4
    local.get 1
    return_call $app_step__i32_E0
  )
  (func $app_step__i32_E0 (;41;) (type 2) (param i32) (param i32)
    (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load offset=12
    local.set 2
    local.get 0
    i32.load offset=20
    local.set 6
    i32.const 8
    call $f48
    local.tee 5
    i32.const 6
    i32.store
    local.get 5
    local.get 0
    i32.store offset=4
    local.get 2
    local.tee 4
    local.get 0
    i32.load offset=4
    local.set 2
    i32.const 0
    local.tee 3
    local.get 2
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 3
      local.get 2
      call $__rt_trap
      i32.const -3
      i32.const 71
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 2
    i32.load offset=8
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get 1
    local.get 4
    i32.load
    call_indirect (type 6)
    local.set 4
    local.get 0
    i32.load offset=8
    local.set 2
    i32.const 0
    local.tee 3
    local.get 2
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 3
      local.get 2
      call $__rt_trap
      i32.const -3
      i32.const 72
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 2
    i32.load offset=8
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    i32.load
    i32.load
    i32.const 0
    i32.eq
    if
      local.get 0
      i32.load
      call $app_clear
    else
      block
      end
    end
    local.get 0
    local.get 4
    local.get 5
    call $app_draw__i32_E0
    local.get 0
    i32.load offset=4
    local.set 2
    i32.const 0
    local.tee 3
    local.get 2
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 3
      local.get 2
      call $__rt_trap
      i32.const -3
      i32.const 73
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 2
    i32.load offset=8
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    local.get 4
    i32.store
    local.get 6
    local.get 0
    i32.load offset=4
    local.set 0
    i32.const 0
    local.tee 2
    local.get 0
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 2
      local.get 0
      call $__rt_trap
      i32.const -3
      i32.const 74
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 0
    i32.load offset=8
    local.get 2
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get 1
    local.get 5
    local.get 6
    i32.load
    return_call_indirect (type 9)
  )
  (func $app_draw__i32_E0 (;42;) (type 3) (param i32) (param i32) (param i32)
    (local i32)
    local.get 0
    i32.load offset=16
    local.tee 3
    local.get 1
    local.get 2
    local.get 3
    i32.load
    call_indirect (type 6)
    local.set 3
    i32.const 16
    call $f48
    local.tee 1
    i32.const 7
    i32.store
    local.get 1
    local.get 0
    i32.store offset=4
    local.get 1
    local.get 3
    i32.store offset=8
    local.get 1
    i32.const 16
    call $f48
    local.tee 1
    i32.const 8
    i32.store
    local.get 1
    local.get 0
    i32.store offset=4
    local.get 1
    local.get 2
    i32.store offset=8
    local.get 1
    i32.const 16
    call $f48
    local.tee 1
    i32.const 9
    i32.store
    local.get 1
    local.get 0
    i32.store offset=4
    local.get 1
    local.get 2
    i32.store offset=8
    local.get 1
    call $app_try
  )
  (func $__rt_lambda_106 (;43;) (type 4) (param i32)
    (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load offset=4
    local.set 1
    local.get 0
    i32.load offset=8
    local.set 5
    block
      local.get 1
      i32.load offset=8
      local.set 0
      i32.const 0
      local.set 3
      i32.const 16
      call $f48
      local.tee 2
      i32.const 1
      i32.store
      local.get 2
      local.get 1
      i32.load
      local.get 1
      i32.load offset=8
      local.set 1
      i32.const 0
      local.tee 4
      local.get 1
      i32.load
      i32.ge_u
      if
        i32.const -4
        local.get 4
        local.get 1
        call $__rt_trap
        i32.const -3
        i32.const 75
        i32.const 0
        call $__rt_trap
        unreachable
      end
      local.get 1
      i32.load offset=8
      local.get 4
      i32.const 4
      i32.mul
      i32.add
      i32.load
      local.get 5
      call $ui_render
      i32.store offset=8
      local.get 3
      local.get 0
      i32.load
      i32.ge_u
      if
        i32.const -4
        local.get 3
        local.get 0
        call $__rt_trap
        i32.const -3
        i32.const 76
        i32.const 0
        call $__rt_trap
        unreachable
      end
      local.get 0
      i32.load offset=8
      local.get 3
      i32.const 4
      i32.mul
      i32.add
      local.get 2
      i32.store
    end
  )
  (func $__rt_lambda_107 (;44;) (type 4) (param i32)
    (local i32)
    local.get 0
    i32.load offset=4
    local.set 1
    local.get 0
    i32.load offset=8
    local.set 0
    block
      local.get 1
      local.get 0
      return_call $app_restore__i32_E0
    end
  )
  (func $app_restore__i32_E0 (;45;) (type 2) (param i32) (param i32)
    (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load offset=8
    local.set 2
    i32.const 0
    local.tee 3
    local.get 2
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 3
      local.get 2
      call $__rt_trap
      i32.const -3
      i32.const 77
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 2
    i32.load offset=8
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.set 4
    i32.const 1036
    local.set 5
    local.get 0
    i32.load offset=8
    local.set 2
    i32.const 0
    local.tee 3
    local.get 2
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 3
      local.get 2
      call $__rt_trap
      i32.const -3
      i32.const 78
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 2
    i32.load offset=8
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    local.get 5
    i32.store
    local.get 0
    i32.load
    call $app_clear
    local.get 4
    i32.load
    i32.const 1
    i32.eq
    if
      local.get 4
      i32.load offset=8
      local.set 2
      block
        local.get 2
        call $ui_unmount
        local.get 0
        i32.load offset=16
        local.set 6
        local.get 0
        i32.load offset=8
        local.set 2
        i32.const 0
        local.set 3
        i32.const 16
        call $f48
        local.tee 4
        i32.const 1
        i32.store
        local.get 4
        local.get 0
        i32.load
        local.get 5
        local.get 6
        local.get 0
        i32.load offset=4
        local.set 0
        i32.const 0
        local.tee 5
        local.get 0
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 5
          local.get 0
          call $__rt_trap
          i32.const -3
          i32.const 79
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 0
        i32.load offset=8
        local.get 5
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.get 1
        local.get 6
        i32.load
        call_indirect (type 6)
        call $ui_render
        i32.store offset=8
        local.get 3
        local.get 2
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 3
          local.get 2
          call $__rt_trap
          i32.const -3
          i32.const 80
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 2
        i32.load offset=8
        local.get 3
        i32.const 4
        i32.mul
        i32.add
        local.get 4
        i32.store
      end
    else
      block
      end
    end
  )
  (func $__rt_lambda_109 (;46;) (type 4) (param i32)
    (local i32)
    local.get 0
    i32.load offset=4
    local.set 1
    local.get 0
    i32.load offset=8
    local.set 0
    block
      local.get 1
      local.get 0
      return_call $app_redraw__i32_E0
    end
  )
  (func $app_redraw__i32_E0 (;47;) (type 2) (param i32) (param i32)
    (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 1036
    local.set 3
    local.get 0
    i32.load
    call $app_clear
    local.get 0
    i32.load offset=16
    local.set 6
    local.get 0
    i32.load offset=8
    local.set 4
    i32.const 0
    local.set 5
    i32.const 16
    call $f48
    local.tee 2
    i32.const 1
    i32.store
    local.get 2
    local.get 0
    i32.load
    local.get 3
    local.get 6
    local.get 0
    i32.load offset=4
    local.set 0
    i32.const 0
    local.tee 3
    local.get 0
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 3
      local.get 0
      call $__rt_trap
      i32.const -3
      i32.const 81
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 0
    i32.load offset=8
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get 1
    local.get 6
    i32.load
    call_indirect (type 6)
    call $ui_render
    i32.store offset=8
    local.get 5
    local.get 4
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 5
      local.get 4
      call $__rt_trap
      i32.const -3
      i32.const 82
      i32.const 0
      call $__rt_trap
      unreachable
    end
    local.get 4
    i32.load offset=8
    local.get 5
    i32.const 4
    i32.mul
    i32.add
    local.get 2
    i32.store
  )
  (func $f48 (;48;) (type 0) (param i32) (result i32)
    (local i32) (local i32)
    local.get 0
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.set 0
    global.get $g6
    local.get 0
    i32.add
    global.set $g6
    block
      loop
        global.get $g3
        global.get $g2
        i32.sub
        local.get 0
        i32.ge_u
        if
          global.get $g2
          local.tee 2
          local.get 0
          i32.add
          global.set $g2
          br 2
        end
        local.get 0
        i32.const 1024
        i32.gt_u
        if
          global.get $g5
          local.set 1
          block
            loop
              local.get 1
              i32.eqz
              br_if 1
              local.get 1
              i32.load align=1
              local.get 0
              i32.const 16
              i32.add
              i32.ge_u
              if
                local.get 1
                local.get 1
                i32.load align=1
                local.get 0
                i32.sub
                local.tee 2
                i32.store align=1
                local.get 1
                local.get 2
                i32.add
                local.set 2
                br 5
              end
              local.get 1
              i32.load offset=8 align=1
              local.set 1
              br 0
            end
          end
        else
          global.get $g2
          global.get $g3
          i32.lt_u
          if
            global.get $g2
            global.get $g3
            global.get $g2
            i32.sub
            i32.store align=1
            global.get $g2
            i32.const 0
            i32.store offset=4 align=1
          end
          global.get $g4
          local.tee 1
          if
            local.get 1
            i32.load offset=8 align=1
            global.set $g4
          else
            global.get $g5
            local.tee 1
            if
              local.get 1
              i32.load offset=8 align=1
              global.set $g5
            end
          end
          local.get 1
          global.set $g2
          local.get 1
          if
            local.get 1
            local.get 1
            i32.load align=1
            i32.add
            global.set $g3
            br 2
          end
          i32.const 0
          global.set $g3
        end
        global.get $g0
        local.tee 2
        local.get 0
        i32.add
        local.tee 1
        local.get 2
        i32.lt_u
        local.get 1
        i32.const 402653184
        i32.gt_u
        i32.or
        if
          i32.const -2147483648
          global.set $g6
          i32.const -2
          i32.const 0
          i32.const 0
          call $__rt_trap
          unreachable
        end
        local.get 1
        call $f57
        local.get 1
        global.set $g0
      end
    end
    local.get 2
    local.get 0
    i32.store align=1
    local.get 2
    i32.const 1
    i32.store offset=4 align=1
    local.get 2
    local.get 0
    i32.add
    local.set 0
    local.get 2
    i32.const 8
    i32.add
    local.tee 2
    local.set 1
    local.get 0
    local.get 1
    i32.sub
    i32.const 128
    i32.gt_u
    if
      local.get 1
      i32.const 0
      local.get 0
      local.get 1
      i32.sub
      memory.fill
    else
      block
        loop
          local.get 1
          local.get 0
          i32.ge_u
          br_if 1
          local.get 1
          i64.const 0
          i64.store align=1
          local.get 1
          i32.const 8
          i32.add
          local.set 1
          br 0
        end
      end
    end
    local.get 2
  )
  (func $f49 (;49;) (type 3) (param i32) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 2
    memory.copy
  )
  (func $f50 (;50;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32)
    local.get 0
    local.get 1
    i32.eq
    if
      i32.const 1
      return
    end
    local.get 0
    i32.load
    local.tee 3
    local.get 1
    i32.load
    i32.ne
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set 2
    block
      loop
        local.get 2
        local.get 3
        i32.ge_s
        br_if 1
        local.get 0
        local.get 2
        i32.add
        i32.load8_u offset=4
        local.get 1
        local.get 2
        i32.add
        i32.load8_u offset=4
        i32.ne
        if
          i32.const 0
          return
        end
        local.get 2
        i32.const 1
        i32.add
        local.set 2
        br 0
      end
    end
    i32.const 1
  )
  (func $f51 (;51;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i64) (local i64)
    local.get 0
    i32.eqz
    if
      i32.const 5
      call $f48
      local.tee 0
      i32.const 1
      i32.store
      local.get 0
      i32.const 48
      i32.store8 offset=4
      local.get 0
      return
    end
    local.get 0
    i64.extend_i32_s
    local.tee 3
    i64.const 0
    i64.lt_s
    if
      i32.const 1
      local.set 2
      i64.const 0
      local.get 3
      i64.sub
      local.set 3
    end
    local.get 3
    local.set 4
    local.get 2
    local.set 1
    block
      loop
        local.get 4
        i64.eqz
        br_if 1
        local.get 4
        i64.const 10
        i64.div_s
        local.set 4
        local.get 1
        i32.const 1
        i32.add
        local.set 1
        br 0
      end
    end
    i32.const 4
    local.get 1
    i32.add
    call $f48
    local.tee 0
    local.get 1
    i32.store
    local.get 2
    if
      local.get 0
      i32.const 45
      i32.store8 offset=4
    end
    local.get 1
    i32.const 1
    i32.sub
    local.set 1
    block
      loop
        local.get 3
        i64.eqz
        br_if 1
        local.get 0
        local.get 1
        i32.add
        local.get 3
        i64.const 10
        i64.rem_s
        i32.wrap_i64
        i32.const 48
        i32.add
        i32.store8 offset=4
        local.get 3
        i64.const 10
        i64.div_s
        local.set 3
        local.get 1
        i32.const 1
        i32.sub
        local.set 1
        br 0
      end
    end
    local.get 0
  )
  (func $f52 (;52;) (type 2) (param i32) (param i32)
    (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 3
    local.get 0
    i32.load offset=4
    local.set 2
    local.get 0
    i32.load offset=8
    local.set 4
    local.get 3
    local.get 2
    i32.eq
    if
      local.get 2
      i32.eqz
      if (result i32)
        i32.const 4
      else
        local.get 2
        i32.const 2
        i32.mul
      end
      local.tee 5
      i32.const 4
      i32.mul
      call $f48
      local.set 2
      local.get 3
      i32.const 0
      i32.gt_s
      if
        local.get 2
        local.get 4
        local.get 3
        i32.const 4
        i32.mul
        call $f49
      end
      local.get 0
      local.get 5
      i32.store offset=4
      local.get 0
      local.get 2
      i32.store offset=8
      local.get 2
      local.set 4
    end
    local.get 4
    local.get 3
    i32.const 4
    i32.mul
    i32.add
    local.get 1
    i32.store
    local.get 0
    local.get 3
    i32.const 1
    i32.add
    i32.store
  )
  (func $f53 (;53;) (type 8)
    global.get $g1
    i32.const 0
    i32.gt_s
    if
      i32.const 16
      global.get $g1
      i32.const 0
      global.set $g1
      call $dom_flush
    end
  )
  (func $f54 (;54;) (type 4) (param i32)
    local.get 0
    local.get 0
    i32.load
    call_indirect (type 4)
  )
  (func $f55 (;55;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $f56 (;56;) (type 0) (param i32) (result i32)
    (local i32)
    i32.const 4
    local.get 0
    i32.add
    call $f48
    local.tee 1
    local.get 0
    i32.store
    local.get 1
  )
  (func $f57 (;57;) (type 4) (param i32)
    local.get 0
    i32.const 1
    i32.sub
    i32.const 16
    i32.shr_u
    i32.const 1
    i32.add
    local.tee 0
    memory.size
    i32.gt_u
    if
      local.get 0
      memory.size
      i32.sub
      memory.grow
      i32.const -1
      i32.eq
      if
        i32.const -2147483648
        global.set $g6
        i32.const -2
        i32.const 0
        i32.const 0
        call $__rt_trap
        unreachable
      end
    end
  )
  (func $f58 (;58;) (type 11) (result i32)
    global.get $g6
    global.get $g7
    i32.gt_u
  )
  (func $f59 (;59;) (type 8)
    (local i32) (local i32) (local i32) (local i32)
    global.get $g2
    global.get $g3
    i32.lt_u
    if
      global.get $g2
      global.get $g3
      global.get $g2
      i32.sub
      i32.store align=1
      global.get $g2
      i32.const 0
      i32.store offset=4 align=1
    end
    i32.const 0
    global.set $g2
    i32.const 0
    global.set $g3
    global.get $g0
    local.tee 0
    global.set $g8
    local.get 0
    global.get $g0
    i32.const 1600
    i32.sub
    i32.const 6
    i32.shr_u
    i32.add
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.tee 1
    global.set $g9
    local.get 1
    call $f57
    local.get 1
    local.get 0
    i32.sub
    i32.const 128
    i32.gt_u
    if
      local.get 0
      i32.const 0
      local.get 1
      local.get 0
      i32.sub
      memory.fill
    else
      block
        loop
          local.get 0
          local.get 1
          i32.ge_u
          br_if 1
          local.get 0
          i64.const 0
          i64.store align=1
          local.get 0
          i32.const 8
          i32.add
          local.set 0
          br 0
        end
      end
    end
    i32.const 1600
    local.set 0
    block
      loop
        local.get 0
        global.get $g0
        i32.ge_u
        br_if 1
        local.get 0
        i32.load offset=4 align=1
        if
          local.get 2
          i32.const 1
          i32.add
          local.set 2
          local.get 0
          i32.const 1600
          i32.sub
          i32.const 3
          i32.shr_u
          local.set 1
          global.get $g8
          local.get 1
          i32.const 3
          i32.shr_u
          i32.add
          local.tee 3
          local.get 3
          i32.load8_u
          i32.const 1
          local.get 1
          i32.const 7
          i32.and
          i32.shl
          i32.or
          i32.store8
        end
        local.get 0
        local.get 0
        i32.load align=1
        i32.add
        local.set 0
        br 0
      end
    end
    global.get $g9
    local.get 2
    i32.const 2
    i32.shl
    i32.add
    call $f57
    i32.const 16
    local.set 0
    block
      loop
        local.get 0
        i32.const 1021
        i32.ge_u
        br_if 1
        local.get 0
        i32.load align=1
        call $f60
        local.get 0
        i32.const 1
        i32.add
        local.set 0
        br 0
      end
    end
    i32.const 1024
    local.set 0
    block
      loop
        local.get 0
        i32.const 1597
        i32.ge_u
        br_if 1
        local.get 0
        i32.load align=1
        call $f60
        local.get 0
        i32.const 4
        i32.add
        local.set 0
        br 0
      end
    end
  )
  (func $f60 (;60;) (type 4) (param i32)
    (local i32) (local i32) (local i32)
    local.get 0
    i32.const 7
    i32.and
    if
      return
    end
    local.get 0
    i32.const 1608
    i32.lt_u
    if
      return
    end
    local.get 0
    global.get $g0
    i32.gt_u
    if
      return
    end
    local.get 0
    i32.const 8
    i32.sub
    local.tee 0
    i32.const 1600
    i32.sub
    i32.const 3
    i32.shr_u
    local.set 1
    global.get $g8
    local.get 1
    i32.const 3
    i32.shr_u
    i32.add
    local.tee 2
    i32.load8_u
    local.tee 3
    i32.const 1
    local.get 1
    i32.const 7
    i32.and
    i32.shl
    local.tee 1
    i32.and
    i32.eqz
    if
      return
    end
    local.get 2
    local.get 3
    local.get 1
    i32.xor
    i32.store8
    local.get 0
    i32.const 2
    i32.store offset=4 align=1
    global.get $g9
    local.get 0
    i32.store align=1
    global.get $g9
    i32.const 4
    i32.add
    global.set $g9
  )
  (func $f61 (;61;) (type 8)
    (local i32) (local i32) (local i32) (local i32) (local i32)
    global.get $g8
    global.get $g0
    i32.const 1600
    i32.sub
    i32.const 6
    i32.shr_u
    i32.add
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.set 3
    block
      loop
        global.get $g9
        local.get 3
        i32.eq
        br_if 1
        global.get $g9
        i32.const 4
        i32.sub
        local.tee 0
        global.set $g9
        local.get 0
        i32.load align=1
        local.tee 0
        local.get 0
        i32.load align=1
        i32.add
        local.set 4
        local.get 0
        i32.const 8
        i32.add
        local.set 0
        block
          loop
            local.get 0
            local.get 4
            i32.ge_u
            br_if 1
            local.get 0
            i32.load align=1
            call $f60
            local.get 0
            i32.const 4
            i32.add
            local.set 0
            br 0
          end
        end
        br 0
      end
    end
    i32.const 0
    global.set $g4
    i32.const 0
    global.set $g5
    i32.const 1600
    local.set 0
    block
      loop
        local.get 0
        global.get $g0
        i32.ge_u
        br_if 1
        local.get 0
        i32.load align=1
        local.set 3
        local.get 0
        i32.load offset=4 align=1
        i32.const 2
        i32.eq
        if
          local.get 0
          i32.const 1
          i32.store offset=4 align=1
          local.get 2
          local.get 3
          i32.add
          local.set 2
          local.get 1
          if
            local.get 1
            local.get 0
            local.get 1
            i32.sub
            local.tee 4
            i32.store align=1
            local.get 1
            i32.const 0
            i32.store offset=4 align=1
            local.get 4
            i32.const 8192
            i32.ge_u
            if
              local.get 1
              global.get $g5
              i32.store offset=8 align=1
              local.get 1
              global.set $g5
            else
              local.get 4
              i32.const 16
              i32.ge_u
              if
                local.get 1
                global.get $g4
                i32.store offset=8 align=1
                local.get 1
                global.set $g4
              end
            end
            i32.const 0
            local.set 1
          end
        else
          local.get 1
          i32.eqz
          if
            local.get 0
            local.set 1
          end
        end
        local.get 0
        local.get 3
        i32.add
        local.set 0
        br 0
      end
    end
    local.get 1
    if
      local.get 1
      global.set $g0
    end
    i32.const 0
    global.set $g6
    i32.const 402653184
    local.get 2
    i32.sub
    i32.const 0
    local.get 2
    i32.const 402653184
    i32.lt_u
    select
    i32.const 1
    i32.shr_u
    local.set 3
    local.get 2
    local.get 2
    i32.const 1073741824
    i32.lt_u
    i32.shl
    local.tee 2
    local.get 3
    local.get 2
    local.get 3
    i32.lt_u
    select
    local.tee 2
    i32.const 4194304
    local.get 2
    i32.const 4194304
    i32.gt_u
    select
    global.set $g7
  )
  (data (i32.const 1024) "\02\00\00\00--\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\06\00\00\00button\00\00\04\00\00\00type\04\00\00\00text\0b\00\00\00placeholder\00\05\00\00\00input\00\00\00\04\00\00\00form\01\00\00\00a\00\00\00\04\00\00\00href\05\00\00\00click\00\00\00\08\00\00\00checkbox\07\00\00\00checked\00\06\00\00\00change\00\00\04\00\00\00true\05\00\00\00focus\00\00\00\04\00\00\00blur\06\00\00\00scroll\00\00\07\00\00\00keydown\00\01\00\00\00\0a\00\00\00\02\00\00\00h2\00\00\0f\00\00\00rt-dialog-title\00\02\00\00\00id\00\00\06\00\00\00-title\00\00\0f\00\00\00aria-labelledby\00\06\00\00\00dialog\00\00\09\00\00\00rt-dialog\00\00\00\06\00\00\00cancel\00\00\05\00\00\00close\00\00\00\05\00\00\00class\00\00\00\06\00\00\00select\00\00\03\00\00\00div\00\06\00\00\00metric\00\00\05\00\00\00label\00\00\00\05\00\00\00value\00\00\00\04\00\00\00main\02\00\00\00h1\00\00&\00\00\00rt+ \e2\80\94 WebAssembly nativo para la web\00\00\07\00\00\00metrics\00\08\00\00\00Contador\0d\00\00\00fib(contador)\00\00\00\07\00\00\00actions\00\0b\00\00\00Incrementar\00\09\00\00\00secondary\00\00\00\09\00\00\00Reiniciar\00\00\00\04\00\00\00#app")
)
