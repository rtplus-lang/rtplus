(module ;; tasks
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
  (table 16 16 funcref)
  (memory 1 8192)
  (global $g0 (mut i32) (i32.const 1712))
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
  (export "init" (func $init))
  (export "__rt_invoke_void" (func $__rt_invoke_void))
  (export "__rt_invoke_str" (func $__rt_invoke_str))
  (export "__rt_alloc_str" (func $__rt_alloc_str))
  (export "__rt_gc_due" (func $__rt_gc_due))
  (export "__rt_gc_begin" (func $__rt_gc_begin))
  (export "__rt_gc_mark" (func $__rt_gc_mark))
  (export "__rt_gc_end" (func $__rt_gc_end))
  (elem (i32.const 0) func $__rt_lambda_88 $__rt_lambda_90 $__rt_lambda_93 $__rt_lambda_103 $__rt_lambda_104 $__rt_lambda_105 $__rt_lambda_107 $__rt_lambda_109 $__rt_wrap_46 $__rt_wrap_84 $__rt_lambda_113 $__rt_lambda_115 $__rt_lambda_117 $__rt_lambda_119 $__rt_lambda_120 $__rt_lambda_122)
  (func $update (;15;) (type 1) (param $m i32) (param $msg i32) (result i32)
    (local $__match i32) (local $task i32) (local $__spread i32) (local $id i32) (local $__spread.6 i32) (local $filter i32) (local $__spread.8 i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32)
    local.get $msg
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 9
        local.get 9
        local.get $m
        i32.load offset=4
        i32.store
        local.get 9
        i32.const 1072
        local.get $m
        i32.load offset=4
        call $__rt_int_to_str
        call $__rt_str_concat
        i32.store offset=4
        local.get 9
        i32.const 0
        i32.store offset=8
        local.get 9
        local.set $task
        block (result i32)
          local.get $m
          local.set $__spread
          i32.const 16
          call $__rt_alloc
          local.set 10
          local.get 10
          local.get $m
          i32.load
          local.get $task
          call $list_add__S0
          i32.store
          local.get 10
          local.get $m
          i32.load offset=4
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 11
          local.get 11
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 42
            i32.const 65603
            call $__rt_trap
            unreachable
          end
          local.get 11
          i32.wrap_i64
          i32.store offset=4
          local.get 10
          local.get $__spread
          i32.load offset=8
          i32.store offset=8
          local.get 10
        end
      end
    else
      local.get $__match
      i32.load
      i32.const 1
      i32.eq
      if (result i32)
        local.get $__match
        i32.load offset=8
        local.set $id
        block (result i32)
          local.get $m
          local.set $__spread.6
          i32.const 16
          call $__rt_alloc
          local.set 12
          local.get 12
          local.get $m
          i32.load
          i32.const 8
          call $__rt_alloc
          local.set 13
          local.get 13
          i32.const 0
          i32.store
          local.get 13
          local.get $id
          i32.store offset=4
          local.get 13
          call $list_map__S0_S0
          i32.store
          local.get 12
          local.get $__spread.6
          i32.load offset=4
          i32.store offset=4
          local.get 12
          local.get $__spread.6
          i32.load offset=8
          i32.store offset=8
          local.get 12
        end
      else
        local.get $__match
        i32.load offset=8
        local.set $filter
        block (result i32)
          local.get $m
          local.set $__spread.8
          i32.const 16
          call $__rt_alloc
          local.set 14
          local.get 14
          local.get $__spread.8
          i32.load
          i32.store
          local.get 14
          local.get $__spread.8
          i32.load offset=4
          i32.store offset=4
          local.get 14
          local.get $filter
          i32.store offset=8
          local.get 14
        end
      end
    end
  )
  (func $ui_el (;16;) (type 6) (param $tag i32) (param $cls i32) (param $children i32) (result i32)
    (local $ea i32) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 4
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 4
    i32.const 0
    i32.store
    local.get 4
    i32.const 4
    i32.store offset=4
    local.get 4
    local.get 5
    i32.store offset=8
    local.get 4
    local.set $ea
    i32.const 48
    call $__rt_alloc
    local.set 6
    local.get 6
    local.get $tag
    i32.store
    local.get 6
    i32.const 1148
    i32.store offset=4
    local.get 6
    local.get $cls
    i32.store offset=8
    local.get 6
    i32.const 1148
    i32.store offset=12
    local.get 6
    i32.const 1148
    i32.store offset=16
    local.get 6
    local.get $ea
    i32.store offset=20
    local.get 6
    local.get $children
    i32.store offset=24
    local.get 6
    i32.const 1152
    i32.store offset=28
    local.get 6
    i32.const 1152
    i32.store offset=32
    local.get 6
    i32.const 1152
    i32.store offset=36
    local.get 6
    i32.const 1152
    i32.store offset=40
    local.get 6
    i32.const 1152
    i32.store offset=44
    local.get 6
  )
  (func $ui_el_attrs (;17;) (type 7) (param $tag i32) (param $cls i32) (param $attrs i32) (param $children i32) (result i32)
    (local i32)
    i32.const 48
    call $__rt_alloc
    local.set 4
    local.get 4
    local.get $tag
    i32.store
    local.get 4
    i32.const 1148
    i32.store offset=4
    local.get 4
    local.get $cls
    i32.store offset=8
    local.get 4
    i32.const 1148
    i32.store offset=12
    local.get 4
    i32.const 1148
    i32.store offset=16
    local.get 4
    local.get $attrs
    i32.store offset=20
    local.get 4
    local.get $children
    i32.store offset=24
    local.get 4
    i32.const 1152
    i32.store offset=28
    local.get 4
    i32.const 1152
    i32.store offset=32
    local.get 4
    i32.const 1152
    i32.store offset=36
    local.get 4
    i32.const 1152
    i32.store offset=40
    local.get 4
    i32.const 1152
    i32.store offset=44
    local.get 4
  )
  (func $ui_leaf (;18;) (type 6) (param $tag i32) (param $cls i32) (param $text i32) (result i32)
    (local $ea i32) (local $ec i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 5
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 5
    i32.const 0
    i32.store
    local.get 5
    i32.const 4
    i32.store offset=4
    local.get 5
    local.get 6
    i32.store offset=8
    local.get 5
    local.set $ea
    i32.const 12
    call $__rt_alloc
    local.set 7
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 7
    i32.const 0
    i32.store
    local.get 7
    i32.const 4
    i32.store offset=4
    local.get 7
    local.get 8
    i32.store offset=8
    local.get 7
    local.set $ec
    i32.const 48
    call $__rt_alloc
    local.set 9
    local.get 9
    local.get $tag
    i32.store
    local.get 9
    i32.const 1148
    i32.store offset=4
    local.get 9
    local.get $cls
    i32.store offset=8
    local.get 9
    local.get $text
    i32.store offset=12
    local.get 9
    i32.const 1148
    i32.store offset=16
    local.get 9
    local.get $ea
    i32.store offset=20
    local.get 9
    local.get $ec
    i32.store offset=24
    local.get 9
    i32.const 1152
    i32.store offset=28
    local.get 9
    i32.const 1152
    i32.store offset=32
    local.get 9
    i32.const 1152
    i32.store offset=36
    local.get 9
    i32.const 1152
    i32.store offset=40
    local.get 9
    i32.const 1152
    i32.store offset=44
    local.get 9
  )
  (func $ui_btn (;19;) (type 6) (param $cls i32) (param $text i32) (param $cb i32) (result i32)
    (local $ea i32) (local $ec i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 5
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 5
    i32.const 0
    i32.store
    local.get 5
    i32.const 4
    i32.store offset=4
    local.get 5
    local.get 6
    i32.store offset=8
    local.get 5
    local.set $ea
    i32.const 12
    call $__rt_alloc
    local.set 7
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 7
    i32.const 0
    i32.store
    local.get 7
    i32.const 4
    i32.store offset=4
    local.get 7
    local.get 8
    i32.store offset=8
    local.get 7
    local.set $ec
    i32.const 48
    call $__rt_alloc
    local.set 9
    local.get 9
    i32.const 1168
    i32.store
    local.get 9
    i32.const 1148
    i32.store offset=4
    local.get 9
    local.get $cls
    i32.store offset=8
    local.get 9
    local.get $text
    i32.store offset=12
    local.get 9
    i32.const 1148
    i32.store offset=16
    local.get 9
    local.get $ea
    i32.store offset=20
    local.get 9
    local.get $ec
    i32.store offset=24
    local.get 9
    i32.const 16
    call $__rt_alloc
    local.set 10
    local.get 10
    i32.const 1
    i32.store
    local.get 10
    local.get $cb
    i32.store offset=8
    local.get 10
    i32.store offset=28
    local.get 9
    i32.const 1152
    i32.store offset=32
    local.get 9
    i32.const 1152
    i32.store offset=36
    local.get 9
    i32.const 1152
    i32.store offset=40
    local.get 9
    i32.const 1152
    i32.store offset=44
    local.get 9
  )
  (func $ui_checkbox (;20;) (type 6) (param $cls i32) (param $checked i32) (param $on_check i32) (result i32)
    (local $attrs i32) (local $__inl_name i32) (local $__inl_val i32) (local $__inl_name.6 i32) (local $__inl_val.7 i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 8
    i32.const 16
    call $__rt_alloc
    local.set 9
    local.get 8
    i32.const 1
    i32.store
    local.get 8
    i32.const 4
    i32.store offset=4
    local.get 8
    local.get 9
    i32.store offset=8
    local.get 9
    block (result i32)
      i32.const 1180
      local.set $__inl_name
      i32.const 1260
      local.set $__inl_val
      i32.const 8
      call $__rt_alloc
      local.set 10
      local.get 10
      local.get $__inl_name
      i32.store
      local.get 10
      local.get $__inl_val
      i32.store offset=4
      local.get 10
    end
    i32.store
    local.get 8
    local.set $attrs
    local.get $checked
    if
      local.get $attrs
      block (result i32)
        i32.const 1272
        local.set $__inl_name.6
        i32.const 1148
        local.set $__inl_val.7
        i32.const 8
        call $__rt_alloc
        local.set 11
        local.get 11
        local.get $__inl_name.6
        i32.store
        local.get 11
        local.get $__inl_val.7
        i32.store offset=4
        local.get 11
      end
      call $__rt_list_push_4
    end
    i32.const 1212
    local.get $cls
    local.get $attrs
    i32.const 12
    call $__rt_alloc
    local.set 12
    i32.const 16
    call $__rt_alloc
    local.set 13
    local.get 12
    i32.const 0
    i32.store
    local.get 12
    i32.const 4
    i32.store offset=4
    local.get 12
    local.get 13
    i32.store offset=8
    local.get 12
    call $ui_el_attrs
    i32.const 1284
    i32.const 8
    i32.const 8
    call $__rt_alloc
    local.set 14
    local.get 14
    i32.const 2
    i32.store
    local.get 14
    local.get $on_check
    i32.store offset=4
    local.get 14
    return_call $ui_event
  )
  (func $ui_event (;21;) (type 7) (param $node i32) (param $spec i32) (param $flags i32) (param $cb i32) (result i32)
    (local $events i32) (local $__match i32) (local $before i32) (local $__for_list i32) (local $__for_idx i32) (local $e i32) (local $__spread i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 11
    i32.const 16
    call $__rt_alloc
    local.set 12
    local.get 11
    i32.const 0
    i32.store
    local.get 11
    i32.const 4
    i32.store offset=4
    local.get 11
    local.get 12
    i32.store offset=8
    local.get 11
    local.set $events
    local.get $node
    i32.load offset=44
    local.set $__match
    local.get $__match
    i32.load
    i32.const 1
    i32.eq
    if
      local.get $__match
      i32.load offset=8
      local.set $before
      block
        block
          local.get $before
          local.set $__for_list
          i32.const 0
          local.set $__for_idx
          block
            loop
              local.get $__for_idx
              local.get $__for_list
              i32.load
              i32.lt_s
              i32.eqz
              br_if 1
              local.get $__for_list
              local.set 13
              local.get $__for_idx
              local.set 14
              local.get 14
              local.get 13
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 14
                local.get 13
                call $__rt_trap
                i32.const -3
                i32.const 145
                i32.const 262157
                call $__rt_trap
                unreachable
              end
              local.get 13
              i32.load offset=8
              local.get 14
              i32.const 4
              i32.mul
              i32.add
              i32.load
              local.set $e
              local.get $__for_idx
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 15
              local.get 15
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 145
                i32.const 262157
                call $__rt_trap
                unreachable
              end
              local.get 15
              i32.wrap_i64
              local.set $__for_idx
              local.get $events
              local.get $e
              call $__rt_list_push_4
              br 0
            end
          end
        end
      end
    else
      block
      end
    end
    local.get $events
    i32.const 16
    call $__rt_alloc
    local.set 16
    local.get 16
    local.get $spec
    i32.store
    local.get 16
    local.get $flags
    i32.store offset=4
    local.get 16
    local.get $cb
    i32.store offset=8
    local.get 16
    call $__rt_list_push_4
    block (result i32)
      local.get $node
      local.set $__spread
      i32.const 48
      call $__rt_alloc
      local.set 17
      local.get 17
      local.get $__spread
      i32.load
      i32.store
      local.get 17
      local.get $__spread
      i32.load offset=4
      i32.store offset=4
      local.get 17
      local.get $__spread
      i32.load offset=8
      i32.store offset=8
      local.get 17
      local.get $__spread
      i32.load offset=12
      i32.store offset=12
      local.get 17
      local.get $__spread
      i32.load offset=16
      i32.store offset=16
      local.get 17
      local.get $__spread
      i32.load offset=20
      i32.store offset=20
      local.get 17
      local.get $__spread
      i32.load offset=24
      i32.store offset=24
      local.get 17
      local.get $__spread
      i32.load offset=28
      i32.store offset=28
      local.get 17
      local.get $__spread
      i32.load offset=32
      i32.store offset=32
      local.get 17
      local.get $__spread
      i32.load offset=36
      i32.store offset=36
      local.get 17
      local.get $__spread
      i32.load offset=40
      i32.store offset=40
      local.get 17
      i32.const 16
      call $__rt_alloc
      local.set 18
      local.get 18
      i32.const 1
      i32.store
      local.get 18
      local.get $events
      i32.store offset=8
      local.get 18
      i32.store offset=44
      local.get 17
    end
  )
  (func $ui_keyed (;22;) (type 1) (param $key i32) (param $node i32) (result i32)
    (local $__spread i32) (local i32)
    block (result i32)
      local.get $node
      local.set $__spread
      i32.const 48
      call $__rt_alloc
      local.set 3
      local.get 3
      local.get $__spread
      i32.load
      i32.store
      local.get 3
      local.get $key
      i32.store offset=4
      local.get 3
      local.get $__spread
      i32.load offset=8
      i32.store offset=8
      local.get 3
      local.get $__spread
      i32.load offset=12
      i32.store offset=12
      local.get 3
      local.get $__spread
      i32.load offset=16
      i32.store offset=16
      local.get 3
      local.get $__spread
      i32.load offset=20
      i32.store offset=20
      local.get 3
      local.get $__spread
      i32.load offset=24
      i32.store offset=24
      local.get 3
      local.get $__spread
      i32.load offset=28
      i32.store offset=28
      local.get 3
      local.get $__spread
      i32.load offset=32
      i32.store offset=32
      local.get 3
      local.get $__spread
      i32.load offset=36
      i32.store offset=36
      local.get 3
      local.get $__spread
      i32.load offset=40
      i32.store offset=40
      local.get 3
      local.get $__spread
      i32.load offset=44
      i32.store offset=44
      local.get 3
    end
  )
  (func $ui_find_attr (;23;) (type 1) (param $attrs i32) (param $name i32) (result i32)
    (local $__for_list i32) (local $__for_idx i32) (local $a i32) (local i32) (local i32) (local i64) (local i32)
    block
      local.get $attrs
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 5
          local.get $__for_idx
          local.set 6
          local.get 6
          local.get 5
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 6
            local.get 5
            call $__rt_trap
            i32.const -3
            i32.const 217
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 5
          i32.load offset=8
          local.get 6
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $a
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 7
          local.get 7
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 217
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 7
          i32.wrap_i64
          local.set $__for_idx
          local.get $a
          i32.load
          local.get $name
          call $__rt_str_eq
          if
            i32.const 16
            call $__rt_alloc
            local.set 8
            local.get 8
            i32.const 1
            i32.store
            local.get 8
            local.get $a
            i32.load offset=4
            i32.store offset=8
            local.get 8
            return
          end
          br 0
        end
      end
    end
    i32.const 1152
  )
  (func $ui_mounted (;24;) (type 7) (param $h i32) (param $node i32) (param $children i32) (param $old i32) (result i32)
    (local $__match i32) (local $o i32) (local $__tup i32) (local $had_click i32) (local $had_input i32) (local $had_keydown i32) (local $had_submit i32) (local $had_events i32) (local $__match.12 i32) (local $cb i32) (local $has_click i32) (local $__match.15 i32) (local $cb.16 i32) (local $has_input i32) (local $__match.18 i32) (local $cb.19 i32) (local $has_keydown i32) (local $__match.21 i32) (local $cb.22 i32) (local $has_submit i32) (local $events i32) (local $__match.25 i32) (local $list i32) (local $__for_list i32) (local $__for_idx i32) (local $e i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i64) (local i32)
    block
      local.get $old
      local.set $__match
      local.get $__match
      i32.load
      i32.const 1
      i32.eq
      if (result i32)
        local.get $__match
        i32.load offset=8
        local.set $o
        i32.const 24
        call $__rt_alloc
        local.set 30
        local.get 30
        local.get $o
        i32.load offset=32
        i32.store
        local.get 30
        local.get $o
        i32.load offset=36
        i32.store offset=4
        local.get 30
        local.get $o
        i32.load offset=40
        i32.store offset=8
        local.get 30
        local.get $o
        i32.load offset=44
        i32.store offset=12
        local.get 30
        local.get $o
        i32.load offset=48
        i32.store offset=16
        local.get 30
      else
        i32.const 24
        call $__rt_alloc
        local.set 31
        local.get 31
        i32.const 0
        i32.store
        local.get 31
        i32.const 0
        i32.store offset=4
        local.get 31
        i32.const 0
        i32.store offset=8
        local.get 31
        i32.const 0
        i32.store offset=12
        local.get 31
        i32.const 0
        i32.store offset=16
        local.get 31
      end
      local.set $__tup
      local.get $__tup
      i32.load
      local.set $had_click
      local.get $__tup
      i32.load offset=4
      local.set $had_input
      local.get $__tup
      i32.load offset=8
      local.set $had_keydown
      local.get $__tup
      i32.load offset=12
      local.set $had_submit
      local.get $__tup
      i32.load offset=16
      local.set $had_events
    end
    local.get $node
    i32.load offset=28
    local.set $__match.12
    local.get $__match.12
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get $__match.12
      i32.load offset=8
      local.set $cb
      block (result i32)
        local.get $h
        local.get $cb
        call $dom_set_click_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set $has_click
    local.get $had_click
    if (result i32)
      local.get $has_click
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get $h
      i32.const 0
      call $dom_clear_fn
    end
    local.get $node
    i32.load offset=32
    local.set $__match.15
    local.get $__match.15
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get $__match.15
      i32.load offset=8
      local.set $cb.16
      block (result i32)
        local.get $h
        local.get $cb.16
        call $dom_set_input_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set $has_input
    local.get $had_input
    if (result i32)
      local.get $has_input
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get $h
      i32.const 1
      call $dom_clear_fn
    end
    local.get $node
    i32.load offset=36
    local.set $__match.18
    local.get $__match.18
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get $__match.18
      i32.load offset=8
      local.set $cb.19
      block (result i32)
        local.get $h
        local.get $cb.19
        call $dom_set_keydown_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set $has_keydown
    local.get $had_keydown
    if (result i32)
      local.get $has_keydown
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get $h
      i32.const 2
      call $dom_clear_fn
    end
    local.get $node
    i32.load offset=40
    local.set $__match.21
    local.get $__match.21
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get $__match.21
      i32.load offset=8
      local.set $cb.22
      block (result i32)
        local.get $h
        local.get $cb.22
        call $dom_set_submit_fn
        i32.const 1
      end
    else
      i32.const 0
    end
    local.set $has_submit
    local.get $had_submit
    if (result i32)
      local.get $has_submit
      i32.eqz
    else
      i32.const 0
    end
    if
      local.get $h
      i32.const 3
      call $dom_clear_fn
    end
    i32.const 0
    local.set $events
    local.get $node
    i32.load offset=44
    local.set $__match.25
    local.get $__match.25
    i32.load
    i32.const 1
    i32.eq
    if
      local.get $__match.25
      i32.load offset=8
      local.set $list
      block
        block
          local.get $list
          local.set $__for_list
          i32.const 0
          local.set $__for_idx
          block
            loop
              local.get $__for_idx
              local.get $__for_list
              i32.load
              i32.lt_s
              i32.eqz
              br_if 1
              local.get $__for_list
              local.set 32
              local.get $__for_idx
              local.set 33
              local.get 33
              local.get 32
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 33
                local.get 32
                call $__rt_trap
                i32.const -3
                i32.const 274
                i32.const 262157
                call $__rt_trap
                unreachable
              end
              local.get 32
              i32.load offset=8
              local.get 33
              i32.const 4
              i32.mul
              i32.add
              i32.load
              local.set $e
              local.get $__for_idx
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 34
              local.get 34
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 274
                i32.const 262157
                call $__rt_trap
                unreachable
              end
              local.get 34
              i32.wrap_i64
              local.set $__for_idx
              local.get $h
              local.get $events
              local.get $e
              i32.load
              local.get $e
              i32.load offset=4
              local.get $e
              i32.load offset=8
              call $dom_set_event_fn
              local.get $events
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 35
              local.get 35
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 276
                i32.const 262170
                call $__rt_trap
                unreachable
              end
              local.get 35
              i32.wrap_i64
              local.set $events
              br 0
            end
          end
        end
      end
    else
      block
      end
    end
    local.get $had_events
    local.get $events
    i32.gt_s
    if
      local.get $h
      local.get $events
      call $dom_clear_events
    end
    i32.const 56
    call $__rt_alloc
    local.set 36
    local.get 36
    local.get $h
    i32.store
    local.get 36
    local.get $node
    i32.load
    i32.store offset=4
    local.get 36
    local.get $node
    i32.load offset=4
    i32.store offset=8
    local.get 36
    local.get $node
    i32.load offset=8
    i32.store offset=12
    local.get 36
    local.get $node
    i32.load offset=12
    i32.store offset=16
    local.get 36
    local.get $node
    i32.load offset=16
    i32.store offset=20
    local.get 36
    local.get $node
    i32.load offset=20
    i32.store offset=24
    local.get 36
    local.get $children
    i32.store offset=28
    local.get 36
    local.get $has_click
    i32.store offset=32
    local.get 36
    local.get $has_input
    i32.store offset=36
    local.get 36
    local.get $has_keydown
    i32.store offset=40
    local.get 36
    local.get $has_submit
    i32.store offset=44
    local.get 36
    local.get $events
    i32.store offset=48
    local.get 36
  )
  (func $ui_same_options (;25;) (type 1) (param $old i32) (param $next i32) (result i32)
    (local $i i32) (local $o i32) (local $n i32) (local i32) (local i32) (local i32) (local i32) (local i64)
    local.get $old
    i32.load
    local.get $next
    i32.load
    i32.ne
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set $i
    block
      loop
        local.get $i
        local.get $old
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $old
        local.set 5
        local.get $i
        local.set 6
        local.get 6
        local.get 5
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 6
          local.get 5
          call $__rt_trap
          i32.const -3
          i32.const 308
          i32.const 262161
          call $__rt_trap
          unreachable
        end
        local.get 5
        i32.load offset=8
        local.get 6
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set $o
        local.get $next
        local.set 7
        local.get $i
        local.set 8
        local.get 8
        local.get 7
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 8
          local.get 7
          call $__rt_trap
          i32.const -3
          i32.const 309
          i32.const 262161
          call $__rt_trap
          unreachable
        end
        local.get 7
        i32.load offset=8
        local.get 8
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set $n
        local.get $o
        i32.load offset=8
        local.get $n
        i32.load offset=4
        call $__rt_str_eq
        i32.eqz
        if (result i32)
          i32.const 1
        else
          local.get $o
          i32.load offset=16
          local.get $n
          i32.load offset=12
          call $__rt_str_eq
          i32.eqz
        end
        if (result i32)
          i32.const 1
        else
          local.get $o
          i32.load offset=24
          local.get $n
          i32.load offset=20
          call $__rt_eq_LS2
          i32.eqz
        end
        if
          i32.const 0
          return
        end
        local.get $o
        i32.load offset=28
        local.get $n
        i32.load offset=24
        call $ui_same_options
        i32.eqz
        if
          i32.const 0
          return
        end
        local.get $i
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
          i32.const 316
          i32.const 262157
          call $__rt_trap
          unreachable
        end
        local.get 9
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    i32.const 1
  )
  (func $ui_mount_before (;26;) (type 6) (param $parent i32) (param $node i32) (param $ref_handle i32) (result i32)
    (local $h i32) (local $__for_list i32) (local $__for_idx i32) (local $a i32) (local $mounted_children i32) (local $__for_list.8 i32) (local $__for_idx.9 i32) (local $child i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32)
    local.get $parent
    local.get $node
    i32.load
    call $dom_create_in
    local.set $h
    local.get $ref_handle
    i32.const 0
    i32.ne
    if
      local.get $parent
      local.get $h
      local.get $ref_handle
      call $dom_insert_before
    else
      block
        local.get $parent
        local.get $h
        call $dom_append
      end
    end
    local.get $node
    i32.load offset=8
    i32.const 1148
    call $__rt_str_eq
    i32.eqz
    if
      global.get $g1
      i32.const 13
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g1
      i32.add
      local.set 11
      local.get 11
      i32.const 6
      i32.store8
      global.get $g1
      i32.const 13
      i32.add
      global.set $g1
      local.get 11
      local.get $h
      i32.store offset=1
      local.get 11
      i32.const 1476
      i32.store offset=5
      local.get 11
      local.get $node
      i32.load offset=8
      i32.store offset=9
    end
    block
      local.get $node
      i32.load offset=20
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 12
          local.get $__for_idx
          local.set 13
          local.get 13
          local.get 12
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 13
            local.get 12
            call $__rt_trap
            i32.const -3
            i32.const 331
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 12
          i32.load offset=8
          local.get 13
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $a
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 14
          local.get 14
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 331
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 14
          i32.wrap_i64
          local.set $__for_idx
          global.get $g1
          i32.const 13
          i32.add
          i32.const 1008
          i32.gt_s
          if
            call $__rt_cmd_flush
          end
          i32.const 16
          global.get $g1
          i32.add
          local.set 15
          local.get 15
          i32.const 6
          i32.store8
          global.get $g1
          i32.const 13
          i32.add
          global.set $g1
          local.get 15
          local.get $h
          i32.store offset=1
          local.get 15
          local.get $a
          i32.load
          i32.store offset=5
          local.get 15
          local.get $a
          i32.load offset=4
          i32.store offset=9
          br 0
        end
      end
    end
    local.get $node
    i32.load offset=24
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get $node
      i32.load offset=12
      i32.const 1148
      call $__rt_str_eq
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
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g1
      i32.add
      local.set 16
      local.get 16
      i32.const 1
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 16
      local.get $h
      i32.store offset=1
      local.get 16
      local.get $node
      i32.load offset=12
      i32.store offset=5
    end
    i32.const 12
    call $__rt_alloc
    local.set 17
    i32.const 16
    call $__rt_alloc
    local.set 18
    local.get 17
    i32.const 0
    i32.store
    local.get 17
    i32.const 4
    i32.store offset=4
    local.get 17
    local.get 18
    i32.store offset=8
    local.get 17
    local.set $mounted_children
    block
      local.get $node
      i32.load offset=24
      local.set $__for_list.8
      i32.const 0
      local.set $__for_idx.9
      block
        loop
          local.get $__for_idx.9
          local.get $__for_list.8
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list.8
          local.set 19
          local.get $__for_idx.9
          local.set 20
          local.get 20
          local.get 19
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 20
            local.get 19
            call $__rt_trap
            i32.const -3
            i32.const 338
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 19
          i32.load offset=8
          local.get 20
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $child
          local.get $__for_idx.9
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 21
          local.get 21
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 338
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 21
          i32.wrap_i64
          local.set $__for_idx.9
          local.get $mounted_children
          local.get $h
          local.get $child
          i32.const 0
          call $ui_mount_before
          call $__rt_list_push_4
          br 0
        end
      end
    end
    local.get $node
    i32.load offset=16
    i32.const 1148
    call $__rt_str_eq
    i32.eqz
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g1
      i32.add
      local.set 22
      local.get 22
      i32.const 10
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 22
      local.get $h
      i32.store offset=1
      local.get 22
      local.get $node
      i32.load offset=16
      i32.store offset=5
    end
    local.get $h
    local.get $node
    local.get $mounted_children
    i32.const 1152
    return_call $ui_mounted
  )
  (func $ui_unmount (;27;) (type 4) (param $node i32)
    (local $__for_list i32) (local $__for_idx i32) (local $child i32) (local i32) (local i32) (local i64)
    block
      local.get $node
      i32.load offset=28
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 4
          local.get $__for_idx
          local.set 5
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
            i32.const 353
            i32.const 262149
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
          local.set $child
          local.get $__for_idx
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
            i32.const 353
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 6
          i32.wrap_i64
          local.set $__for_idx
          local.get $child
          call $ui_unmount
          br 0
        end
      end
    end
    local.get $node
    i32.load
    call $dom_remove
  )
  (func $ui_key_hash (;28;) (type 0) (param $key i32) (result i32)
    (local $h i32) (local $i i32) (local i64) (local i64) (local i64)
    i32.const 7
    local.set $h
    i32.const 0
    local.set $i
    block
      loop
        local.get $i
        local.get $key
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $h
        i64.extend_i32_s
        i64.const 31
        i64.mul
        local.tee 3
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 367
          i32.const 262158
          call $__rt_trap
          unreachable
        end
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        local.get $key
        local.get $i
        i32.add
        i32.load8_u offset=4
        i64.extend_i32_s
        i64.add
        local.tee 4
        local.get 4
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 367
          i32.const 262157
          call $__rt_trap
          unreachable
        end
        local.get 4
        i32.wrap_i64
        i32.const 1000003
        i32.rem_s
        local.set $h
        local.get $i
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 5
        local.get 5
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 368
          i32.const 262157
          call $__rt_trap
          unreachable
        end
        local.get 5
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    local.get $h
  )
  (func $ui_index_keys (;29;) (type 1) (param $nodes i32) (param $chain i32) (result i32)
    (local $heads i32) (local $size i32) (local $i i32) (local $__for_list i32) (local $__for_idx i32) (local $_n i32) (local $b i32) (local i32) (local i32) (local i64) (local i64) (local i64) (local i32) (local i32) (local i64) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 9
    i32.const 16
    call $__rt_alloc
    local.set 10
    local.get 9
    i32.const 0
    i32.store
    local.get 9
    i32.const 4
    i32.store offset=4
    local.get 9
    local.get 10
    i32.store offset=8
    local.get 9
    local.set $heads
    local.get $nodes
    i32.load
    i64.extend_i32_s
    i64.const 2
    i64.mul
    local.tee 11
    local.get 11
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 377
      i32.const 262160
      call $__rt_trap
      unreachable
    end
    local.get 11
    i32.wrap_i64
    i64.extend_i32_s
    i64.const 1
    i64.add
    local.tee 12
    local.get 12
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 377
      i32.const 262160
      call $__rt_trap
      unreachable
    end
    local.get 12
    i32.wrap_i64
    local.set $size
    i32.const 0
    local.set $i
    block
      loop
        local.get $i
        local.get $size
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $heads
        i32.const -1
        call $__rt_list_push_4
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
          i32.const 381
          i32.const 262157
          call $__rt_trap
          unreachable
        end
        local.get 13
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    block
      local.get $nodes
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 14
          local.get $__for_idx
          local.set 15
          local.get 15
          local.get 14
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 15
            local.get 14
            call $__rt_trap
            i32.const -3
            i32.const 383
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 14
          i32.load offset=8
          local.get 15
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $_n
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 16
          local.get 16
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 383
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.wrap_i64
          local.set $__for_idx
          local.get $chain
          i32.const -1
          call $__rt_list_push_4
          br 0
        end
      end
    end
    local.get $nodes
    i32.load
    local.set $i
    block
      loop
        local.get $i
        i32.const 0
        i32.gt_s
        i32.eqz
        br_if 1
        local.get $i
        i64.extend_i32_s
        i64.const 1
        i64.sub
        local.tee 17
        local.get 17
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 388
          i32.const 262157
          call $__rt_trap
          unreachable
        end
        local.get 17
        i32.wrap_i64
        local.set $i
        local.get $nodes
        local.set 20
        local.get $i
        local.set 21
        local.get 21
        local.get 20
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 21
          local.get 20
          call $__rt_trap
          i32.const -3
          i32.const 389
          i32.const 262173
          call $__rt_trap
          unreachable
        end
        local.get 20
        i32.load offset=8
        local.get 21
        i32.const 4
        i32.mul
        i32.add
        i32.load
        i32.load offset=8
        call $ui_key_hash
        local.set 18
        local.get $size
        local.tee 19
        i32.eqz
        if
          i32.const -5
          i32.const 389
          i32.const 262161
          call $__rt_trap
          unreachable
        end
        local.get 18
        local.get 19
        i32.rem_s
        local.set $b
        local.get $chain
        local.set 22
        local.get $i
        local.set 23
        local.get $heads
        local.set 25
        local.get $b
        local.set 26
        local.get 26
        local.get 25
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 26
          local.get 25
          call $__rt_trap
          i32.const -3
          i32.const 390
          i32.const 262170
          call $__rt_trap
          unreachable
        end
        local.get 25
        i32.load offset=8
        local.get 26
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set 24
        local.get 23
        local.get 22
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 23
          local.get 22
          call $__rt_trap
          i32.const -3
          i32.const 390
          i32.const 262153
          call $__rt_trap
          unreachable
        end
        local.get 22
        i32.load offset=8
        local.get 23
        i32.const 4
        i32.mul
        i32.add
        local.get 24
        i32.store
        local.get $heads
        local.set 27
        local.get $b
        local.set 28
        local.get $i
        local.set 29
        local.get 28
        local.get 27
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 28
          local.get 27
          call $__rt_trap
          i32.const -3
          i32.const 391
          i32.const 262153
          call $__rt_trap
          unreachable
        end
        local.get 27
        i32.load offset=8
        local.get 28
        i32.const 4
        i32.mul
        i32.add
        local.get 29
        i32.store
        br 0
      end
    end
    local.get $heads
  )
  (func $ui_patch_same (;30;) (type 1) (param $old i32) (param $next i32) (result i32)
    (local $h i32) (local $__for_list i32) (local $__for_idx i32) (local $old_a i32) (local $__match i32) (local $__for_list.7 i32) (local $__for_idx.8 i32) (local $next_a i32) (local $__match.10 i32) (local $ov i32) (local $changed i32) (local $old_text i32) (local $next_text i32) (local $has_keys i32) (local $__for_list.16 i32) (local $__for_idx.17 i32) (local $oc i32) (local $__for_list.19 i32) (local $__for_idx.20 i32) (local $nc i32) (local $old_len i32) (local $next_len i32) (local $patched i32) (local $min_len i32) (local $i i32) (local $j i32) (local $used i32) (local $u i32) (local $match_idx i32) (local $low i32) (local $heads i32) (local $chain i32) (local $ni i32) (local $nc.35 i32) (local $found i32) (local $oi i32) (local $oi.38 i32) (local $rev_patched i32) (local $next_ref i32) (local $last_kept i32) (local $rk i32) (local $mi i32) (local $p i32) (local $m i32) (local $fk i32) (local $reset_select i32) (local $__inl_old i32) (local $__inl_next i32) (local $__inl_old.50 i32) (local $__inl_next.51 i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32)
    local.get $old
    i32.load
    local.set $h
    local.get $old
    i32.load offset=12
    local.get $next
    i32.load offset=8
    call $__rt_str_eq
    i32.eqz
    if
      local.get $next
      i32.load offset=8
      i32.const 1148
      call $__rt_str_eq
      if
        global.get $g1
        i32.const 9
        i32.add
        i32.const 1008
        i32.gt_s
        if
          call $__rt_cmd_flush
        end
        i32.const 16
        global.get $g1
        i32.add
        local.set 52
        local.get 52
        i32.const 9
        i32.store8
        global.get $g1
        i32.const 9
        i32.add
        global.set $g1
        local.get 52
        local.get $h
        i32.store offset=1
        local.get 52
        i32.const 1476
        i32.store offset=5
      else
        block
          global.get $g1
          i32.const 13
          i32.add
          i32.const 1008
          i32.gt_s
          if
            call $__rt_cmd_flush
          end
          i32.const 16
          global.get $g1
          i32.add
          local.set 53
          local.get 53
          i32.const 6
          i32.store8
          global.get $g1
          i32.const 13
          i32.add
          global.set $g1
          local.get 53
          local.get $h
          i32.store offset=1
          local.get 53
          i32.const 1476
          i32.store offset=5
          local.get 53
          local.get $next
          i32.load offset=8
          i32.store offset=9
        end
      end
    end
    block
      local.get $old
      i32.load offset=24
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 54
          local.get $__for_idx
          local.set 55
          local.get 55
          local.get 54
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 55
            local.get 54
            call $__rt_trap
            i32.const -3
            i32.const 405
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 54
          i32.load offset=8
          local.get 55
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $old_a
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 56
          local.get 56
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 405
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 56
          i32.wrap_i64
          local.set $__for_idx
          local.get $next
          i32.load offset=20
          local.get $old_a
          i32.load
          call $ui_find_attr
          local.set $__match
          local.get $__match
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
              call $__rt_cmd_flush
            end
            i32.const 16
            global.get $g1
            i32.add
            local.set 57
            local.get 57
            i32.const 9
            i32.store8
            global.get $g1
            i32.const 9
            i32.add
            global.set $g1
            local.get 57
            local.get $h
            i32.store offset=1
            local.get 57
            local.get $old_a
            i32.load
            i32.store offset=5
          end
          br 0
        end
      end
    end
    block
      local.get $next
      i32.load offset=20
      local.set $__for_list.7
      i32.const 0
      local.set $__for_idx.8
      block
        loop
          local.get $__for_idx.8
          local.get $__for_list.7
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list.7
          local.set 58
          local.get $__for_idx.8
          local.set 59
          local.get 59
          local.get 58
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 59
            local.get 58
            call $__rt_trap
            i32.const -3
            i32.const 411
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 58
          i32.load offset=8
          local.get 59
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $next_a
          local.get $__for_idx.8
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 60
          local.get 60
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 411
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 60
          i32.wrap_i64
          local.set $__for_idx.8
          local.get $old
          i32.load offset=24
          local.get $next_a
          i32.load
          call $ui_find_attr
          local.set $__match.10
          local.get $__match.10
          i32.load
          i32.const 1
          i32.eq
          if (result i32)
            local.get $__match.10
            i32.load offset=8
            local.set $ov
            local.get $ov
            local.get $next_a
            i32.load offset=4
            call $__rt_str_eq
            i32.eqz
          else
            i32.const 1
          end
          local.set $changed
          local.get $changed
          if
            global.get $g1
            i32.const 13
            i32.add
            i32.const 1008
            i32.gt_s
            if
              call $__rt_cmd_flush
            end
            i32.const 16
            global.get $g1
            i32.add
            local.set 61
            local.get 61
            i32.const 6
            i32.store8
            global.get $g1
            i32.const 13
            i32.add
            global.set $g1
            local.get 61
            local.get $h
            i32.store offset=1
            local.get 61
            local.get $next_a
            i32.load
            i32.store offset=5
            local.get 61
            local.get $next_a
            i32.load offset=4
            i32.store offset=9
          end
          br 0
        end
      end
    end
    local.get $old
    i32.load offset=28
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get $old
      i32.load offset=16
    else
      block (result i32)
        i32.const 1148
      end
    end
    local.set $old_text
    local.get $next
    i32.load offset=24
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get $next
      i32.load offset=12
    else
      block (result i32)
        i32.const 1148
      end
    end
    local.set $next_text
    local.get $old_text
    local.get $next_text
    call $__rt_str_eq
    i32.eqz
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g1
      i32.add
      local.set 62
      local.get 62
      i32.const 1
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 62
      local.get $h
      i32.store offset=1
      local.get 62
      local.get $next_text
      i32.store offset=5
      local.get $next
      i32.load offset=24
      i32.load
      i32.const 0
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
    end
    i32.const 0
    local.set $has_keys
    block
      local.get $old
      i32.load offset=28
      local.set $__for_list.16
      i32.const 0
      local.set $__for_idx.17
      block
        loop
          local.get $__for_idx.17
          local.get $__for_list.16
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list.16
          local.set 63
          local.get $__for_idx.17
          local.set 64
          local.get 64
          local.get 63
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 64
            local.get 63
            call $__rt_trap
            i32.const -3
            i32.const 432
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 63
          i32.load offset=8
          local.get 64
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $oc
          local.get $__for_idx.17
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 65
          local.get 65
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 432
            i32.const 262149
            call $__rt_trap
            unreachable
          end
          local.get 65
          i32.wrap_i64
          local.set $__for_idx.17
          local.get $oc
          i32.load offset=8
          i32.const 1148
          call $__rt_str_eq
          i32.eqz
          if
            i32.const 1
            local.set $has_keys
            br 2
          end
          br 0
        end
      end
    end
    local.get $has_keys
    i32.eqz
    if
      block
        local.get $next
        i32.load offset=24
        local.set $__for_list.19
        i32.const 0
        local.set $__for_idx.20
        block
          loop
            local.get $__for_idx.20
            local.get $__for_list.19
            i32.load
            i32.lt_s
            i32.eqz
            br_if 1
            local.get $__for_list.19
            local.set 66
            local.get $__for_idx.20
            local.set 67
            local.get 67
            local.get 66
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 67
              local.get 66
              call $__rt_trap
              i32.const -3
              i32.const 439
              i32.const 262153
              call $__rt_trap
              unreachable
            end
            local.get 66
            i32.load offset=8
            local.get 67
            i32.const 4
            i32.mul
            i32.add
            i32.load
            local.set $nc
            local.get $__for_idx.20
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 68
            local.get 68
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 439
              i32.const 262153
              call $__rt_trap
              unreachable
            end
            local.get 68
            i32.wrap_i64
            local.set $__for_idx.20
            local.get $nc
            i32.load offset=4
            i32.const 1148
            call $__rt_str_eq
            i32.eqz
            if
              i32.const 1
              local.set $has_keys
              br 2
            end
            br 0
          end
        end
      end
    end
    local.get $old
    i32.load offset=28
    i32.load
    local.set $old_len
    local.get $next
    i32.load offset=24
    i32.load
    local.set $next_len
    i32.const 12
    call $__rt_alloc
    local.set 69
    i32.const 16
    call $__rt_alloc
    local.set 70
    local.get 69
    i32.const 0
    i32.store
    local.get 69
    i32.const 4
    i32.store offset=4
    local.get 69
    local.get 70
    i32.store offset=8
    local.get 69
    local.set $patched
    local.get $has_keys
    i32.eqz
    if
      local.get $old_len
      local.get $next_len
      i32.lt_s
      if (result i32)
        local.get $old_len
      else
        block (result i32)
          local.get $next_len
        end
      end
      local.set $min_len
      i32.const 0
      local.set $i
      block
        loop
          local.get $i
          local.get $min_len
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $patched
          local.get $h
          local.get $old
          i32.load offset=28
          local.set 71
          local.get $i
          local.set 72
          local.get 72
          local.get 71
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 72
            local.get 71
            call $__rt_trap
            i32.const -3
            i32.const 455
            i32.const 262183
            call $__rt_trap
            unreachable
          end
          local.get 71
          i32.load offset=8
          local.get 72
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.get $next
          i32.load offset=24
          local.set 73
          local.get $i
          local.set 74
          local.get 74
          local.get 73
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 74
            local.get 73
            call $__rt_trap
            i32.const -3
            i32.const 455
            i32.const 262200
            call $__rt_trap
            unreachable
          end
          local.get 73
          i32.load offset=8
          local.get 74
          i32.const 4
          i32.mul
          i32.add
          i32.load
          call $ui_patch
          call $__rt_list_push_4
          local.get $i
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 75
          local.get 75
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 456
            i32.const 262161
            call $__rt_trap
            unreachable
          end
          local.get 75
          i32.wrap_i64
          local.set $i
          br 0
        end
      end
      block
        loop
          local.get $i
          local.get $next_len
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $patched
          local.get $h
          local.get $next
          i32.load offset=24
          local.set 76
          local.get $i
          local.set 77
          local.get 77
          local.get 76
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 77
            local.get 76
            call $__rt_trap
            i32.const -3
            i32.const 459
            i32.const 262190
            call $__rt_trap
            unreachable
          end
          local.get 76
          i32.load offset=8
          local.get 77
          i32.const 4
          i32.mul
          i32.add
          i32.load
          i32.const 0
          call $ui_mount_before
          call $__rt_list_push_4
          local.get $i
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 78
          local.get 78
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 460
            i32.const 262161
            call $__rt_trap
            unreachable
          end
          local.get 78
          i32.wrap_i64
          local.set $i
          br 0
        end
      end
      local.get $next_len
      local.set $j
      block
        loop
          local.get $j
          local.get $old_len
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $old
          i32.load offset=28
          local.set 79
          local.get $j
          local.set 80
          local.get 80
          local.get 79
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 80
            local.get 79
            call $__rt_trap
            i32.const -3
            i32.const 464
            i32.const 262168
            call $__rt_trap
            unreachable
          end
          local.get 79
          i32.load offset=8
          local.get 80
          i32.const 4
          i32.mul
          i32.add
          i32.load
          call $ui_unmount
          local.get $j
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 81
          local.get 81
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 465
            i32.const 262161
            call $__rt_trap
            unreachable
          end
          local.get 81
          i32.wrap_i64
          local.set $j
          br 0
        end
      end
    else
      block
        i32.const 12
        call $__rt_alloc
        local.set 82
        i32.const 16
        call $__rt_alloc
        local.set 83
        local.get 82
        i32.const 0
        i32.store
        local.get 82
        i32.const 4
        i32.store offset=4
        local.get 82
        local.get 83
        i32.store offset=8
        local.get 82
        local.set $used
        i32.const 0
        local.set $u
        block
          loop
            local.get $u
            local.get $old_len
            i32.lt_s
            i32.eqz
            br_if 1
            local.get $used
            i32.const 0
            call $__rt_list_push_4
            local.get $u
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 84
            local.get 84
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 472
              i32.const 262161
              call $__rt_trap
              unreachable
            end
            local.get 84
            i32.wrap_i64
            local.set $u
            br 0
          end
        end
        i32.const 12
        call $__rt_alloc
        local.set 85
        i32.const 16
        call $__rt_alloc
        local.set 86
        local.get 85
        i32.const 0
        i32.store
        local.get 85
        i32.const 4
        i32.store offset=4
        local.get 85
        local.get 86
        i32.store offset=8
        local.get 85
        local.set $match_idx
        i32.const 0
        local.set $low
        i32.const 12
        call $__rt_alloc
        local.set 87
        i32.const 16
        call $__rt_alloc
        local.set 88
        local.get 87
        i32.const 0
        i32.store
        local.get 87
        i32.const 4
        i32.store offset=4
        local.get 87
        local.get 88
        i32.store offset=8
        local.get 87
        local.set $heads
        i32.const 12
        call $__rt_alloc
        local.set 89
        i32.const 16
        call $__rt_alloc
        local.set 90
        local.get 89
        i32.const 0
        i32.store
        local.get 89
        i32.const 4
        i32.store offset=4
        local.get 89
        local.get 90
        i32.store offset=8
        local.get 89
        local.set $chain
        i32.const 0
        local.set $ni
        block
          loop
            local.get $ni
            local.get $next_len
            i32.lt_s
            i32.eqz
            br_if 1
            local.get $next
            i32.load offset=24
            local.set 91
            local.get $ni
            local.set 92
            local.get 92
            local.get 91
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 92
              local.get 91
              call $__rt_trap
              i32.const -3
              i32.const 482
              i32.const 262166
              call $__rt_trap
              unreachable
            end
            local.get 91
            i32.load offset=8
            local.get 92
            i32.const 4
            i32.mul
            i32.add
            i32.load
            local.set $nc.35
            block
              loop
                local.get $low
                local.get $old_len
                i32.lt_s
                if (result i32)
                  local.get $used
                  local.set 93
                  local.get $low
                  local.set 94
                  local.get 94
                  local.get 93
                  i32.load
                  i32.ge_u
                  if
                    i32.const -4
                    local.get 94
                    local.get 93
                    call $__rt_trap
                    i32.const -3
                    i32.const 483
                    i32.const 262181
                    call $__rt_trap
                    unreachable
                  end
                  local.get 93
                  i32.load offset=8
                  local.get 94
                  i32.const 4
                  i32.mul
                  i32.add
                  i32.load
                else
                  i32.const 0
                end
                i32.eqz
                br_if 1
                local.get $low
                i64.extend_i32_s
                i64.const 1
                i64.add
                local.tee 95
                local.get 95
                i32.wrap_i64
                i64.extend_i32_s
                i64.ne
                if
                  i32.const -1
                  i32.const 484
                  i32.const 262167
                  call $__rt_trap
                  unreachable
                end
                local.get 95
                i32.wrap_i64
                local.set $low
                br 0
              end
            end
            i32.const -1
            local.set $found
            local.get $low
            local.get $old_len
            i32.lt_s
            if
              block (result i32)
                local.get $old
                i32.load offset=28
                local.set 96
                local.get $low
                local.set 97
                local.get 97
                local.get 96
                i32.load
                i32.ge_u
                if
                  i32.const -4
                  local.get 97
                  local.get 96
                  call $__rt_trap
                  i32.const -3
                  i32.const 488
                  i32.const 262176
                  call $__rt_trap
                  unreachable
                end
                local.get 96
                i32.load offset=8
                local.get 97
                i32.const 4
                i32.mul
                i32.add
                i32.load
                local.set $__inl_old
                local.get $nc.35
                local.set $__inl_next
                local.get $__inl_old
                i32.load offset=8
                local.get $__inl_next
                i32.load offset=4
                call $__rt_str_eq
                if (result i32)
                  local.get $__inl_old
                  i32.load offset=4
                  local.get $__inl_next
                  i32.load
                  call $__rt_str_eq
                else
                  i32.const 0
                end
              end
              if
                local.get $low
                local.set $found
              else
                block
                  local.get $heads
                  i32.load
                  i32.const 0
                  i32.eq
                  if
                    local.get $old
                    i32.load offset=28
                    local.get $chain
                    call $ui_index_keys
                    local.set $heads
                  end
                  local.get $heads
                  local.set 98
                  local.get $nc.35
                  i32.load offset=4
                  call $ui_key_hash
                  local.set 100
                  local.get $heads
                  i32.load
                  local.tee 101
                  i32.eqz
                  if
                    i32.const -5
                    i32.const 494
                    i32.const 262184
                    call $__rt_trap
                    unreachable
                  end
                  local.get 100
                  local.get 101
                  i32.rem_s
                  local.set 99
                  local.get 99
                  local.get 98
                  i32.load
                  i32.ge_u
                  if
                    i32.const -4
                    local.get 99
                    local.get 98
                    call $__rt_trap
                    i32.const -3
                    i32.const 494
                    i32.const 262178
                    call $__rt_trap
                    unreachable
                  end
                  local.get 98
                  i32.load offset=8
                  local.get 99
                  i32.const 4
                  i32.mul
                  i32.add
                  i32.load
                  local.set $oi
                  block
                    loop
                      local.get $oi
                      i32.const 0
                      i32.ge_s
                      i32.eqz
                      br_if 1
                      local.get $used
                      local.set 102
                      local.get $oi
                      local.set 103
                      local.get 103
                      local.get 102
                      i32.load
                      i32.ge_u
                      if
                        i32.const -4
                        local.get 103
                        local.get 102
                        call $__rt_trap
                        i32.const -3
                        i32.const 496
                        i32.const 262176
                        call $__rt_trap
                        unreachable
                      end
                      local.get 102
                      i32.load offset=8
                      local.get 103
                      i32.const 4
                      i32.mul
                      i32.add
                      i32.load
                      i32.eqz
                      if (result i32)
                        block (result i32)
                          local.get $old
                          i32.load offset=28
                          local.set 104
                          local.get $oi
                          local.set 105
                          local.get 105
                          local.get 104
                          i32.load
                          i32.ge_u
                          if
                            i32.const -4
                            local.get 105
                            local.get 104
                            call $__rt_trap
                            i32.const -3
                            i32.const 496
                            i32.const 262201
                            call $__rt_trap
                            unreachable
                          end
                          local.get 104
                          i32.load offset=8
                          local.get 105
                          i32.const 4
                          i32.mul
                          i32.add
                          i32.load
                          local.set $__inl_old.50
                          local.get $nc.35
                          local.set $__inl_next.51
                          local.get $__inl_old.50
                          i32.load offset=8
                          local.get $__inl_next.51
                          i32.load offset=4
                          call $__rt_str_eq
                          if (result i32)
                            local.get $__inl_old.50
                            i32.load offset=4
                            local.get $__inl_next.51
                            i32.load
                            call $__rt_str_eq
                          else
                            i32.const 0
                          end
                        end
                      else
                        i32.const 0
                      end
                      if
                        local.get $oi
                        local.set $found
                        br 2
                      end
                      local.get $chain
                      local.set 106
                      local.get $oi
                      local.set 107
                      local.get 107
                      local.get 106
                      i32.load
                      i32.ge_u
                      if
                        i32.const -4
                        local.get 107
                        local.get 106
                        call $__rt_trap
                        i32.const -3
                        i32.const 500
                        i32.const 262174
                        call $__rt_trap
                        unreachable
                      end
                      local.get 106
                      i32.load offset=8
                      local.get 107
                      i32.const 4
                      i32.mul
                      i32.add
                      i32.load
                      local.set $oi
                      br 0
                    end
                  end
                end
              end
            end
            local.get $found
            i32.const 0
            i32.ge_s
            if
              local.get $used
              local.set 108
              local.get $found
              local.set 109
              i32.const 1
              local.set 110
              local.get 109
              local.get 108
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 109
                local.get 108
                call $__rt_trap
                i32.const -3
                i32.const 505
                i32.const 262161
                call $__rt_trap
                unreachable
              end
              local.get 108
              i32.load offset=8
              local.get 109
              i32.const 4
              i32.mul
              i32.add
              local.get 110
              i32.store
            end
            local.get $match_idx
            local.get $found
            call $__rt_list_push_4
            local.get $ni
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 111
            local.get 111
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 508
              i32.const 262162
              call $__rt_trap
              unreachable
            end
            local.get 111
            i32.wrap_i64
            local.set $ni
            br 0
          end
        end
        i32.const 0
        local.set $oi.38
        block
          loop
            local.get $oi.38
            local.get $old_len
            i32.lt_s
            i32.eqz
            br_if 1
            local.get $used
            local.set 112
            local.get $oi.38
            local.set 113
            local.get 113
            local.get 112
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 113
              local.get 112
              call $__rt_trap
              i32.const -3
              i32.const 512
              i32.const 262164
              call $__rt_trap
              unreachable
            end
            local.get 112
            i32.load offset=8
            local.get 113
            i32.const 4
            i32.mul
            i32.add
            i32.load
            i32.eqz
            if
              local.get $old
              i32.load offset=28
              local.set 114
              local.get $oi.38
              local.set 115
              local.get 115
              local.get 114
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 115
                local.get 114
                call $__rt_trap
                i32.const -3
                i32.const 513
                i32.const 262172
                call $__rt_trap
                unreachable
              end
              local.get 114
              i32.load offset=8
              local.get 115
              i32.const 4
              i32.mul
              i32.add
              i32.load
              call $ui_unmount
            end
            local.get $oi.38
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 116
            local.get 116
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 515
              i32.const 262162
              call $__rt_trap
              unreachable
            end
            local.get 116
            i32.wrap_i64
            local.set $oi.38
            br 0
          end
        end
        i32.const 12
        call $__rt_alloc
        local.set 117
        i32.const 16
        call $__rt_alloc
        local.set 118
        local.get 117
        i32.const 0
        i32.store
        local.get 117
        i32.const 4
        i32.store offset=4
        local.get 117
        local.get 118
        i32.store offset=8
        local.get 117
        local.set $rev_patched
        i32.const 0
        local.set $next_ref
        local.get $old_len
        local.set $last_kept
        local.get $next_len
        local.set $rk
        block
          loop
            local.get $rk
            i32.const 0
            i32.gt_s
            i32.eqz
            br_if 1
            local.get $rk
            i64.extend_i32_s
            i64.const 1
            i64.sub
            local.tee 119
            local.get 119
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 523
              i32.const 262162
              call $__rt_trap
              unreachable
            end
            local.get 119
            i32.wrap_i64
            local.set $rk
            local.get $match_idx
            local.set 120
            local.get $rk
            local.set 121
            local.get 121
            local.get 120
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 121
              local.get 120
              call $__rt_trap
              i32.const -3
              i32.const 524
              i32.const 262166
              call $__rt_trap
              unreachable
            end
            local.get 120
            i32.load offset=8
            local.get 121
            i32.const 4
            i32.mul
            i32.add
            i32.load
            local.set $mi
            local.get $mi
            i32.const 0
            i32.ge_s
            if (result i32)
              local.get $old
              i32.load offset=28
              local.set 122
              local.get $mi
              local.set 123
              local.get 123
              local.get 122
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 123
                local.get 122
                call $__rt_trap
                i32.const -3
                i32.const 526
                i32.const 262183
                call $__rt_trap
                unreachable
              end
              local.get 122
              i32.load offset=8
              local.get 123
              i32.const 4
              i32.mul
              i32.add
              i32.load
              local.get $next
              i32.load offset=24
              local.set 124
              local.get $rk
              local.set 125
              local.get 125
              local.get 124
              i32.load
              i32.ge_u
              if
                i32.const -4
                local.get 125
                local.get 124
                call $__rt_trap
                i32.const -3
                i32.const 526
                i32.const 262201
                call $__rt_trap
                unreachable
              end
              local.get 124
              i32.load offset=8
              local.get 125
              i32.const 4
              i32.mul
              i32.add
              i32.load
              call $ui_patch_same
              local.set $p
              local.get $mi
              local.get $last_kept
              i32.lt_s
              if
                local.get $mi
                local.set $last_kept
              else
                block
                  local.get $h
                  local.get $p
                  i32.load
                  local.get $next_ref
                  call $dom_insert_before
                end
              end
              local.get $p
            else
              block (result i32)
                local.get $h
                local.get $next
                i32.load offset=24
                local.set 126
                local.get $rk
                local.set 127
                local.get 127
                local.get 126
                i32.load
                i32.ge_u
                if
                  i32.const -4
                  local.get 127
                  local.get 126
                  call $__rt_trap
                  i32.const -3
                  i32.const 534
                  i32.const 262180
                  call $__rt_trap
                  unreachable
                end
                local.get 126
                i32.load offset=8
                local.get 127
                i32.const 4
                i32.mul
                i32.add
                i32.load
                local.get $next_ref
                call $ui_mount_before
              end
            end
            local.set $m
            local.get $rev_patched
            local.get $m
            call $__rt_list_push_4
            local.get $m
            i32.load
            local.set $next_ref
            br 0
          end
        end
        local.get $rev_patched
        i32.load
        local.set $fk
        block
          loop
            local.get $fk
            i32.const 0
            i32.gt_s
            i32.eqz
            br_if 1
            local.get $fk
            i64.extend_i32_s
            i64.const 1
            i64.sub
            local.tee 128
            local.get 128
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 541
              i32.const 262162
              call $__rt_trap
              unreachable
            end
            local.get 128
            i32.wrap_i64
            local.set $fk
            local.get $patched
            local.get $rev_patched
            local.set 129
            local.get $fk
            local.set 130
            local.get 130
            local.get 129
            i32.load
            i32.ge_u
            if
              i32.const -4
              local.get 130
              local.get 129
              call $__rt_trap
              i32.const -3
              i32.const 542
              i32.const 262171
              call $__rt_trap
              unreachable
            end
            local.get 129
            i32.load offset=8
            local.get 130
            i32.const 4
            i32.mul
            i32.add
            i32.load
            call $__rt_list_push_4
            br 0
          end
        end
      end
    end
    local.get $next
    i32.load
    i32.const 1488
    call $__rt_str_eq
    if (result i32)
      local.get $next
      i32.load offset=16
      i32.const 1148
      call $__rt_str_eq
      i32.eqz
    else
      i32.const 0
    end
    if (result i32)
      local.get $old
      i32.load offset=28
      local.get $next
      i32.load offset=24
      call $ui_same_options
      i32.eqz
    else
      i32.const 0
    end
    local.set $reset_select
    local.get $old
    i32.load offset=20
    local.get $next
    i32.load offset=16
    call $__rt_str_eq
    i32.eqz
    if (result i32)
      i32.const 1
    else
      local.get $reset_select
    end
    if
      global.get $g1
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g1
      i32.add
      local.set 131
      local.get 131
      i32.const 10
      i32.store8
      global.get $g1
      i32.const 9
      i32.add
      global.set $g1
      local.get 131
      local.get $h
      i32.store offset=1
      local.get 131
      local.get $next
      i32.load offset=16
      i32.store offset=5
    end
    local.get $h
    local.get $next
    local.get $patched
    i32.const 16
    call $__rt_alloc
    local.set 132
    local.get 132
    i32.const 1
    i32.store
    local.get 132
    local.get $old
    i32.store offset=8
    local.get 132
    return_call $ui_mounted
  )
  (func $ui_patch (;31;) (type 6) (param $parent i32) (param $old i32) (param $next i32) (result i32)
    (local $m i32)
    local.get $old
    i32.load offset=4
    local.get $next
    i32.load
    call $__rt_str_eq
    i32.eqz
    if (result i32)
      i32.const 1
    else
      local.get $old
      i32.load offset=8
      local.get $next
      i32.load offset=4
      call $__rt_str_eq
      i32.eqz
    end
    if
      local.get $parent
      local.get $next
      local.get $old
      i32.load
      call $ui_mount_before
      local.set $m
      local.get $old
      call $ui_unmount
      local.get $m
      return
    end
    local.get $old
    local.get $next
    return_call $ui_patch_same
  )
  (func $ui_render (;32;) (type 6) (param $root_handle i32) (param $prev i32) (param $next i32) (result i32)
    (local $__match i32) (local $old i32) (local $mounted i32) (local $__inl_parent i32) (local $__inl_node i32)
    i32.const 0
    global.set $g1
    local.get $prev
    local.set $__match
    local.get $__match
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get $__match
      i32.load offset=8
      local.set $old
      local.get $root_handle
      local.get $old
      local.get $next
      call $ui_patch
    else
      block (result i32)
        local.get $root_handle
        local.set $__inl_parent
        local.get $next
        local.set $__inl_node
        local.get $__inl_parent
        local.get $__inl_node
        i32.const 0
        call $ui_mount_before
      end
    end
    local.set $mounted
    call $__rt_cmd_flush
    local.get $mounted
  )
  (func $app_clear (;33;) (type 4) (param $root i32)
    (local i32)
    i32.const 0
    global.set $g1
    global.get $g1
    i32.const 5
    i32.add
    i32.const 1008
    i32.gt_s
    if
      call $__rt_cmd_flush
    end
    i32.const 16
    global.get $g1
    i32.add
    local.set 1
    local.get 1
    i32.const 7
    i32.store8
    global.get $g1
    i32.const 5
    i32.add
    global.set $g1
    local.get 1
    local.get $root
    i32.store offset=1
    call $__rt_cmd_flush
  )
  (func $row (;34;) (type 1) (param $t i32) (param $send i32) (result i32)
    (local i32) (local i32) (local i32)
    local.get $t
    i32.load
    call $__rt_int_to_str
    i32.const 1500
    local.get $t
    i32.load offset=8
    if (result i32)
      i32.const 1508
    else
      block (result i32)
        i32.const 1524
      end
    end
    i32.const 12
    call $__rt_alloc
    local.set 2
    i32.const 16
    call $__rt_alloc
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
    i32.const 1148
    local.get $t
    i32.load offset=8
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 3
    i32.store
    local.get 4
    local.get $send
    i32.store offset=4
    local.get 4
    local.get $t
    i32.store offset=8
    local.get 4
    call $ui_checkbox
    i32.store
    local.get 3
    i32.const 1532
    i32.const 1148
    local.get $t
    i32.load offset=4
    call $ui_leaf
    i32.store offset=4
    local.get 2
    call $ui_el
    return_call $ui_keyed
  )
  (func $view (;35;) (type 1) (param $m i32) (param $send i32) (result i32)
    (local $shown i32) (local $tab i32) (local $__inl_m i32) (local $__inl_f i32) (local $__inl___match i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    block (result i32)
      local.get $m
      local.set $__inl_m
      local.get $__inl_m
      i32.load
      i32.const 8
      call $__rt_alloc
      local.set 7
      local.get 7
      i32.const 1
      i32.store
      local.get 7
      local.get $__inl_m
      i32.store offset=4
      local.get 7
      call $list_filter__S0
    end
    local.set $shown
    i32.const 8
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 4
    i32.store
    local.get 8
    local.get $send
    i32.store offset=4
    local.get 8
    local.set $tab
    i32.const 1540
    i32.const 1148
    i32.const 12
    call $__rt_alloc
    local.set 9
    i32.const 16
    call $__rt_alloc
    local.set 10
    local.get 9
    i32.const 4
    i32.store
    local.get 9
    i32.const 4
    i32.store offset=4
    local.get 9
    local.get 10
    i32.store offset=8
    local.get 10
    i32.const 1548
    i32.const 1148
    i32.const 12
    call $__rt_alloc
    local.set 11
    i32.const 16
    call $__rt_alloc
    local.set 12
    local.get 11
    i32.const 2
    i32.store
    local.get 11
    i32.const 4
    i32.store offset=4
    local.get 11
    local.get 12
    i32.store offset=8
    local.get 12
    i32.const 1560
    i32.const 1148
    i32.const 1572
    call $ui_leaf
    i32.store
    local.get 12
    i32.const 1532
    i32.const 1588
    block (result i32)
      local.get $m
      i32.load offset=8
      local.set $__inl_f
      local.get $__inl_f
      local.set $__inl___match
      local.get $__inl___match
      i32.load
      i32.const 0
      i32.eq
      if (result i32)
        i32.const 1096
      else
        local.get $__inl___match
        i32.load
        i32.const 1
        i32.eq
        if (result i32)
          i32.const 1108
        else
          i32.const 1124
        end
      end
    end
    i32.const 1600
    call $__rt_str_concat
    local.get $shown
    i32.load
    call $__rt_int_to_str
    call $__rt_str_concat
    call $ui_leaf
    i32.store offset=4
    local.get 11
    call $ui_el
    i32.store
    local.get 10
    i32.const 1608
    i32.const 1148
    i32.const 12
    call $__rt_alloc
    local.set 13
    i32.const 16
    call $__rt_alloc
    local.set 14
    local.get 13
    i32.const 3
    i32.store
    local.get 13
    i32.const 4
    i32.store offset=4
    local.get 13
    local.get 14
    i32.store offset=8
    local.get 14
    i32.const 8
    call $__rt_alloc
    local.set 15
    local.get 15
    i32.const 0
    i32.store
    local.get 15
    i32.store
    local.get 14
    i32.const 8
    call $__rt_alloc
    local.set 16
    local.get 16
    i32.const 1
    i32.store
    local.get 16
    i32.store offset=4
    local.get 14
    i32.const 8
    call $__rt_alloc
    local.set 17
    local.get 17
    i32.const 2
    i32.store
    local.get 17
    i32.store offset=8
    local.get 13
    local.get $tab
    call $list_map__E0_S4
    call $ui_el
    i32.store offset=4
    local.get 10
    i32.const 1616
    i32.const 1148
    local.get $shown
    i32.const 8
    call $__rt_alloc
    local.set 18
    local.get 18
    i32.const 6
    i32.store
    local.get 18
    local.get $send
    i32.store offset=4
    local.get 18
    call $list_map__S0_S4
    call $ui_el
    i32.store offset=8
    local.get 10
    i32.const 1624
    i32.const 1636
    i32.const 8
    call $__rt_alloc
    local.set 19
    local.get 19
    i32.const 7
    i32.store
    local.get 19
    local.get $send
    i32.store offset=4
    local.get 19
    call $ui_btn
    i32.store offset=12
    local.get 9
    return_call $ui_el
  )
  (func $init (;36;) (type 8)
    (local $__inl_selector i32) (local $__inl_init i32) (local $__inl_update i32) (local $__inl_view i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    block (result i32)
      i32.const 1656
      local.set $__inl_selector
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 4
        local.get 4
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
        i32.const 1024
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
        i32.const 1048
        i32.store offset=4
        local.get 8
        i32.const 0
        i32.store offset=8
        local.get 8
        i32.store offset=4
        local.get 5
        i32.store
        local.get 4
        i32.const 3
        i32.store offset=4
        local.get 4
        i32.const 8
        call $__rt_alloc
        local.set 9
        local.get 9
        i32.const 0
        i32.store
        local.get 9
        i32.store offset=8
        local.get 4
      end
      local.set $__inl_init
      i32.const 8
      call $__rt_alloc
      local.set 10
      local.get 10
      i32.const 8
      i32.store
      local.get 10
      local.set $__inl_update
      i32.const 8
      call $__rt_alloc
      local.set 11
      local.get 11
      i32.const 9
      i32.store
      local.get 11
      local.set $__inl_view
      local.get $__inl_selector
      local.get $__inl_init
      local.get $__inl_update
      local.get $__inl_view
      i32.const 8
      call $__rt_alloc
      local.set 12
      local.get 12
      i32.const 10
      i32.store
      local.get 12
      call $app_run_fx__S1_E1
    end
    drop
  )
  (func $list_add__S0 (;37;) (type 1) (param $xs i32) (param $v i32) (result i32)
    (local $out i32)
    local.get $xs
    i32.const 0
    local.get $xs
    i32.load
    call $list_slice__S0
    local.set $out
    local.get $out
    local.get $v
    call $__rt_list_push_4
    local.get $out
  )
  (func $list_slice__S0 (;38;) (type 6) (param $xs i32) (param $from i32) (param $to i32) (result i32)
    (local $out i32) (local $end i32) (local $i i32) (local i32) (local i32) (local i32) (local i32) (local i64)
    i32.const 12
    call $__rt_alloc
    local.set 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 6
    i32.const 0
    i32.store
    local.get 6
    i32.const 4
    i32.store offset=4
    local.get 6
    local.get 7
    i32.store offset=8
    local.get 6
    local.set $out
    local.get $to
    local.get $xs
    i32.load
    i32.lt_s
    if (result i32)
      local.get $to
    else
      block (result i32)
        local.get $xs
        i32.load
      end
    end
    local.set $end
    local.get $from
    i32.const 0
    i32.gt_s
    if (result i32)
      local.get $from
    else
      block (result i32)
        i32.const 0
      end
    end
    local.set $i
    block
      loop
        local.get $i
        local.get $end
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $out
        local.get $xs
        local.set 8
        local.get $i
        local.set 9
        local.get 9
        local.get 8
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 9
          local.get 8
          call $__rt_trap
          i32.const -3
          i32.const 91
          i32.const 131091
          call $__rt_trap
          unreachable
        end
        local.get 8
        i32.load offset=8
        local.get 9
        i32.const 4
        i32.mul
        i32.add
        i32.load
        call $__rt_list_push_4
        local.get $i
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 10
        local.get 10
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 92
          i32.const 131085
          call $__rt_trap
          unreachable
        end
        local.get 10
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    local.get $out
  )
  (func $__rt_lambda_88 (;39;) (type 1) (param $__env i32) (param $t i32) (result i32)
    (local $id i32) (local $__spread i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $id
    local.get $t
    i32.load
    local.get $id
    i32.eq
    if (result i32)
      block (result i32)
        local.get $t
        local.set $__spread
        i32.const 16
        call $__rt_alloc
        local.set 4
        local.get 4
        local.get $__spread
        i32.load
        i32.store
        local.get 4
        local.get $__spread
        i32.load offset=4
        i32.store offset=4
        local.get 4
        local.get $t
        i32.load offset=8
        i32.eqz
        i32.store offset=8
        local.get 4
      end
    else
      block (result i32)
        local.get $t
      end
    end
  )
  (func $list_map__S0_S0 (;40;) (type 1) (param $xs i32) (param $f i32) (result i32)
    (local $out i32) (local $__for_list i32) (local $__for_idx i32) (local $x i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 6
    i32.const 0
    i32.store
    local.get 6
    i32.const 4
    i32.store offset=4
    local.get 6
    local.get 7
    i32.store offset=8
    local.get 6
    local.set $out
    block
      local.get $xs
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 8
          local.get $__for_idx
          local.set 9
          local.get 9
          local.get 8
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 9
            local.get 8
            call $__rt_trap
            i32.const -3
            i32.const 4
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 8
          i32.load offset=8
          local.get 9
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $x
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 10
          local.get 10
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 4
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 10
          i32.wrap_i64
          local.set $__for_idx
          local.get $out
          local.get $f
          local.tee 11
          local.get $x
          local.get 11
          i32.load
          call_indirect (type 1)
          call $__rt_list_push_4
          br 0
        end
      end
    end
    local.get $out
  )
  (func $__rt_lambda_90 (;41;) (type 1) (param $__env i32) (param $t i32) (result i32)
    (local $m i32) (local $__match i32)
    local.get $__env
    i32.load offset=4
    local.set $m
    local.get $m
    i32.load offset=8
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      i32.const 1
    else
      local.get $__match
      i32.load
      i32.const 1
      i32.eq
      if (result i32)
        local.get $t
        i32.load offset=8
        i32.eqz
      else
        local.get $t
        i32.load offset=8
      end
    end
  )
  (func $list_filter__S0 (;42;) (type 1) (param $xs i32) (param $pred i32) (result i32)
    (local $out i32) (local $__for_list i32) (local $__for_idx i32) (local $x i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 6
    i32.const 0
    i32.store
    local.get 6
    i32.const 4
    i32.store offset=4
    local.get 6
    local.get 7
    i32.store offset=8
    local.get 6
    local.set $out
    block
      local.get $xs
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 8
          local.get $__for_idx
          local.set 9
          local.get 9
          local.get 8
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 9
            local.get 8
            call $__rt_trap
            i32.const -3
            i32.const 12
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 8
          i32.load offset=8
          local.get 9
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $x
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 10
          local.get 10
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 12
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 10
          i32.wrap_i64
          local.set $__for_idx
          local.get $pred
          local.tee 11
          local.get $x
          local.get 11
          i32.load
          call_indirect (type 1)
          if
            local.get $out
            local.get $x
            call $__rt_list_push_4
          end
          br 0
        end
      end
    end
    local.get $out
  )
  (func $__rt_lambda_93 (;43;) (type 2) (param $__env i32) (param $v i32)
    (local $on_check i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $on_check
    local.get $on_check
    local.tee 3
    local.get $v
    i32.const 1296
    call $__rt_str_eq
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_eq_LS2 (;44;) (type 1) (param $a i32) (param $b i32) (result i32)
    (local $__eq0 i32) (local $__inl_a i32) (local $__inl_b i32) (local i32) (local i32) (local i32) (local i32) (local i64)
    local.get $a
    i32.load
    local.get $b
    i32.load
    i32.ne
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set $__eq0
    block
      loop
        local.get $__eq0
        local.get $a
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        block (result i32)
          local.get $a
          local.set 5
          local.get $__eq0
          local.set 6
          local.get 6
          local.get 5
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 6
            local.get 5
            call $__rt_trap
            i32.const -3
            i32.const 1
            i32.const 1
            call $__rt_trap
            unreachable
          end
          local.get 5
          i32.load offset=8
          local.get 6
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $__inl_a
          local.get $b
          local.set 7
          local.get $__eq0
          local.set 8
          local.get 8
          local.get 7
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 8
            local.get 7
            call $__rt_trap
            i32.const -3
            i32.const 1
            i32.const 1
            call $__rt_trap
            unreachable
          end
          local.get 7
          i32.load offset=8
          local.get 8
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $__inl_b
          local.get $__inl_a
          i32.load
          local.get $__inl_b
          i32.load
          call $__rt_str_eq
          if (result i32)
            local.get $__inl_a
            i32.load offset=4
            local.get $__inl_b
            i32.load offset=4
            call $__rt_str_eq
          else
            i32.const 0
          end
        end
        i32.eqz
        if
          i32.const 0
          return
        end
        local.get $__eq0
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
          i32.const 1
          i32.const 1
          call $__rt_trap
          unreachable
        end
        local.get 9
        i32.wrap_i64
        local.set $__eq0
        br 0
      end
    end
    i32.const 1
  )
  (func $__rt_lambda_103 (;45;) (type 2) (param $__env i32) (param $_on i32)
    (local $send i32) (local $t i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $__env
    i32.load offset=8
    local.set $t
    local.get $send
    local.tee 4
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 5
    i32.const 1
    i32.store
    local.get 5
    local.get $t
    i32.load
    i32.store offset=8
    local.get 5
    local.get 4
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_104 (;46;) (type 1) (param $__env i32) (param $f i32) (result i32)
    (local $send i32) (local $__inl_f i32) (local $__inl___match i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    i32.const 1148
    block (result i32)
      local.get $f
      local.set $__inl_f
      local.get $__inl_f
      local.set $__inl___match
      local.get $__inl___match
      i32.load
      i32.const 0
      i32.eq
      if (result i32)
        i32.const 1096
      else
        local.get $__inl___match
        i32.load
        i32.const 1
        i32.eq
        if (result i32)
          i32.const 1108
        else
          i32.const 1124
        end
      end
    end
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 5
    i32.const 5
    i32.store
    local.get 5
    local.get $send
    i32.store offset=4
    local.get 5
    local.get $f
    i32.store offset=8
    local.get 5
    return_call $ui_btn
  )
  (func $__rt_lambda_105 (;47;) (type 4) (param $__env i32)
    (local $send i32) (local $f i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $__env
    i32.load offset=8
    local.set $f
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 2
    i32.store
    local.get 4
    local.get $f
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $list_map__E0_S4 (;48;) (type 1) (param $xs i32) (param $f i32) (result i32)
    (local $out i32) (local $__for_list i32) (local $__for_idx i32) (local $x i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 6
    i32.const 0
    i32.store
    local.get 6
    i32.const 4
    i32.store offset=4
    local.get 6
    local.get 7
    i32.store offset=8
    local.get 6
    local.set $out
    block
      local.get $xs
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 8
          local.get $__for_idx
          local.set 9
          local.get 9
          local.get 8
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 9
            local.get 8
            call $__rt_trap
            i32.const -3
            i32.const 4
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 8
          i32.load offset=8
          local.get 9
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $x
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 10
          local.get 10
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 4
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 10
          i32.wrap_i64
          local.set $__for_idx
          local.get $out
          local.get $f
          local.tee 11
          local.get $x
          local.get 11
          i32.load
          call_indirect (type 1)
          call $__rt_list_push_4
          br 0
        end
      end
    end
    local.get $out
  )
  (func $__rt_lambda_107 (;49;) (type 1) (param $__env i32) (param $t i32) (result i32)
    (local $send i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $t
    local.get $send
    return_call $row
  )
  (func $list_map__S0_S4 (;50;) (type 1) (param $xs i32) (param $f i32) (result i32)
    (local $out i32) (local $__for_list i32) (local $__for_idx i32) (local $x i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 6
    i32.const 0
    i32.store
    local.get 6
    i32.const 4
    i32.store offset=4
    local.get 6
    local.get 7
    i32.store offset=8
    local.get 6
    local.set $out
    block
      local.get $xs
      local.set $__for_list
      i32.const 0
      local.set $__for_idx
      block
        loop
          local.get $__for_idx
          local.get $__for_list
          i32.load
          i32.lt_s
          i32.eqz
          br_if 1
          local.get $__for_list
          local.set 8
          local.get $__for_idx
          local.set 9
          local.get 9
          local.get 8
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 9
            local.get 8
            call $__rt_trap
            i32.const -3
            i32.const 4
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 8
          i32.load offset=8
          local.get 9
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $x
          local.get $__for_idx
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 10
          local.get 10
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 4
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 10
          i32.wrap_i64
          local.set $__for_idx
          local.get $out
          local.get $f
          local.tee 11
          local.get $x
          local.get 11
          i32.load
          call_indirect (type 1)
          call $__rt_list_push_4
          br 0
        end
      end
    end
    local.get $out
  )
  (func $__rt_lambda_109 (;51;) (type 4) (param $__env i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 2
    i32.const 8
    call $__rt_alloc
    local.set 3
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    local.get 2
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_wrap_46 (;52;) (type 6) (param $__env i32) (param $p0 i32) (param $p1 i32) (result i32)
    local.get $p0
    local.get $p1
    return_call $update
  )
  (func $__rt_wrap_84 (;53;) (type 6) (param $__env i32) (param $p0 i32) (param $p1 i32) (result i32)
    local.get $p0
    local.get $p1
    return_call $view
  )
  (func $__rt_lambda_113 (;54;) (type 9) (param $__env i32) (param $_m i32) (param $_g i32) (param $_s i32)
    block
    end
  )
  (func $app_run_fx__S1_E1 (;55;) (type 10) (param $selector i32) (param $init i32) (param $update i32) (param $view i32) (param $effect i32) (result i32)
    (local $none i32) (local $rt_app i32) (local $send i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 1152
    local.set $none
    i32.const 24
    call $__rt_alloc
    local.set 8
    local.get 8
    local.get $selector
    call $dom_query
    i32.store
    local.get 8
    i32.const 12
    call $__rt_alloc
    local.set 9
    i32.const 16
    call $__rt_alloc
    local.set 10
    local.get 9
    i32.const 1
    i32.store
    local.get 9
    i32.const 4
    i32.store offset=4
    local.get 9
    local.get 10
    i32.store offset=8
    local.get 10
    local.get $init
    i32.store
    local.get 9
    i32.store offset=4
    local.get 8
    i32.const 12
    call $__rt_alloc
    local.set 11
    i32.const 16
    call $__rt_alloc
    local.set 12
    local.get 11
    i32.const 1
    i32.store
    local.get 11
    i32.const 4
    i32.store offset=4
    local.get 11
    local.get 12
    i32.store offset=8
    local.get 12
    local.get $none
    i32.store
    local.get 11
    i32.store offset=8
    local.get 8
    local.get $update
    i32.store offset=12
    local.get 8
    local.get $view
    i32.store offset=16
    local.get 8
    local.get $effect
    i32.store offset=20
    local.get 8
    local.set $rt_app
    i32.const 8
    call $__rt_alloc
    local.set 13
    local.get 13
    i32.const 11
    i32.store
    local.get 13
    local.get $rt_app
    i32.store offset=4
    local.get 13
    local.set $send
    local.get $rt_app
    local.get $init
    local.get $send
    call $app_draw__S1_E1
    local.get $send
  )
  (func $__rt_lambda_115 (;56;) (type 2) (param $__env i32) (param $m i32)
    (local $rt_app i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $rt_app
    local.get $m
    return_call $app_step__S1_E1
  )
  (func $app_step__S1_E1 (;57;) (type 2) (param $rt_app i32) (param $msg i32)
    (local $update i32) (local $effect i32) (local $send i32) (local $next i32) (local $__match i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $rt_app
    i32.load offset=12
    local.set $update
    local.get $rt_app
    i32.load offset=20
    local.set $effect
    i32.const 8
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 12
    i32.store
    local.get 7
    local.get $rt_app
    i32.store offset=4
    local.get 7
    local.set $send
    local.get $update
    local.tee 8
    local.get $rt_app
    i32.load offset=4
    local.set 9
    i32.const 0
    local.set 10
    local.get 10
    local.get 9
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 10
      local.get 9
      call $__rt_trap
      i32.const -3
      i32.const 62
      i32.const 196631
      call $__rt_trap
      unreachable
    end
    local.get 9
    i32.load offset=8
    local.get 10
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get $msg
    local.get 8
    i32.load
    call_indirect (type 6)
    local.set $next
    local.get $rt_app
    i32.load offset=8
    local.set 11
    i32.const 0
    local.set 12
    local.get 12
    local.get 11
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 12
      local.get 11
      call $__rt_trap
      i32.const -3
      i32.const 64
      i32.const 196619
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
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if
      local.get $rt_app
      i32.load
      call $app_clear
    else
      block
      end
    end
    local.get $rt_app
    local.get $next
    local.get $send
    call $app_draw__S1_E1
    local.get $rt_app
    i32.load offset=4
    local.set 13
    i32.const 0
    local.set 14
    local.get $next
    local.set 15
    local.get 14
    local.get 13
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 14
      local.get 13
      call $__rt_trap
      i32.const -3
      i32.const 70
      i32.const 196613
      call $__rt_trap
      unreachable
    end
    local.get 13
    i32.load offset=8
    local.get 14
    i32.const 4
    i32.mul
    i32.add
    local.get 15
    i32.store
    local.get $effect
    local.tee 16
    local.get $rt_app
    i32.load offset=4
    local.set 17
    i32.const 0
    local.set 18
    local.get 18
    local.get 17
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 18
      local.get 17
      call $__rt_trap
      i32.const -3
      i32.const 71
      i32.const 196620
      call $__rt_trap
      unreachable
    end
    local.get 17
    i32.load offset=8
    local.get 18
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get $msg
    local.get $send
    local.get 16
    i32.load
    return_call_indirect (type 9)
  )
  (func $__rt_lambda_117 (;58;) (type 2) (param $__env i32) (param $m i32)
    (local $rt_app i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $rt_app
    local.get $m
    return_call $app_step__S1_E1
  )
  (func $app_draw__S1_E1 (;59;) (type 3) (param $rt_app i32) (param $model i32) (param $send i32)
    (local $view i32) (local $tree i32) (local i32) (local i32) (local i32) (local i32)
    local.get $rt_app
    i32.load offset=16
    local.set $view
    local.get $view
    local.tee 5
    local.get $model
    local.get $send
    local.get 5
    i32.load
    call_indirect (type 6)
    local.set $tree
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 13
    i32.store
    local.get 6
    local.get $rt_app
    i32.store offset=4
    local.get 6
    local.get $tree
    i32.store offset=8
    local.get 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 14
    i32.store
    local.get 7
    local.get $rt_app
    i32.store offset=4
    local.get 7
    local.get $send
    i32.store offset=8
    local.get 7
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 15
    i32.store
    local.get 8
    local.get $rt_app
    i32.store offset=4
    local.get 8
    local.get $send
    i32.store offset=8
    local.get 8
    call $app_try
  )
  (func $__rt_lambda_119 (;60;) (type 4) (param $__env i32)
    (local $rt_app i32) (local $tree i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $__env
    i32.load offset=8
    local.set $tree
    block
      local.get $rt_app
      i32.load offset=8
      local.set 3
      i32.const 0
      local.set 4
      i32.const 16
      call $__rt_alloc
      local.set 6
      local.get 6
      i32.const 1
      i32.store
      local.get 6
      local.get $rt_app
      i32.load
      local.get $rt_app
      i32.load offset=8
      local.set 7
      i32.const 0
      local.set 8
      local.get 8
      local.get 7
      i32.load
      i32.ge_u
      if
        i32.const -4
        local.get 8
        local.get 7
        call $__rt_trap
        i32.const -3
        i32.const 21
        i32.const 196676
        call $__rt_trap
        unreachable
      end
      local.get 7
      i32.load offset=8
      local.get 8
      i32.const 4
      i32.mul
      i32.add
      i32.load
      local.get $tree
      call $ui_render
      i32.store offset=8
      local.get 6
      local.set 5
      local.get 4
      local.get 3
      i32.load
      i32.ge_u
      if
        i32.const -4
        local.get 4
        local.get 3
        call $__rt_trap
        i32.const -3
        i32.const 21
        i32.const 196622
        call $__rt_trap
        unreachable
      end
      local.get 3
      i32.load offset=8
      local.get 4
      i32.const 4
      i32.mul
      i32.add
      local.get 5
      i32.store
    end
  )
  (func $__rt_lambda_120 (;61;) (type 4) (param $__env i32)
    (local $rt_app i32) (local $send i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $__env
    i32.load offset=8
    local.set $send
    block
      local.get $rt_app
      local.get $send
      return_call $app_restore__S1_E1
    end
  )
  (func $app_restore__S1_E1 (;62;) (type 2) (param $rt_app i32) (param $send i32)
    (local $prev i32) (local $none i32) (local $__match i32) (local $old i32) (local $view i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $rt_app
    i32.load offset=8
    local.set 7
    i32.const 0
    local.set 8
    local.get 8
    local.get 7
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 8
      local.get 7
      call $__rt_trap
      i32.const -3
      i32.const 44
      i32.const 196624
      call $__rt_trap
      unreachable
    end
    local.get 7
    i32.load offset=8
    local.get 8
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.set $prev
    i32.const 1152
    local.set $none
    local.get $rt_app
    i32.load offset=8
    local.set 9
    i32.const 0
    local.set 10
    local.get $none
    local.set 11
    local.get 10
    local.get 9
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 10
      local.get 9
      call $__rt_trap
      i32.const -3
      i32.const 46
      i32.const 196613
      call $__rt_trap
      unreachable
    end
    local.get 9
    i32.load offset=8
    local.get 10
    i32.const 4
    i32.mul
    i32.add
    local.get 11
    i32.store
    local.get $rt_app
    i32.load
    call $app_clear
    local.get $prev
    local.set $__match
    local.get $__match
    i32.load
    i32.const 1
    i32.eq
    if
      local.get $__match
      i32.load offset=8
      local.set $old
      block
        local.get $old
        call $ui_unmount
        local.get $rt_app
        i32.load offset=16
        local.set $view
        local.get $rt_app
        i32.load offset=8
        local.set 12
        i32.const 0
        local.set 13
        i32.const 16
        call $__rt_alloc
        local.set 15
        local.get 15
        i32.const 1
        i32.store
        local.get 15
        local.get $rt_app
        i32.load
        local.get $none
        local.get $view
        local.tee 16
        local.get $rt_app
        i32.load offset=4
        local.set 17
        i32.const 0
        local.set 18
        local.get 18
        local.get 17
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 18
          local.get 17
          call $__rt_trap
          i32.const -3
          i32.const 52
          i32.const 196686
          call $__rt_trap
          unreachable
        end
        local.get 17
        i32.load offset=8
        local.get 18
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.get $send
        local.get 16
        i32.load
        call_indirect (type 6)
        call $ui_render
        i32.store offset=8
        local.get 15
        local.set 14
        local.get 13
        local.get 12
        i32.load
        i32.ge_u
        if
          i32.const -4
          local.get 13
          local.get 12
          call $__rt_trap
          i32.const -3
          i32.const 52
          i32.const 196621
          call $__rt_trap
          unreachable
        end
        local.get 12
        i32.load offset=8
        local.get 13
        i32.const 4
        i32.mul
        i32.add
        local.get 14
        i32.store
      end
    else
      block
      end
    end
  )
  (func $__rt_lambda_122 (;63;) (type 4) (param $__env i32)
    (local $rt_app i32) (local $send i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $__env
    i32.load offset=8
    local.set $send
    block
      local.get $rt_app
      local.get $send
      return_call $app_redraw__S1_E1
    end
  )
  (func $app_redraw__S1_E1 (;64;) (type 2) (param $rt_app i32) (param $send i32)
    (local $none i32) (local $view i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 1152
    local.set $none
    local.get $rt_app
    i32.load
    call $app_clear
    local.get $rt_app
    i32.load offset=16
    local.set $view
    local.get $rt_app
    i32.load offset=8
    local.set 4
    i32.const 0
    local.set 5
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 1
    i32.store
    local.get 7
    local.get $rt_app
    i32.load
    local.get $none
    local.get $view
    local.tee 8
    local.get $rt_app
    i32.load offset=4
    local.set 9
    i32.const 0
    local.set 10
    local.get 10
    local.get 9
    i32.load
    i32.ge_u
    if
      i32.const -4
      local.get 10
      local.get 9
      call $__rt_trap
      i32.const -3
      i32.const 38
      i32.const 196678
      call $__rt_trap
      unreachable
    end
    local.get 9
    i32.load offset=8
    local.get 10
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get $send
    local.get 8
    i32.load
    call_indirect (type 6)
    call $ui_render
    i32.store offset=8
    local.get 7
    local.set 6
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
      i32.const 38
      i32.const 196613
      call $__rt_trap
      unreachable
    end
    local.get 4
    i32.load offset=8
    local.get 5
    i32.const 4
    i32.mul
    i32.add
    local.get 6
    i32.store
  )
  (func $__rt_alloc (;65;) (type 0) (param i32) (result i32)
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
          local.tee 1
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
          local.set 2
          block
            loop
              local.get 2
              i32.eqz
              br_if 1
              local.get 2
              i32.load align=1
              local.get 0
              i32.const 16
              i32.add
              i32.ge_u
              if
                local.get 2
                local.get 2
                i32.load align=1
                local.get 0
                i32.sub
                local.tee 1
                i32.store align=1
                local.get 2
                local.get 1
                i32.add
                local.set 1
                br 5
              end
              local.get 2
              i32.load offset=8 align=1
              local.set 2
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
          local.tee 2
          if
            local.get 2
            i32.load offset=8 align=1
            global.set $g4
          else
            global.get $g5
            local.tee 2
            if
              local.get 2
              i32.load offset=8 align=1
              global.set $g5
            end
          end
          local.get 2
          global.set $g2
          local.get 2
          if
            local.get 2
            local.get 2
            i32.load align=1
            i32.add
            global.set $g3
            br 2
          end
          i32.const 0
          global.set $g3
        end
        global.get $g0
        local.tee 1
        local.get 0
        i32.add
        local.tee 2
        local.get 1
        i32.lt_u
        local.get 2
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
        local.get 2
        call $__rt_mem_ensure
        local.get 2
        global.set $g0
      end
    end
    local.get 1
    local.get 0
    i32.store align=1
    local.get 1
    i32.const 1
    i32.store offset=4 align=1
    local.get 1
    local.get 0
    i32.add
    local.set 0
    local.get 1
    i32.const 8
    i32.add
    local.tee 1
    local.set 2
    local.get 0
    local.get 2
    i32.sub
    i32.const 128
    i32.gt_u
    if
      local.get 2
      i32.const 0
      local.get 0
      local.get 2
      i32.sub
      memory.fill
    else
      block
        loop
          local.get 2
          local.get 0
          i32.ge_u
          br_if 1
          local.get 2
          i64.const 0
          i64.store align=1
          local.get 2
          i32.const 8
          i32.add
          local.set 2
          br 0
        end
      end
    end
    local.get 1
  )
  (func $__rt_memcpy (;66;) (type 3) (param i32) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 2
    memory.copy
  )
  (func $__rt_str_concat (;67;) (type 1) (param i32) (param i32) (result i32)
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
  (func $__rt_str_eq (;68;) (type 1) (param i32) (param i32) (result i32)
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
    local.set 2
    local.get 2
    local.get 1
    i32.load
    i32.ne
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set 3
    block
      loop
        local.get 3
        local.get 2
        i32.ge_s
        br_if 1
        local.get 0
        local.get 3
        i32.add
        i32.load8_u offset=4
        local.get 1
        local.get 3
        i32.add
        i32.load8_u offset=4
        i32.ne
        if
          i32.const 0
          return
        end
        local.get 3
        i32.const 1
        i32.add
        local.set 3
        br 0
      end
    end
    i32.const 1
  )
  (func $__rt_int_to_str (;69;) (type 0) (param i32) (result i32)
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
  (func $__rt_list_push_4 (;70;) (type 2) (param i32) (param i32)
    (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 2
    local.get 0
    i32.load offset=4
    local.set 3
    local.get 0
    i32.load offset=8
    local.set 4
    local.get 2
    local.get 3
    i32.eq
    if
      local.get 3
      i32.eqz
      if (result i32)
        i32.const 4
      else
        local.get 3
        i32.const 2
        i32.mul
      end
      local.set 5
      local.get 5
      i32.const 4
      i32.mul
      call $__rt_alloc
      local.set 6
      local.get 2
      i32.const 0
      i32.gt_s
      if
        local.get 6
        local.get 4
        local.get 2
        i32.const 4
        i32.mul
        call $__rt_memcpy
      end
      local.get 0
      local.get 5
      i32.store offset=4
      local.get 0
      local.get 6
      i32.store offset=8
      local.get 6
      local.set 4
    end
    local.get 4
    local.get 2
    i32.const 4
    i32.mul
    i32.add
    local.get 1
    i32.store
    local.get 0
    local.get 2
    i32.const 1
    i32.add
    i32.store
  )
  (func $__rt_cmd_flush (;71;) (type 8)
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
  (func $__rt_invoke_void (;72;) (type 4) (param i32)
    local.get 0
    local.get 0
    i32.load
    call_indirect (type 4)
  )
  (func $__rt_invoke_str (;73;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $__rt_alloc_str (;74;) (type 0) (param i32) (result i32)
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
  (func $__rt_mem_ensure (;75;) (type 4) (param i32)
    (local i32)
    local.get 0
    i32.const 1
    i32.sub
    i32.const 16
    i32.shr_u
    i32.const 1
    i32.add
    local.tee 1
    memory.size
    i32.gt_u
    if
      local.get 1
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
  (func $__rt_gc_due (;76;) (type 11) (result i32)
    global.get $g6
    global.get $g7
    i32.gt_u
  )
  (func $__rt_gc_begin (;77;) (type 8)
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
    i32.const 1712
    i32.sub
    i32.const 6
    i32.shr_u
    i32.add
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.tee 2
    global.set $g9
    local.get 2
    call $__rt_mem_ensure
    local.get 2
    local.get 0
    i32.sub
    i32.const 128
    i32.gt_u
    if
      local.get 0
      i32.const 0
      local.get 2
      local.get 0
      i32.sub
      memory.fill
    else
      block
        loop
          local.get 0
          local.get 2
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
    i32.const 1712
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
          local.get 1
          i32.const 1
          i32.add
          local.set 1
          local.get 0
          i32.const 1712
          i32.sub
          i32.const 3
          i32.shr_u
          local.set 2
          global.get $g8
          local.get 2
          i32.const 3
          i32.shr_u
          i32.add
          local.tee 3
          local.get 3
          i32.load8_u
          i32.const 1
          local.get 2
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
    local.get 1
    i32.const 2
    i32.shl
    i32.add
    call $__rt_mem_ensure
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
        call $__rt_gc_mark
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
        i32.const 1709
        i32.ge_u
        br_if 1
        local.get 0
        i32.load align=1
        call $__rt_gc_mark
        local.get 0
        i32.const 4
        i32.add
        local.set 0
        br 0
      end
    end
  )
  (func $__rt_gc_mark (;78;) (type 4) (param i32)
    (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.const 7
    i32.and
    if
      return
    end
    local.get 0
    i32.const 1720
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
    i32.const 1712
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
    local.tee 4
    i32.and
    i32.eqz
    if
      return
    end
    local.get 2
    local.get 3
    local.get 4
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
  (func $__rt_gc_end (;79;) (type 8)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    global.get $g8
    global.get $g0
    i32.const 1712
    i32.sub
    i32.const 6
    i32.shr_u
    i32.add
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.set 0
    block
      loop
        global.get $g9
        local.get 0
        i32.eq
        br_if 1
        global.get $g9
        i32.const 4
        i32.sub
        local.tee 1
        global.set $g9
        local.get 1
        i32.load align=1
        local.tee 1
        local.get 1
        i32.load align=1
        i32.add
        local.set 2
        local.get 1
        i32.const 8
        i32.add
        local.set 1
        block
          loop
            local.get 1
            local.get 2
            i32.ge_u
            br_if 1
            local.get 1
            i32.load align=1
            call $__rt_gc_mark
            local.get 1
            i32.const 4
            i32.add
            local.set 1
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
    i32.const 1712
    local.set 1
    block
      loop
        local.get 1
        global.get $g0
        i32.ge_u
        br_if 1
        local.get 1
        i32.load align=1
        local.set 5
        local.get 1
        i32.load offset=4 align=1
        i32.const 2
        i32.eq
        if
          local.get 1
          i32.const 1
          i32.store offset=4 align=1
          local.get 4
          local.get 5
          i32.add
          local.set 4
          local.get 3
          if
            local.get 3
            local.get 1
            local.get 3
            i32.sub
            local.tee 2
            i32.store align=1
            local.get 3
            i32.const 0
            i32.store offset=4 align=1
            local.get 2
            i32.const 8192
            i32.ge_u
            if
              local.get 3
              global.get $g5
              i32.store offset=8 align=1
              local.get 3
              global.set $g5
            else
              local.get 2
              i32.const 16
              i32.ge_u
              if
                local.get 3
                global.get $g4
                i32.store offset=8 align=1
                local.get 3
                global.set $g4
              end
            end
            i32.const 0
            local.set 3
          end
        else
          local.get 3
          i32.eqz
          if
            local.get 1
            local.set 3
          end
        end
        local.get 1
        local.get 5
        i32.add
        local.set 1
        br 0
      end
    end
    local.get 3
    if
      local.get 3
      global.set $g0
    end
    i32.const 0
    global.set $g6
    i32.const 402653184
    local.get 4
    i32.sub
    i32.const 0
    local.get 4
    i32.const 402653184
    i32.lt_u
    select
    i32.const 1
    i32.shr_u
    local.set 5
    local.get 4
    local.get 4
    i32.const 1073741824
    i32.lt_u
    i32.shl
    local.set 4
    local.get 4
    local.get 5
    local.get 4
    local.get 5
    i32.lt_u
    select
    local.set 4
    local.get 4
    i32.const 4194304
    local.get 4
    i32.const 4194304
    i32.gt_u
    select
    global.set $g7
  )
  (data (i32.const 1024) "\13\00\00\00Compilar rt+ a WASM\00\13\00\00\00Dibujar con std/app\00\13\00\00\00Tarea WebAssembly #\00\05\00\00\00Todas\00\00\00\0a\00\00\00Pendientes\00\00\0b\00\00\00Completadas\00\02\00\00\00--\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\06\00\00\00button\00\00\04\00\00\00type\04\00\00\00text\0b\00\00\00placeholder\00\05\00\00\00input\00\00\00\04\00\00\00form\01\00\00\00a\00\00\00\04\00\00\00href\05\00\00\00click\00\00\00\08\00\00\00checkbox\07\00\00\00checked\00\06\00\00\00change\00\00\04\00\00\00true\05\00\00\00focus\00\00\00\04\00\00\00blur\06\00\00\00scroll\00\00\07\00\00\00keydown\00\01\00\00\00\0a\00\00\00\02\00\00\00h2\00\00\0f\00\00\00rt-dialog-title\00\02\00\00\00id\00\00\06\00\00\00-title\00\00\0f\00\00\00aria-labelledby\00\06\00\00\00dialog\00\00\09\00\00\00rt-dialog\00\00\00\06\00\00\00cancel\00\00\05\00\00\00close\00\00\00\05\00\00\00class\00\00\00\06\00\00\00select\00\00\02\00\00\00li\00\00\09\00\00\00task done\00\00\00\04\00\00\00task\04\00\00\00span\04\00\00\00main\06\00\00\00header\00\00\06\00\00\00strong\00\00\09\00\00\00rt+ Tasks\00\00\00\06\00\00\00status\00\00\02\00\00\00: \00\00\03\00\00\00nav\00\02\00\00\00ul\00\00\07\00\00\00primary\00\0d\00\00\00Agregar tarea\00\00\00\04\00\00\00#app'\00\00\00el nombre de ui_var debe empezar por --\00")
)
