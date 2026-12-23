(module ;; tasks
  (type (;0;) (func (param i32) (result i32)))
  (type (;1;) (func (param i32) (param i32) (result i32)))
  (type (;2;) (func (param i32) (param i32)))
  (type (;3;) (func (param i32) (param i32) (param i32)))
  (type (;4;) (func (param i32)))
  (type (;5;) (func (param i32) (param f64)))
  (type (;6;) (func (param i32) (param i32) (param i32) (param i32) (param i32)))
  (type (;7;) (func))
  (import "rt" "dom_query" (func $dom_query (;0;) (type 0) (param i32) (result i32)))
  (import "rt" "dom_create" (func $dom_create (;1;) (type 0) (param i32) (result i32)))
  (import "rt" "dom_create_in" (func $dom_create_in (;2;) (type 1) (param i32) (param i32) (result i32)))
  (import "rt" "dom_append" (func $dom_append (;3;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_insert_before" (func $dom_insert_before (;4;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "dom_remove" (func $dom_remove (;5;) (type 4) (param i32)))
  (import "rt" "dom_set_text" (func $dom_set_text (;6;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_int" (func $dom_set_int (;7;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_float" (func $dom_set_float (;8;) (type 5) (param i32) (param f64)))
  (import "rt" "dom_set_html" (func $dom_set_html (;9;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_add_class" (func $dom_add_class (;10;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_remove_class" (func $dom_remove_class (;11;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_on_click" (func $dom_on_click (;12;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_on_click_fn" (func $dom_on_click_fn (;13;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_click_fn" (func $dom_set_click_fn (;14;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_input_fn" (func $dom_set_input_fn (;15;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_keydown_fn" (func $dom_set_keydown_fn (;16;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_submit_fn" (func $dom_set_submit_fn (;17;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_clear_fn" (func $dom_clear_fn (;18;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_set_event_fn" (func $dom_set_event_fn (;19;) (type 6) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "dom_clear_events" (func $dom_clear_events (;20;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_get_value" (func $dom_get_value (;21;) (type 0) (param i32) (result i32)))
  (import "rt" "dom_set_value" (func $dom_set_value (;22;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_on_input" (func $dom_on_input (;23;) (type 2) (param i32) (param i32)))
  (import "rt" "dom_flush" (func $dom_flush (;24;) (type 2) (param i32) (param i32)))
  (import "rt" "__rt_trap" (func $__rt_trap (;25;) (type 3) (param i32) (param i32) (param i32)))
  (table 1 1 funcref)
  (memory 1)
  (global $next_id (mut i32) (i32.const 1))
  (global $list_handle (mut i32) (i32.const 0))
  (global $status_handle (mut i32) (i32.const 0))
  (global $g3 (mut i32) (i32.const 1296))
  (global $g4 (mut i32) (i32.const 0))
  (export "memory" (memory 0))
  (export "add_sample_task" (func $add_sample_task))
  (export "init" (func $init))
  (export "__rt_invoke_void" (func $__rt_invoke_void))
  (export "__rt_invoke_str" (func $__rt_invoke_str))
  (export "__rt_alloc_str" (func $__rt_alloc_str))
  (elem (i32.const 0) func $__rt_lambda_32)
  (func $format_task_line (;26;) (type 0) (param $t i32) (result i32)
    (local $prefix i32)
    local.get $t
    i32.load offset=8
    if (result i32)
      i32.const 1024
    else
      block (result i32)
        i32.const 1036
      end
    end
    local.set $prefix
    local.get $prefix
    local.get $t
    i32.load
    call $__rt_int_to_str
    call $__rt_str_concat
    i32.const 1048
    call $__rt_str_concat
    local.get $t
    i32.load offset=4
    call $__rt_str_concat
  )
  (func $append_task_ui (;27;) (type 4) (param $t i32)
    (local $line i32) (local $cls i32) (local i32)
    local.get $t
    call $format_task_line
    local.set $line
    local.get $t
    i32.load offset=8
    if (result i32)
      i32.const 1100
    else
      block (result i32)
        i32.const 1116
      end
    end
    local.set $cls
    global.get $g4
    i32.const 17
    i32.add
    i32.const 1008
    i32.gt_s
    if
      call $__rt_cmd_flush
    end
    i32.const 16
    global.get $g4
    i32.add
    local.set 3
    local.get 3
    i32.const 8
    i32.store8
    global.get $g4
    i32.const 17
    i32.add
    global.set $g4
    local.get 3
    global.get $list_handle
    i32.store offset=1
    local.get 3
    i32.const 1124
    i32.store offset=5
    local.get 3
    local.get $line
    i32.store offset=9
    local.get 3
    local.get $cls
    i32.store offset=13
  )
  (func $add_sample_task (;28;) (type 7)
    (local $mark i32) (local $t i32) (local $summary i32) (local $__inl_f i32) (local $__inl___match i32) (local i32) (local i64) (local i32) (local i64) (local i32)
    global.get $next_id
    i32.const 0
    i32.gt_s
    i32.eqz
    if
      i32.const 1132
      i32.const 17
      i32.const 5
      call $__rt_trap
      unreachable
    end
    global.get $g3
    local.set $mark
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 5
    global.get $next_id
    i32.store
    local.get 5
    i32.const 1164
    global.get $next_id
    call $__rt_int_to_str
    call $__rt_str_concat
    i32.store offset=4
    local.get 5
    global.get $next_id
    i32.const 2
    i32.rem_s
    i32.const 0
    i32.eq
    i32.store offset=8
    local.get 5
    local.set $t
    global.get $next_id
    i64.extend_i32_s
    i64.const 1
    i64.add
    local.tee 6
    local.get 6
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 24
      i32.const 15
      call $__rt_trap
      unreachable
    end
    local.get 6
    i32.wrap_i64
    global.set $next_id
    i32.const 0
    global.set $g4
    local.get $t
    call $append_task_ui
    block (result i32)
      i32.const 8
      call $__rt_alloc
      local.set 7
      local.get 7
      i32.const 0
      i32.store
      local.get 7
      local.set $__inl_f
      local.get $__inl_f
      local.set $__inl___match
      local.get $__inl___match
      i32.load
      i32.const 0
      i32.eq
      if (result i32)
        i32.const 1056
      else
        local.get $__inl___match
        i32.load
        i32.const 1
        i32.eq
        if (result i32)
          i32.const 1068
        else
          i32.const 1084
        end
      end
    end
    i32.const 1188
    call $__rt_str_concat
    global.get $next_id
    i64.extend_i32_s
    i64.const 1
    i64.sub
    local.tee 8
    local.get 8
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 28
      i32.const 65
      call $__rt_trap
      unreachable
    end
    local.get 8
    i32.wrap_i64
    call $__rt_int_to_str
    call $__rt_str_concat
    local.set $summary
    global.get $g4
    i32.const 9
    i32.add
    i32.const 1008
    i32.gt_s
    if
      call $__rt_cmd_flush
    end
    i32.const 16
    global.get $g4
    i32.add
    local.set 9
    local.get 9
    i32.const 1
    i32.store8
    global.get $g4
    i32.const 9
    i32.add
    global.set $g4
    local.get 9
    global.get $status_handle
    i32.store offset=1
    local.get 9
    local.get $summary
    i32.store offset=5
    call $__rt_cmd_flush
    local.get $mark
    global.set $g3
  )
  (func $init (;29;) (type 7)
    (local $btn i32) (local $initial i32) (local $i i32) (local $__inl_f i32) (local $__inl___match i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32)
    i32.const 1196
    call $dom_query
    global.set $list_handle
    i32.const 1212
    call $dom_query
    global.set $status_handle
    i32.const 1224
    call $dom_query
    local.set $btn
    i32.const 12
    call $__rt_alloc
    local.set 5
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 5
    i32.const 2
    i32.store
    local.get 5
    i32.const 4
    i32.store offset=4
    local.get 5
    local.get 6
    i32.store offset=8
    local.get 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 1
    i32.store
    local.get 7
    i32.const 1236
    i32.store offset=4
    local.get 7
    i32.const 1
    i32.store offset=8
    local.get 7
    i32.store
    local.get 6
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 2
    i32.store
    local.get 8
    i32.const 1260
    i32.store offset=4
    local.get 8
    i32.const 0
    i32.store offset=8
    local.get 8
    i32.store offset=4
    local.get 5
    local.set $initial
    local.get $initial
    i32.load
    i64.extend_i32_s
    i64.const 1
    i64.add
    local.tee 9
    local.get 9
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 43
      i32.const 15
      call $__rt_trap
      unreachable
    end
    local.get 9
    i32.wrap_i64
    global.set $next_id
    i32.const 0
    global.set $g4
    global.get $g4
    i32.const 5
    i32.add
    i32.const 1008
    i32.gt_s
    if
      call $__rt_cmd_flush
    end
    i32.const 16
    global.get $g4
    i32.add
    local.set 10
    local.get 10
    i32.const 7
    i32.store8
    global.get $g4
    i32.const 5
    i32.add
    global.set $g4
    local.get 10
    global.get $list_handle
    i32.store offset=1
    i32.const 0
    local.set $i
    block
      loop
        local.get $i
        local.get $initial
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $initial
        local.set 11
        local.get $i
        local.set 12
        local.get 12
        local.get 11
        i32.load
        i32.ge_u
        if
          i32.const 0
          i32.const 49
          i32.const 24
          call $__rt_trap
          unreachable
        end
        local.get 11
        i32.load offset=8
        local.get 12
        i32.const 4
        i32.mul
        i32.add
        i32.load
        call $append_task_ui
        local.get $i
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 13
        local.get 13
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 50
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 13
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    global.get $g4
    i32.const 9
    i32.add
    i32.const 1008
    i32.gt_s
    if
      call $__rt_cmd_flush
    end
    i32.const 16
    global.get $g4
    i32.add
    local.set 14
    local.get 14
    i32.const 1
    i32.store8
    global.get $g4
    i32.const 9
    i32.add
    global.set $g4
    local.get 14
    global.get $status_handle
    i32.store offset=1
    local.get 14
    block (result i32)
      i32.const 8
      call $__rt_alloc
      local.set 15
      local.get 15
      i32.const 0
      i32.store
      local.get 15
      local.set $__inl_f
      local.get $__inl_f
      local.set $__inl___match
      local.get $__inl___match
      i32.load
      i32.const 0
      i32.eq
      if (result i32)
        i32.const 1056
      else
        local.get $__inl___match
        i32.load
        i32.const 1
        i32.eq
        if (result i32)
          i32.const 1068
        else
          i32.const 1084
        end
      end
    end
    i32.const 1188
    call $__rt_str_concat
    local.get $initial
    i32.load
    call $__rt_int_to_str
    call $__rt_str_concat
    i32.store offset=5
    call $__rt_cmd_flush
    local.get $btn
    i32.const 8
    call $__rt_alloc
    local.set 16
    local.get 16
    i32.const 0
    i32.store
    local.get 16
    return_call $dom_on_click_fn
  )
  (func $__rt_lambda_32 (;30;) (type 4) (param $__env i32)
    return_call $add_sample_task
  )
  (func $__rt_alloc (;31;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.const 7
    i32.add
    i32.const -8
    i32.and
    local.set 0
    global.get $g3
    local.set 1
    local.get 1
    local.get 0
    i32.add
    local.set 2
    memory.size
    i32.const 16
    i32.shl
    local.set 3
    local.get 2
    local.get 3
    i32.gt_u
    if
      local.get 2
      local.get 3
      i32.sub
      i32.const 65535
      i32.add
      i32.const 16
      i32.shr_u
      local.set 4
      local.get 4
      memory.grow
      drop
    end
    local.get 2
    global.set $g3
    local.get 1
  )
  (func $__rt_memcpy (;32;) (type 3) (param i32) (param i32) (param i32)
    (local i32)
    i32.const 0
    local.set 3
    block
      loop
        local.get 3
        local.get 2
        i32.ge_u
        br_if 1
        local.get 0
        local.get 3
        i32.add
        local.get 1
        local.get 3
        i32.add
        i32.load8_u
        i32.store8
        local.get 3
        i32.const 1
        i32.add
        local.set 3
        br 0
      end
    end
  )
  (func $__rt_str_concat (;33;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 2
    local.get 1
    i32.load
    local.set 3
    i32.const 4
    local.get 2
    i32.add
    local.get 3
    i32.add
    call $__rt_alloc
    local.set 4
    local.get 4
    local.get 2
    local.get 3
    i32.add
    i32.store
    local.get 4
    i32.const 4
    i32.add
    local.get 0
    i32.const 4
    i32.add
    local.get 2
    call $__rt_memcpy
    local.get 4
    i32.const 4
    i32.add
    local.get 2
    i32.add
    local.get 1
    i32.const 4
    i32.add
    local.get 3
    call $__rt_memcpy
    local.get 4
  )
  (func $__rt_int_to_str (;34;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i64) (local i64)
    local.get 0
    i32.eqz
    if
      i32.const 5
      call $__rt_alloc
      local.set 3
      local.get 3
      i32.const 1
      i32.store
      local.get 3
      i32.const 48
      i32.store8 offset=4
      local.get 3
      return
    end
    local.get 0
    i64.extend_i32_s
    local.set 5
    local.get 5
    i64.const 0
    i64.lt_s
    if
      i32.const 1
      local.set 1
      i64.const 0
      local.get 5
      i64.sub
      local.set 5
    end
    local.get 5
    local.set 6
    local.get 1
    local.set 2
    block
      loop
        local.get 6
        i64.eqz
        br_if 1
        local.get 6
        i64.const 10
        i64.div_s
        local.set 6
        local.get 2
        i32.const 1
        i32.add
        local.set 2
        br 0
      end
    end
    i32.const 4
    local.get 2
    i32.add
    call $__rt_alloc
    local.set 3
    local.get 3
    local.get 2
    i32.store
    local.get 1
    if
      local.get 3
      i32.const 45
      i32.store8 offset=4
    end
    local.get 2
    i32.const 1
    i32.sub
    local.set 4
    block
      loop
        local.get 5
        i64.eqz
        br_if 1
        local.get 3
        local.get 4
        i32.add
        local.get 5
        i64.const 10
        i64.rem_s
        i32.wrap_i64
        i32.const 48
        i32.add
        i32.store8 offset=4
        local.get 5
        i64.const 10
        i64.div_s
        local.set 5
        local.get 4
        i32.const 1
        i32.sub
        local.set 4
        br 0
      end
    end
    local.get 3
  )
  (func $__rt_cmd_flush (;35;) (type 7)
    global.get $g4
    i32.const 0
    i32.gt_s
    if
      i32.const 16
      global.get $g4
      call $dom_flush
      i32.const 0
      global.set $g4
    end
  )
  (func $__rt_invoke_void (;36;) (type 4) (param i32)
    local.get 0
    local.get 0
    i32.load
    call_indirect (type 4)
  )
  (func $__rt_invoke_str (;37;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $__rt_alloc_str (;38;) (type 0) (param i32) (result i32)
    (local i32)
    i32.const 4
    local.get 0
    i32.add
    call $__rt_alloc
    local.set 1
    local.get 1
    local.get 0
    i32.store
    local.get 1
  )
  (data (i32.const 1024) "\05\00\00\00[x] #\00\00\00\05\00\00\00[ ] #\00\00\00\01\00\00\00 \00\00\00\05\00\00\00Todas\00\00\00\0a\00\00\00Pendientes\00\00\0b\00\00\00Completadas\00\09\00\00\00task done\00\00\00\04\00\00\00task\02\00\00\00li\00\00\19\00\00\00next_id debe ser positivo\00\00\00\13\00\00\00Tarea WebAssembly #\00\02\00\00\00: \00\00\0a\00\00\00#task-list\00\00\07\00\00\00#status\00\08\00\00\00#btn-add\13\00\00\00Compilar rt+ a WASM\00\1e\00\00\00Renderizar v\c3\ada Command Buffer\00\00")
)
