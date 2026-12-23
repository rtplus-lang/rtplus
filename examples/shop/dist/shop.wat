(module ;; shop
  (type (;0;) (func (param i32) (result i32)))
  (type (;1;) (func (param i32) (param i32) (result i32)))
  (type (;2;) (func (param i32) (param i32)))
  (type (;3;) (func (param i32) (param i32) (param i32)))
  (type (;4;) (func (param i32)))
  (type (;5;) (func (param i32) (param i32) (param i32) (param i32) (param i32)))
  (type (;6;) (func (param i32) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (type (;7;) (func (param f64) (result i32)))
  (type (;8;) (func (result i32)))
  (type (;9;) (func (param i32) (param i32) (param i32) (result i32)))
  (type (;10;) (func (param i32) (param i32) (param i32) (param i32) (param i32) (result i32)))
  (type (;11;) (func (param i32) (param i32) (param i32) (param i32) (result i32)))
  (type (;12;) (func))
  (type (;13;) (func (param i64) (result i32)))
  (type (;14;) (func (param i32) (param f64) (param i32) (result f64)))
  (type (;15;) (func (param i32) (param i32) (param i32) (param i32)))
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
  (import "rt" "http_request" (func $http_request (;13;) (type 6) (param i32) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "text_float" (func $text_float (;14;) (type 7) (param f64) (result i32)))
  (import "rt" "router_get_path" (func $router_get_path (;15;) (type 8) (result i32)))
  (import "rt" "router_push" (func $router_push (;16;) (type 4) (param i32)))
  (import "rt" "router_on_popstate" (func $router_on_popstate (;17;) (type 4) (param i32)))
  (import "rt" "__rt_trap" (func $__rt_trap (;18;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "dom_flush" (func $dom_flush (;19;) (type 2) (param i32) (param i32)))
  (table 23 23 funcref)
  (memory 1 8192)
  (global $g0 (mut i32) (i32.const 3280))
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
  (export "__rt_invoke_i32" (func $__rt_invoke_i32))
  (export "__rt_invoke_str" (func $__rt_invoke_str))
  (export "__rt_alloc_str" (func $__rt_alloc_str))
  (export "__rt_gc_due" (func $__rt_gc_due))
  (export "__rt_gc_begin" (func $__rt_gc_begin))
  (export "__rt_gc_mark" (func $__rt_gc_mark))
  (export "__rt_gc_end" (func $__rt_gc_end))
  (elem (i32.const 0) func $__rt_lambda_171 $__rt_lambda_176 $__rt_lambda_178 $__rt_lambda_179 $__rt_lambda_180 $__rt_lambda_181 $__rt_lambda_182 $__rt_lambda_183 $__rt_lambda_185 $__rt_lambda_186 $__rt_lambda_187 $__rt_lambda_188 $__rt_lambda_190 $__rt_lambda_191 $__rt_wrap_150 $__rt_wrap_155 $__rt_wrap_152 $__rt_lambda_196 $__rt_lambda_198 $__rt_lambda_200 $__rt_lambda_201 $__rt_lambda_203 $__rt_lambda_205)
  (func $ui_el (;20;) (type 9) (param $tag i32) (param $cls i32) (param $children i32) (result i32)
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
    i32.const 1032
    i32.store offset=4
    local.get 6
    local.get $cls
    i32.store offset=8
    local.get 6
    i32.const 1032
    i32.store offset=12
    local.get 6
    i32.const 1032
    i32.store offset=16
    local.get 6
    local.get $ea
    i32.store offset=20
    local.get 6
    local.get $children
    i32.store offset=24
    local.get 6
    i32.const 1036
    i32.store offset=28
    local.get 6
    i32.const 1036
    i32.store offset=32
    local.get 6
    i32.const 1036
    i32.store offset=36
    local.get 6
    i32.const 1036
    i32.store offset=40
    local.get 6
    i32.const 1036
    i32.store offset=44
    local.get 6
  )
  (func $ui_leaf (;21;) (type 9) (param $tag i32) (param $cls i32) (param $text i32) (result i32)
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
    i32.const 1032
    i32.store offset=4
    local.get 9
    local.get $cls
    i32.store offset=8
    local.get 9
    local.get $text
    i32.store offset=12
    local.get 9
    i32.const 1032
    i32.store offset=16
    local.get 9
    local.get $ea
    i32.store offset=20
    local.get 9
    local.get $ec
    i32.store offset=24
    local.get 9
    i32.const 1036
    i32.store offset=28
    local.get 9
    i32.const 1036
    i32.store offset=32
    local.get 9
    i32.const 1036
    i32.store offset=36
    local.get 9
    i32.const 1036
    i32.store offset=40
    local.get 9
    i32.const 1036
    i32.store offset=44
    local.get 9
  )
  (func $ui_btn (;22;) (type 9) (param $cls i32) (param $text i32) (param $cb i32) (result i32)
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
    i32.const 1052
    i32.store
    local.get 9
    i32.const 1032
    i32.store offset=4
    local.get 9
    local.get $cls
    i32.store offset=8
    local.get 9
    local.get $text
    i32.store offset=12
    local.get 9
    i32.const 1032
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
    i32.const 1036
    i32.store offset=32
    local.get 9
    i32.const 1036
    i32.store offset=36
    local.get 9
    i32.const 1036
    i32.store offset=40
    local.get 9
    i32.const 1036
    i32.store offset=44
    local.get 9
  )
  (func $ui_input (;23;) (type 10) (param $cls i32) (param $placeholder i32) (param $value i32) (param $on_input i32) (param $on_keydown i32) (result i32)
    (local $attrs i32) (local $ec i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 7
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 7
    i32.const 2
    i32.store
    local.get 7
    i32.const 4
    i32.store offset=4
    local.get 7
    local.get 8
    i32.store offset=8
    local.get 8
    i32.const 8
    call $__rt_alloc
    local.set 9
    local.get 9
    i32.const 1064
    i32.store
    local.get 9
    i32.const 1072
    i32.store offset=4
    local.get 9
    i32.store
    local.get 8
    i32.const 8
    call $__rt_alloc
    local.set 10
    local.get 10
    i32.const 1080
    i32.store
    local.get 10
    local.get $placeholder
    i32.store offset=4
    local.get 10
    i32.store offset=4
    local.get 7
    local.set $attrs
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
    local.set $ec
    i32.const 48
    call $__rt_alloc
    local.set 13
    local.get 13
    i32.const 1096
    i32.store
    local.get 13
    i32.const 1032
    i32.store offset=4
    local.get 13
    local.get $cls
    i32.store offset=8
    local.get 13
    i32.const 1032
    i32.store offset=12
    local.get 13
    local.get $value
    i32.store offset=16
    local.get 13
    local.get $attrs
    i32.store offset=20
    local.get 13
    local.get $ec
    i32.store offset=24
    local.get 13
    i32.const 1036
    i32.store offset=28
    local.get 13
    i32.const 16
    call $__rt_alloc
    local.set 14
    local.get 14
    i32.const 1
    i32.store
    local.get 14
    local.get $on_input
    i32.store offset=8
    local.get 14
    i32.store offset=32
    local.get 13
    i32.const 16
    call $__rt_alloc
    local.set 15
    local.get 15
    i32.const 1
    i32.store
    local.get 15
    local.get $on_keydown
    i32.store offset=8
    local.get 15
    i32.store offset=36
    local.get 13
    i32.const 1036
    i32.store offset=40
    local.get 13
    i32.const 1036
    i32.store offset=44
    local.get 13
  )
  (func $ui_form (;24;) (type 9) (param $cls i32) (param $on_submit i32) (param $children i32) (result i32)
    (local $ea i32) (local i32) (local i32) (local i32) (local i32)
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
    i32.const 1108
    i32.store
    local.get 6
    i32.const 1032
    i32.store offset=4
    local.get 6
    local.get $cls
    i32.store offset=8
    local.get 6
    i32.const 1032
    i32.store offset=12
    local.get 6
    i32.const 1032
    i32.store offset=16
    local.get 6
    local.get $ea
    i32.store offset=20
    local.get 6
    local.get $children
    i32.store offset=24
    local.get 6
    i32.const 1036
    i32.store offset=28
    local.get 6
    i32.const 1036
    i32.store offset=32
    local.get 6
    i32.const 1036
    i32.store offset=36
    local.get 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 1
    i32.store
    local.get 7
    local.get $on_submit
    i32.store offset=8
    local.get 7
    i32.store offset=40
    local.get 6
    i32.const 1036
    i32.store offset=44
    local.get 6
  )
  (func $ui_keyed (;25;) (type 1) (param $key i32) (param $node i32) (result i32)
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
  (func $ui_find_attr (;26;) (type 1) (param $attrs i32) (param $name i32) (result i32)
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
            i32.const 131077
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
            i32.const 131077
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
    i32.const 1036
  )
  (func $ui_mounted (;27;) (type 11) (param $h i32) (param $node i32) (param $children i32) (param $old i32) (result i32)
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
                i32.const 131085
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
                i32.const 131085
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
                i32.const 131098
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
  (func $ui_same_options (;28;) (type 1) (param $old i32) (param $next i32) (result i32)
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
          i32.const 131089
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
          i32.const 131089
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
          call $__rt_eq_LS0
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
          i32.const 131085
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
  (func $ui_mount_before (;29;) (type 9) (param $parent i32) (param $node i32) (param $ref_handle i32) (result i32)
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
    i32.const 1032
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
      i32.const 1360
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
            i32.const 131077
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
            i32.const 131077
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
      i32.const 1032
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
            i32.const 131077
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
            i32.const 131077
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
    i32.const 1032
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
    i32.const 1036
    return_call $ui_mounted
  )
  (func $ui_unmount (;30;) (type 4) (param $node i32)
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
            i32.const 131077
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
            i32.const 131077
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
  (func $ui_key_hash (;31;) (type 0) (param $key i32) (result i32)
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
          i32.const 131086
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
          i32.const 131085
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
          i32.const 131085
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
  (func $ui_index_keys (;32;) (type 1) (param $nodes i32) (param $chain i32) (result i32)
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
      i32.const 131088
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
      i32.const 131088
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
          i32.const 131085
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
            i32.const 131077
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
            i32.const 131077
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
          i32.const 131085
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
          i32.const 131101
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
          i32.const 131089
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
          i32.const 131098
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
          i32.const 131081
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
          i32.const 131081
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
  (func $ui_patch_same (;33;) (type 1) (param $old i32) (param $next i32) (result i32)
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
      i32.const 1032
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
          i32.const 1360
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
            i32.const 131077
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
            i32.const 131077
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
            i32.const 131077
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
            i32.const 131077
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
        i32.const 1032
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
        i32.const 1032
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
            i32.const 131077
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
            i32.const 131077
            call $__rt_trap
            unreachable
          end
          local.get 65
          i32.wrap_i64
          local.set $__for_idx.17
          local.get $oc
          i32.load offset=8
          i32.const 1032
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
              i32.const 131081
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
              i32.const 131081
              call $__rt_trap
              unreachable
            end
            local.get 68
            i32.wrap_i64
            local.set $__for_idx.20
            local.get $nc
            i32.load offset=4
            i32.const 1032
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
            i32.const 131111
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
            i32.const 131128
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
            i32.const 131089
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
            i32.const 131118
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
            i32.const 131089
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
            i32.const 131096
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
            i32.const 131089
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
              i32.const 131089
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
              i32.const 131094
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
                    i32.const 131109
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
                  i32.const 131095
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
                  i32.const 131104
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
                    i32.const 131112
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
                    i32.const 131106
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
                        i32.const 131104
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
                            i32.const 131129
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
                        i32.const 131102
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
                i32.const 131089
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
              i32.const 131090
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
              i32.const 131092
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
                i32.const 131100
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
              i32.const 131090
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
              i32.const 131090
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
              i32.const 131094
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
                i32.const 131111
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
                i32.const 131129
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
                  i32.const 131108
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
              i32.const 131090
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
              i32.const 131099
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
    i32.const 1372
    call $__rt_str_eq
    if (result i32)
      local.get $next
      i32.load offset=16
      i32.const 1032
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
  (func $ui_patch (;34;) (type 9) (param $parent i32) (param $old i32) (param $next i32) (result i32)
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
  (func $ui_render (;35;) (type 9) (param $root_handle i32) (param $prev i32) (param $next i32) (result i32)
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
  (func $app_clear (;36;) (type 4) (param $root i32)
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
  (func $json_write_str (;37;) (type 2) (param $s i32) (param $out i32)
    (local $n i32) (local $from i32) (local $i i32) (local $b i32) (local $__inl_n i32) (local $__inl_n.7 i32) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64)
    local.get $s
    i32.load
    local.set $n
    local.get $out
    i32.const 1520
    call $__rt_list_push_4
    i32.const 0
    local.set $from
    i32.const 0
    local.set $i
    block
      loop
        local.get $i
        local.get $n
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $s
        local.get $i
        i32.add
        i32.load8_u offset=4
        local.set $b
        local.get $b
        i32.const 32
        i32.lt_s
        if (result i32)
          i32.const 1
        else
          local.get $b
          i32.const 34
          i32.eq
        end
        if (result i32)
          i32.const 1
        else
          local.get $b
          i32.const 92
          i32.eq
        end
        if
          local.get $out
          local.get $s
          local.get $from
          local.get $i
          call $__rt_str_slice
          call $__rt_list_push_4
          local.get $out
          local.get $b
          i32.const 34
          i32.eq
          if (result i32)
            i32.const 1528
          else
            local.get $b
            i32.const 92
            i32.eq
            if (result i32)
              i32.const 1536
            else
              local.get $b
              i32.const 10
              i32.eq
              if (result i32)
                i32.const 1544
              else
                local.get $b
                i32.const 9
                i32.eq
                if (result i32)
                  i32.const 1552
                else
                  local.get $b
                  i32.const 13
                  i32.eq
                  if (result i32)
                    i32.const 1560
                  else
                    block (result i32)
                      i32.const 1568
                      block (result i32)
                        local.get $b
                        i32.const 16
                        i32.div_s
                        local.set $__inl_n
                        local.get $__inl_n
                        i32.const 10
                        i32.lt_s
                        if (result i32)
                          i64.const 48
                          local.get $__inl_n
                          i64.extend_i32_s
                          i64.add
                          local.tee 8
                          local.get 8
                          i32.wrap_i64
                          i64.extend_i32_s
                          i64.ne
                          if
                            i32.const -1
                            i32.const 29
                            i32.const 327709
                            call $__rt_trap
                            unreachable
                          end
                          local.get 8
                          i32.wrap_i64
                        else
                          block (result i32)
                            i64.const 87
                            local.get $__inl_n
                            i64.extend_i32_s
                            i64.add
                            local.tee 9
                            local.get 9
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 29
                              i32.const 327725
                              call $__rt_trap
                              unreachable
                            end
                            local.get 9
                            i32.wrap_i64
                          end
                        end
                        call $__rt_char_to_str
                      end
                      call $__rt_str_concat.87
                      block (result i32)
                        local.get $b
                        i32.const 16
                        i32.rem_s
                        local.set $__inl_n.7
                        local.get $__inl_n.7
                        i32.const 10
                        i32.lt_s
                        if (result i32)
                          i64.const 48
                          local.get $__inl_n.7
                          i64.extend_i32_s
                          i64.add
                          local.tee 10
                          local.get 10
                          i32.wrap_i64
                          i64.extend_i32_s
                          i64.ne
                          if
                            i32.const -1
                            i32.const 29
                            i32.const 327709
                            call $__rt_trap
                            unreachable
                          end
                          local.get 10
                          i32.wrap_i64
                        else
                          block (result i32)
                            i64.const 87
                            local.get $__inl_n.7
                            i64.extend_i32_s
                            i64.add
                            local.tee 11
                            local.get 11
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 29
                              i32.const 327725
                              call $__rt_trap
                              unreachable
                            end
                            local.get 11
                            i32.wrap_i64
                          end
                        end
                        call $__rt_char_to_str
                      end
                      call $__rt_str_concat.87
                    end
                  end
                end
              end
            end
          end
          call $__rt_list_push_4
          local.get $i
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
            i32.const 74
            i32.const 327700
            call $__rt_trap
            unreachable
          end
          local.get 12
          i32.wrap_i64
          local.set $from
        end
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
          i32.const 76
          i32.const 327693
          call $__rt_trap
          unreachable
        end
        local.get 13
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    local.get $out
    local.get $from
    i32.const 0
    i32.eq
    if (result i32)
      local.get $s
    else
      block (result i32)
        local.get $s
        local.get $from
        local.get $n
        call $__rt_str_slice
      end
    end
    call $__rt_list_push_4
    local.get $out
    i32.const 1520
    call $__rt_list_push_4
  )
  (func $json_stringify (;38;) (type 0) (param $j i32) (result i32)
    (local $out i32) (local i32) (local i32)
    i32.const 12
    call $__rt_alloc
    local.set 2
    i32.const 16
    call $__rt_alloc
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
    local.set $out
    local.get $j
    local.get $out
    call $json_write
    local.get $out
    return_call $__rt_str_concat
  )
  (func $json_write (;39;) (type 2) (param $j i32) (param $out i32)
    (local $__match i32) (local $b i32) (local $n i32) (local $n.5 i64) (local $x f64) (local $s i32) (local $xs i32) (local $i i32) (local $entries i32) (local $i.11 i32) (local $e i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64)
    local.get $j
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if
      local.get $out
      i32.const 1576
      call $__rt_list_push_4
    else
      local.get $__match
      i32.load
      i32.const 1
      i32.eq
      if
        local.get $__match
        i32.load offset=8
        local.set $b
        local.get $out
        local.get $b
        if (result i32)
          i32.const 1180
        else
          block (result i32)
            i32.const 1584
          end
        end
        call $__rt_list_push_4
      else
        local.get $__match
        i32.load
        i32.const 2
        i32.eq
        if
          local.get $__match
          i32.load offset=8
          local.set $n
          local.get $out
          local.get $n
          call $__rt_int_to_str
          call $__rt_list_push_4
        else
          local.get $__match
          i32.load
          i32.const 3
          i32.eq
          if
            local.get $__match
            i64.load offset=8
            local.set $n.5
            local.get $out
            local.get $n.5
            call $__rt_i64_to_str
            call $__rt_list_push_4
          else
            local.get $__match
            i32.load
            i32.const 4
            i32.eq
            if
              local.get $__match
              f64.load offset=8
              local.set $x
              local.get $out
              local.get $x
              local.get $x
              f64.sub
              f64.const 0.0
              f64.eq
              if (result i32)
                local.get $x
                call $text_float
              else
                block (result i32)
                  i32.const 1576
                end
              end
              call $__rt_list_push_4
            else
              local.get $__match
              i32.load
              i32.const 5
              i32.eq
              if
                local.get $__match
                i32.load offset=8
                local.set $s
                local.get $s
                local.get $out
                return_call $json_write_str
              else
                local.get $__match
                i32.load
                i32.const 6
                i32.eq
                if
                  local.get $__match
                  i32.load offset=8
                  local.set $xs
                  block
                    local.get $out
                    i32.const 1612
                    call $__rt_list_push_4
                    i32.const 0
                    local.set $i
                    block
                      loop
                        local.get $i
                        local.get $xs
                        i32.load
                        i32.lt_s
                        i32.eqz
                        br_if 1
                        local.get $i
                        i32.const 0
                        i32.gt_s
                        if
                          local.get $out
                          i32.const 1620
                          call $__rt_list_push_4
                        end
                        local.get $xs
                        local.set 13
                        local.get $i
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
                          i32.const 103
                          i32.const 327708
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
                        local.get $out
                        call $json_write
                        local.get $i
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
                          i32.const 104
                          i32.const 327701
                          call $__rt_trap
                          unreachable
                        end
                        local.get 15
                        i32.wrap_i64
                        local.set $i
                        br 0
                      end
                    end
                    local.get $out
                    i32.const 1628
                    call $__rt_list_push_4
                  end
                else
                  local.get $__match
                  i32.load offset=8
                  local.set $entries
                  block
                    local.get $out
                    i32.const 1636
                    call $__rt_list_push_4
                    i32.const 0
                    local.set $i.11
                    block
                      loop
                        local.get $i.11
                        local.get $entries
                        i32.load
                        i32.lt_s
                        i32.eqz
                        br_if 1
                        local.get $i.11
                        i32.const 0
                        i32.gt_s
                        if
                          local.get $out
                          i32.const 1620
                          call $__rt_list_push_4
                        end
                        local.get $entries
                        local.set 16
                        local.get $i.11
                        local.set 17
                        local.get 17
                        local.get 16
                        i32.load
                        i32.ge_u
                        if
                          i32.const -4
                          local.get 17
                          local.get 16
                          call $__rt_trap
                          i32.const -3
                          i32.const 113
                          i32.const 327705
                          call $__rt_trap
                          unreachable
                        end
                        local.get 16
                        i32.load offset=8
                        local.get 17
                        i32.const 4
                        i32.mul
                        i32.add
                        i32.load
                        local.set $e
                        local.get $e
                        i32.load
                        local.get $out
                        call $json_write_str
                        local.get $out
                        i32.const 1644
                        call $__rt_list_push_4
                        local.get $e
                        i32.load offset=4
                        local.get $out
                        call $json_write
                        local.get $i.11
                        i64.extend_i32_s
                        i64.const 1
                        i64.add
                        local.tee 18
                        local.get 18
                        i32.wrap_i64
                        i64.extend_i32_s
                        i64.ne
                        if
                          i32.const -1
                          i32.const 117
                          i32.const 327701
                          call $__rt_trap
                          unreachable
                        end
                        local.get 18
                        i32.wrap_i64
                        local.set $i.11
                        br 0
                      end
                    end
                    local.get $out
                    i32.const 1652
                    call $__rt_list_push_4
                  end
                end
              end
            end
          end
        end
      end
    end
  )
  (func $router_query_param (;40;) (type 1) (param $path i32) (param $key i32) (result i32)
    (local $q i32) (local $after i32) (local $hash i32) (local $query i32) (local $needle i32) (local $pos i32) (local $qlen i32) (local $rest i32) (local $amp i32) (local $part i32) (local i64) (local i32) (local i64) (local i64)
    local.get $path
    i32.const 2404
    call $__rt_str_index_of
    local.set $q
    local.get $q
    i32.const 0
    i32.lt_s
    if
      i32.const 1036
      return
    end
    local.get $path
    local.get $q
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
      i32.const 17
      i32.const 458785
      call $__rt_trap
      unreachable
    end
    local.get 12
    i32.wrap_i64
    local.get $path
    i32.load
    call $__rt_str_slice
    local.set $after
    local.get $after
    i32.const 2412
    call $__rt_str_index_of
    local.set $hash
    local.get $hash
    i32.const 0
    i32.lt_s
    if (result i32)
      local.get $after
    else
      block (result i32)
        local.get $after
        i32.const 0
        local.get $hash
        call $__rt_str_slice
      end
    end
    local.set $query
    local.get $key
    i32.const 2420
    call $__rt_str_concat.87
    local.set $needle
    i32.const 0
    local.set $pos
    local.get $query
    i32.load
    local.set $qlen
    block
      loop
        local.get $pos
        local.get $qlen
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $query
        local.get $pos
        local.get $qlen
        call $__rt_str_slice
        local.set $rest
        local.get $rest
        i32.const 2428
        call $__rt_str_index_of
        local.set $amp
        local.get $amp
        i32.const 0
        i32.lt_s
        if (result i32)
          local.get $rest
        else
          block (result i32)
            local.get $rest
            i32.const 0
            local.get $amp
            call $__rt_str_slice
          end
        end
        local.set $part
        local.get $part
        local.get $needle
        call $__rt_str_starts_with
        if
          i32.const 16
          call $__rt_alloc
          local.set 13
          local.get 13
          i32.const 1
          i32.store
          local.get 13
          local.get $part
          local.get $needle
          i32.load
          local.get $part
          i32.load
          call $__rt_str_slice
          i32.store offset=8
          local.get 13
          return
        end
        local.get $amp
        i32.const 0
        i32.lt_s
        if
          br 2
        end
        local.get $pos
        i64.extend_i32_s
        local.get $amp
        i64.extend_i32_s
        i64.add
        local.tee 14
        local.get 14
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 33
          i32.const 458767
          call $__rt_trap
          unreachable
        end
        local.get 14
        i32.wrap_i64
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
          i32.const 33
          i32.const 458767
          call $__rt_trap
          unreachable
        end
        local.get 15
        i32.wrap_i64
        local.set $pos
        br 0
      end
    end
    i32.const 1036
  )
  (func $update (;41;) (type 1) (param $m i32) (param $msg i32) (result i32)
    (local $__match i32) (local $path i32) (local $__spread i32) (local $text i32) (local $__spread.6 i32) (local $p i32) (local $__spread.8 i32) (local $i i32) (local $__spread.10 i32) (local $__spread.11 i32) (local $resp i32) (local $__spread.13 i32) (local $code i32) (local $__spread.15 i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $msg
    local.set $__match
    local.get $__match
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if (result i32)
      local.get $__match
      i32.load offset=8
      local.set $path
      i32.const 1
    else
      local.get $__match
      i32.load
      i32.const 1
      i32.eq
      if (result i32)
        local.get $__match
        i32.load offset=8
        local.set $path
        i32.const 1
      else
        i32.const 0
      end
    end
    if (result i32)
      block (result i32)
        local.get $m
        local.set $__spread
        i32.const 24
        call $__rt_alloc
        local.set 16
        local.get 16
        local.get $path
        i32.store
        local.get 16
        local.get $__spread
        i32.load offset=4
        i32.store offset=4
        local.get 16
        local.get $__spread
        i32.load offset=8
        i32.store offset=8
        local.get 16
        local.get $__spread
        i32.load offset=12
        i32.store offset=12
        local.get 16
        local.get $__spread
        i32.load offset=16
        i32.store offset=16
        local.get 16
      end
    else
      local.get $__match
      local.set $__match
      local.get $__match
      i32.load
      i32.const 2
      i32.eq
      if (result i32)
        local.get $__match
        i32.load offset=8
        local.set $text
        block (result i32)
          local.get $m
          local.set $__spread.6
          i32.const 24
          call $__rt_alloc
          local.set 17
          local.get 17
          local.get $__spread.6
          i32.load
          i32.store
          local.get 17
          local.get $text
          i32.store offset=4
          local.get 17
          local.get $__spread.6
          i32.load offset=8
          i32.store offset=8
          local.get 17
          local.get $__spread.6
          i32.load offset=12
          i32.store offset=12
          local.get 17
          local.get $__spread.6
          i32.load offset=16
          i32.store offset=16
          local.get 17
        end
      else
        local.get $__match
        i32.load
        i32.const 3
        i32.eq
        if (result i32)
          local.get $__match
          i32.load offset=8
          local.set $p
          block (result i32)
            local.get $m
            local.set $__spread.8
            i32.const 24
            call $__rt_alloc
            local.set 18
            local.get 18
            local.get $__spread.8
            i32.load
            i32.store
            local.get 18
            local.get $__spread.8
            i32.load offset=4
            i32.store offset=4
            local.get 18
            local.get $__spread.8
            i32.load offset=8
            i32.store offset=8
            local.get 18
            local.get $__spread.8
            i32.load offset=12
            i32.store offset=12
            local.get 18
            local.get $m
            i32.load offset=16
            local.get $p
            call $list_add__S8
            i32.store offset=16
            local.get 18
          end
        else
          local.get $__match
          i32.load
          i32.const 4
          i32.eq
          if (result i32)
            local.get $__match
            i32.load offset=8
            local.set $i
            block (result i32)
              local.get $m
              local.set $__spread.10
              i32.const 24
              call $__rt_alloc
              local.set 19
              local.get 19
              local.get $__spread.10
              i32.load
              i32.store
              local.get 19
              local.get $__spread.10
              i32.load offset=4
              i32.store offset=4
              local.get 19
              local.get $__spread.10
              i32.load offset=8
              i32.store offset=8
              local.get 19
              local.get $__spread.10
              i32.load offset=12
              i32.store offset=12
              local.get 19
              local.get $m
              i32.load offset=16
              local.get $i
              call $list_remove__S8
              i32.store offset=16
              local.get 19
            end
          else
            local.get $__match
            i32.load
            i32.const 5
            i32.eq
            if (result i32)
              block (result i32)
                local.get $m
                local.set $__spread.11
                i32.const 24
                call $__rt_alloc
                local.set 20
                local.get 20
                local.get $__spread.11
                i32.load
                i32.store
                local.get 20
                local.get $__spread.11
                i32.load offset=4
                i32.store offset=4
                local.get 20
                local.get $m
                i32.load offset=16
                i32.load
                i32.const 0
                i32.eq
                if (result i32)
                  i32.const 2484
                else
                  block (result i32)
                    i32.const 2512
                  end
                end
                i32.store offset=8
                local.get 20
                local.get $__spread.11
                i32.load offset=12
                i32.store offset=12
                local.get 20
                local.get $__spread.11
                i32.load offset=16
                i32.store offset=16
                local.get 20
              end
            else
              local.get $__match
              i32.load
              i32.const 6
              i32.eq
              if (result i32)
                local.get $__match
                i32.load offset=8
                local.set $resp
                block (result i32)
                  local.get $m
                  local.set $__spread.13
                  i32.const 24
                  call $__rt_alloc
                  local.set 21
                  local.get 21
                  local.get $__spread.13
                  i32.load
                  i32.store
                  local.get 21
                  local.get $__spread.13
                  i32.load offset=4
                  i32.store offset=4
                  local.get 21
                  i32.const 2528
                  local.get $resp
                  call $__rt_str_concat.87
                  i32.store offset=8
                  local.get 21
                  local.get $__spread.13
                  i32.load offset=12
                  i32.store offset=12
                  local.get 21
                  i32.const 12
                  call $__rt_alloc
                  local.set 22
                  i32.const 16
                  call $__rt_alloc
                  local.set 23
                  local.get 22
                  i32.const 0
                  i32.store
                  local.get 22
                  i32.const 4
                  i32.store offset=4
                  local.get 22
                  local.get 23
                  i32.store offset=8
                  local.get 22
                  i32.store offset=16
                  local.get 21
                end
              else
                local.get $__match
                i32.load offset=8
                local.set $code
                block (result i32)
                  local.get $m
                  local.set $__spread.15
                  i32.const 24
                  call $__rt_alloc
                  local.set 24
                  local.get 24
                  local.get $__spread.15
                  i32.load
                  i32.store
                  local.get 24
                  local.get $__spread.15
                  i32.load offset=4
                  i32.store offset=4
                  local.get 24
                  i32.const 2552
                  local.get $code
                  call $__rt_int_to_str
                  call $__rt_str_concat.87
                  i32.store offset=8
                  local.get 24
                  local.get $__spread.15
                  i32.load offset=12
                  i32.store offset=12
                  local.get 24
                  local.get $__spread.15
                  i32.load offset=16
                  i32.store offset=16
                  local.get 24
                end
              end
            end
          end
        end
      end
    end
  )
  (func $order_json (;42;) (type 0) (param $cart i32) (result i32)
    (local $items i32) (local $__inl_cart i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $cart
    i32.const 8
    call $__rt_alloc
    local.set 3
    local.get 3
    i32.const 1
    i32.store
    local.get 3
    call $list_map__S8_E0
    local.set $items
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 7
    i32.store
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
    i32.const 8
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 2588
    i32.store
    local.get 7
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 4
    i32.store
    local.get 8
    block (result f64)
      local.get $cart
      local.set $__inl_cart
      local.get $__inl_cart
      f64.const 0.0
      i32.const 8
      call $__rt_alloc
      local.set 9
      local.get 9
      i32.const 0
      i32.store
      local.get 9
      call $list_fold__S8_f64
    end
    f64.store offset=8
    local.get 8
    i32.store offset=4
    local.get 7
    i32.store
    local.get 6
    i32.const 8
    call $__rt_alloc
    local.set 10
    local.get 10
    i32.const 2600
    i32.store
    local.get 10
    i32.const 16
    call $__rt_alloc
    local.set 11
    local.get 11
    i32.const 6
    i32.store
    local.get 11
    local.get $items
    i32.store offset=8
    local.get 11
    i32.store offset=4
    local.get 10
    i32.store offset=4
    local.get 5
    i32.store offset=8
    local.get 4
    return_call $json_stringify
  )
  (func $cart_view (;43;) (type 1) (param $m i32) (param $send i32) (result i32)
    (local $__match i32) (local $code i32) (local $promo i32) (local $rows i32) (local $__for_list i32) (local $__for_idx i32) (local $p i32) (local $i i32) (local $__inl_cart i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $m
    i32.load
    i32.const 2628
    call $router_query_param
    local.set $__match
    local.get $__match
    i32.load
    i32.const 1
    i32.eq
    if (result i32)
      local.get $__match
      i32.load offset=8
      local.set $code
      i32.const 2640
      local.get $code
      call $__rt_str_concat.87
    else
      i32.const 2660
    end
    local.set $promo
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
    local.set $rows
    block
      local.get $m
      i32.load offset=16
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
            i32.const 85
            i32.const 5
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
          local.set $p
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
            i32.const 85
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 15
          i32.wrap_i64
          local.set $__for_idx
          local.get $rows
          i32.load
          local.set $i
          local.get $rows
          i32.const 2676
          i32.const 2684
          i32.const 12
          call $__rt_alloc
          local.set 16
          i32.const 16
          call $__rt_alloc
          local.set 17
          local.get 16
          i32.const 2
          i32.store
          local.get 16
          i32.const 4
          i32.store offset=4
          local.get 16
          local.get 17
          i32.store offset=8
          local.get 17
          i32.const 2696
          i32.const 2568
          local.get $p
          i32.load offset=4
          i32.const 2704
          call $__rt_str_concat.87
          local.get $p
          f64.load offset=8
          call $__rt_float_to_str
          call $__rt_str_concat.87
          call $ui_leaf
          i32.store
          local.get 17
          i32.const 2716
          i32.const 2728
          i32.const 16
          call $__rt_alloc
          local.set 18
          local.get 18
          i32.const 4
          i32.store
          local.get 18
          local.get $send
          i32.store offset=4
          local.get 18
          local.get $i
          i32.store offset=8
          local.get 18
          call $ui_btn
          i32.store offset=4
          local.get 16
          call $ui_el
          call $__rt_list_push_4
          br 0
        end
      end
    end
    i32.const 2740
    i32.const 2752
    i32.const 12
    call $__rt_alloc
    local.set 19
    i32.const 20
    call $__rt_alloc
    local.set 20
    local.get 19
    i32.const 5
    i32.store
    local.get 19
    i32.const 5
    i32.store offset=4
    local.get 19
    local.get 20
    i32.store offset=8
    local.get 20
    i32.const 2760
    i32.const 2628
    local.get $promo
    call $ui_leaf
    i32.store
    local.get 20
    i32.const 2768
    i32.const 2776
    local.get $rows
    call $ui_el
    i32.store offset=4
    local.get 20
    i32.const 2792
    i32.const 2588
    i32.const 2804
    block (result f64)
      local.get $m
      i32.load offset=16
      local.set $__inl_cart
      local.get $__inl_cart
      f64.const 0.0
      i32.const 8
      call $__rt_alloc
      local.set 21
      local.get 21
      i32.const 0
      i32.store
      local.get 21
      call $list_fold__S8_f64
    end
    call $__rt_float_to_str
    call $__rt_str_concat.87
    call $ui_leaf
    i32.store offset=8
    local.get 20
    i32.const 2816
    i32.const 8
    call $__rt_alloc
    local.set 22
    local.get 22
    i32.const 5
    i32.store
    local.get 22
    local.get $send
    i32.store offset=4
    local.get 22
    i32.const 12
    call $__rt_alloc
    local.set 23
    i32.const 16
    call $__rt_alloc
    local.set 24
    local.get 23
    i32.const 1
    i32.store
    local.get 23
    i32.const 4
    i32.store offset=4
    local.get 23
    local.get 24
    i32.store offset=8
    local.get 24
    i32.const 2836
    i32.const 2848
    i32.const 8
    call $__rt_alloc
    local.set 25
    local.get 25
    i32.const 6
    i32.store
    local.get 25
    call $ui_btn
    i32.store
    local.get 23
    call $ui_form
    i32.store offset=12
    local.get 20
    i32.const 2760
    i32.const 2868
    local.get $m
    i32.load offset=8
    call $ui_leaf
    i32.store offset=16
    local.get 19
    return_call $ui_el
  )
  (func $catalog_view (;44;) (type 1) (param $m i32) (param $send i32) (result i32)
    (local $found i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $m
    i32.load offset=12
    i32.const 8
    call $__rt_alloc
    local.set 3
    local.get 3
    i32.const 7
    i32.store
    local.get 3
    local.get $m
    i32.store offset=4
    local.get 3
    call $list_filter__S8
    local.set $found
    i32.const 2740
    i32.const 2880
    i32.const 12
    call $__rt_alloc
    local.set 4
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 4
    i32.const 2
    i32.store
    local.get 4
    i32.const 4
    i32.store offset=4
    local.get 4
    local.get 5
    i32.store offset=8
    local.get 5
    i32.const 2892
    i32.const 2904
    local.get $m
    i32.load offset=4
    i32.const 8
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 8
    i32.store
    local.get 6
    local.get $send
    i32.store offset=4
    local.get 6
    i32.const 8
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 9
    i32.store
    local.get 7
    local.get $send
    i32.store offset=4
    local.get 7
    call $ui_input
    i32.store
    local.get 5
    i32.const 2940
    i32.const 2948
    local.get $found
    i32.const 8
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 10
    i32.store
    local.get 8
    local.get $send
    i32.store offset=4
    local.get 8
    call $list_map__S8_S2
    call $ui_el
    i32.store offset=4
    local.get 4
    return_call $ui_el
  )
  (func $view (;45;) (type 1) (param $m i32) (param $send i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 2940
    i32.const 3004
    i32.const 12
    call $__rt_alloc
    local.set 2
    i32.const 16
    call $__rt_alloc
    local.set 3
    local.get 2
    i32.const 3
    i32.store
    local.get 2
    i32.const 4
    i32.store offset=4
    local.get 2
    local.get 3
    i32.store offset=8
    local.get 3
    i32.const 3012
    i32.const 3020
    i32.const 3032
    call $ui_leaf
    i32.store
    local.get 3
    i32.const 3044
    i32.const 3044
    i32.const 12
    call $__rt_alloc
    local.set 4
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 4
    i32.const 2
    i32.store
    local.get 4
    i32.const 4
    i32.store offset=4
    local.get 4
    local.get 5
    i32.store offset=8
    local.get 5
    i32.const 3052
    i32.const 3060
    i32.const 8
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 12
    i32.store
    local.get 6
    local.get $send
    i32.store offset=4
    local.get 6
    call $ui_btn
    i32.store
    local.get 5
    i32.const 3052
    i32.const 3092
    local.get $m
    i32.load offset=16
    i32.load
    call $__rt_int_to_str
    call $__rt_str_concat.87
    i32.const 3108
    call $__rt_str_concat.87
    i32.const 8
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 13
    i32.store
    local.get 7
    local.get $send
    i32.store offset=4
    local.get 7
    call $ui_btn
    i32.store offset=4
    local.get 4
    call $ui_el
    i32.store offset=4
    local.get 3
    local.get $m
    i32.load
    i32.const 3140
    call $__rt_str_starts_with
    if (result i32)
      local.get $m
      local.get $send
      call $cart_view
    else
      block (result i32)
        local.get $m
        local.get $send
        call $catalog_view
      end
    end
    i32.store offset=8
    local.get 2
    return_call $ui_el
  )
  (func $init (;46;) (type 12)
    (local $model i32) (local $send i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 24
    call $__rt_alloc
    local.set 2
    local.get 2
    call $router_get_path
    i32.store
    local.get 2
    i32.const 1032
    i32.store offset=4
    local.get 2
    i32.const 1032
    i32.store offset=8
    local.get 2
    i32.const 12
    call $__rt_alloc
    local.set 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 3
    i32.const 3
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 4
    i32.store offset=8
    local.get 4
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 5
    i32.const 1
    i32.store
    local.get 5
    i32.const 3152
    i32.store offset=4
    local.get 5
    f64.const 89.5
    f64.store offset=8
    local.get 5
    i32.store
    local.get 4
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 2
    i32.store
    local.get 6
    i32.const 3176
    i32.store offset=4
    local.get 6
    f64.const 349.99
    f64.store offset=8
    local.get 6
    i32.store offset=4
    local.get 4
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 3
    i32.store
    local.get 7
    i32.const 3192
    i32.store offset=4
    local.get 7
    f64.const 45.25
    f64.store offset=8
    local.get 7
    i32.store offset=8
    local.get 3
    i32.store offset=12
    local.get 2
    i32.const 12
    call $__rt_alloc
    local.set 8
    i32.const 16
    call $__rt_alloc
    local.set 9
    local.get 8
    i32.const 0
    i32.store
    local.get 8
    i32.const 4
    i32.store offset=4
    local.get 8
    local.get 9
    i32.store offset=8
    local.get 8
    i32.store offset=16
    local.get 2
    local.set $model
    i32.const 3216
    local.get $model
    i32.const 8
    call $__rt_alloc
    local.set 10
    local.get 10
    i32.const 14
    i32.store
    local.get 10
    i32.const 8
    call $__rt_alloc
    local.set 11
    local.get 11
    i32.const 15
    i32.store
    local.get 11
    i32.const 8
    call $__rt_alloc
    local.set 12
    local.get 12
    i32.const 16
    i32.store
    local.get 12
    call $app_run_fx__S9_E1
    local.set $send
    i32.const 8
    call $__rt_alloc
    local.set 13
    local.get 13
    i32.const 22
    i32.store
    local.get 13
    local.get $send
    i32.store offset=4
    local.get 13
    call $router_on_popstate
  )
  (func $__rt_eq_LS0 (;47;) (type 1) (param $a i32) (param $b i32) (result i32)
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
  (func $__rt_str_concat (;48;) (type 0) (param $parts i32) (result i32)
    (local $n i32) (local $__for_list i32) (local $__for_idx i32) (local $p i32) (local $out i32) (local $at i32) (local $__for_list.7 i32) (local $__for_idx.8 i32) (local $p.9 i32) (local i32) (local i32) (local i64) (local i64) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i64)
    i32.const 0
    local.set $n
    block
      local.get $parts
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
          local.set 10
          local.get $__for_idx
          local.set 11
          local.get 11
          local.get 10
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 11
            local.get 10
            call $__rt_trap
            i32.const -3
            i32.const 0
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 10
          i32.load offset=8
          local.get 11
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $p
          local.get $__for_idx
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
            i32.const 0
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 12
          i32.wrap_i64
          local.set $__for_idx
          local.get $n
          i64.extend_i32_s
          local.get $p
          i32.load
          i64.extend_i32_s
          i64.add
          local.tee 13
          local.get 13
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 0
            i32.const 26
            call $__rt_trap
            unreachable
          end
          local.get 13
          i32.wrap_i64
          local.set $n
          br 0
        end
      end
    end
    local.get $n
    local.tee 14
    i32.const 4
    i32.add
    call $__rt_alloc
    local.tee 15
    local.get 14
    i32.store
    local.get 15
    local.set $out
    i32.const 0
    local.set $at
    block
      local.get $parts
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
          local.set 16
          local.get $__for_idx.8
          local.set 17
          local.get 17
          local.get 16
          i32.load
          i32.ge_u
          if
            i32.const -4
            local.get 17
            local.get 16
            call $__rt_trap
            i32.const -3
            i32.const 0
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 16
          i32.load offset=8
          local.get 17
          i32.const 4
          i32.mul
          i32.add
          i32.load
          local.set $p.9
          local.get $__for_idx.8
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 18
          local.get 18
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 0
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 18
          i32.wrap_i64
          local.set $__for_idx.8
          local.get $out
          local.get $at
          i32.add
          i32.const 4
          i32.add
          local.get $p.9
          local.tee 19
          i32.const 4
          i32.add
          local.get 19
          i32.load
          call $__rt_memcpy
          local.get $at
          i64.extend_i32_s
          local.get $p.9
          i32.load
          i64.extend_i32_s
          i64.add
          local.tee 20
          local.get 20
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 0
            i32.const 14
            call $__rt_trap
            unreachable
          end
          local.get 20
          i32.wrap_i64
          local.set $at
          br 0
        end
      end
    end
    local.get $out
  )
  (func $__rt_i64_to_str (;49;) (type 13) (param $n i64) (result i32)
    (local $high i64) (local $rest i32) (local $low i32) (local i64) (local i64) (local i64)
    local.get $n
    i64.const 1000000000
    i64.div_s
    local.set $high
    local.get $high
    i64.const 0
    i64.eq
    if (result i32)
      local.get $n
      local.tee 4
      local.get 4
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 0
        i32.const 20
        call $__rt_trap
        unreachable
      end
      local.get 4
      i32.wrap_i64
      call $__rt_int_to_str
    else
      block (result i32)
        local.get $n
        i64.const 1000000000
        i64.rem_s
        local.tee 5
        local.get 5
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 0
          i32.const 20
          call $__rt_trap
          unreachable
        end
        local.get 5
        i32.wrap_i64
        local.set $rest
        local.get $rest
        i32.const 0
        i32.lt_s
        if (result i32)
          i64.const 0
          local.get $rest
          i64.extend_i32_s
          i64.sub
          local.tee 6
          local.get 6
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 0
            i32.const 44
            call $__rt_trap
            unreachable
          end
          local.get 6
          i32.wrap_i64
        else
          block (result i32)
            local.get $rest
          end
        end
        call $__rt_int_to_str
        local.set $low
        local.get $high
        call $__rt_i64_to_str
        i32.const 1596
        local.get $low
        i32.load
        i32.const 9
        call $__rt_str_slice
        call $__rt_str_concat.87
        local.get $low
        call $__rt_str_concat.87
      end
    end
  )
  (func $__rt_lambda_171 (;50;) (type 14) (param $__env i32) (param $sum f64) (param $p i32) (result f64)
    local.get $sum
    local.get $p
    f64.load offset=8
    f64.add
  )
  (func $list_fold__S8_f64 (;51;) (type 14) (param $xs i32) (param $init f64) (param $f i32) (result f64)
    (local $acc f64) (local $__for_list i32) (local $__for_idx i32) (local $x i32) (local i32) (local i32) (local i64) (local i32)
    local.get $init
    local.set $acc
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
          local.set 7
          local.get $__for_idx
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
            i32.const 22
            i32.const 393221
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
          local.set $x
          local.get $__for_idx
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
            i32.const 22
            i32.const 393221
            call $__rt_trap
            unreachable
          end
          local.get 9
          i32.wrap_i64
          local.set $__for_idx
          local.get $f
          local.tee 10
          local.get $acc
          local.get $x
          local.get 10
          i32.load
          call_indirect (type 14)
          local.set $acc
          br 0
        end
      end
    end
    local.get $acc
  )
  (func $list_add__S8 (;52;) (type 1) (param $xs i32) (param $v i32) (result i32)
    (local $out i32)
    local.get $xs
    i32.const 0
    local.get $xs
    i32.load
    call $list_slice__S8
    local.set $out
    local.get $out
    local.get $v
    call $__rt_list_push_4
    local.get $out
  )
  (func $list_slice__S8 (;53;) (type 9) (param $xs i32) (param $from i32) (param $to i32) (result i32)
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
          i32.const 393235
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
          i32.const 393229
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
  (func $list_remove__S8 (;54;) (type 1) (param $xs i32) (param $i i32) (result i32)
    (local $out i32)
    local.get $xs
    i32.const 0
    local.get $xs
    i32.load
    call $list_slice__S8
    local.set $out
    local.get $out
    local.get $i
    call $__rt_list_remove_4
    local.get $out
  )
  (func $__rt_lambda_176 (;55;) (type 1) (param $__env i32) (param $p i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 16
    call $__rt_alloc
    local.set 2
    local.get 2
    i32.const 7
    i32.store
    local.get 2
    i32.const 12
    call $__rt_alloc
    local.set 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 3
    i32.const 3
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 4
    i32.store offset=8
    local.get 4
    i32.const 8
    call $__rt_alloc
    local.set 5
    local.get 5
    i32.const 1268
    i32.store
    local.get 5
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 2
    i32.store
    local.get 6
    local.get $p
    i32.load
    i32.store offset=8
    local.get 6
    i32.store offset=4
    local.get 5
    i32.store
    local.get 4
    i32.const 8
    call $__rt_alloc
    local.set 7
    local.get 7
    i32.const 2568
    i32.store
    local.get 7
    i32.const 16
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 5
    i32.store
    local.get 8
    local.get $p
    i32.load offset=4
    i32.store offset=8
    local.get 8
    i32.store offset=4
    local.get 7
    i32.store offset=4
    local.get 4
    i32.const 8
    call $__rt_alloc
    local.set 9
    local.get 9
    i32.const 2576
    i32.store
    local.get 9
    i32.const 16
    call $__rt_alloc
    local.set 10
    local.get 10
    i32.const 4
    i32.store
    local.get 10
    local.get $p
    f64.load offset=8
    f64.store offset=8
    local.get 10
    i32.store offset=4
    local.get 9
    i32.store offset=8
    local.get 3
    i32.store offset=8
    local.get 2
  )
  (func $list_map__S8_E0 (;56;) (type 1) (param $xs i32) (param $f i32) (result i32)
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
            i32.const 393221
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
            i32.const 393221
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
  (func $__rt_lambda_178 (;57;) (type 2) (param $__env i32) (param $resp i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 6
    i32.store
    local.get 4
    local.get $resp
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_179 (;58;) (type 2) (param $__env i32) (param $code i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 7
    i32.store
    local.get 4
    local.get $code
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_180 (;59;) (type 4) (param $__env i32)
    (local $send i32) (local $i i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $__env
    i32.load offset=8
    local.set $i
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 4
    i32.store
    local.get 4
    local.get $i
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_181 (;60;) (type 4) (param $__env i32)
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
    i32.const 5
    i32.store
    local.get 3
    local.get 2
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_182 (;61;) (type 4) (param $__env i32)
    block
    end
  )
  (func $__rt_lambda_183 (;62;) (type 1) (param $__env i32) (param $p i32) (result i32)
    (local $m i32)
    local.get $__env
    i32.load offset=4
    local.set $m
    local.get $p
    i32.load offset=4
    local.get $m
    i32.load offset=4
    call $__rt_str_index_of
    i32.const -1
    i32.ne
  )
  (func $list_filter__S8 (;63;) (type 1) (param $xs i32) (param $pred i32) (result i32)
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
            i32.const 393221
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
            i32.const 393221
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
  (func $__rt_lambda_185 (;64;) (type 2) (param $__env i32) (param $text i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 2
    i32.store
    local.get 4
    local.get $text
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_186 (;65;) (type 2) (param $__env i32) (param $key i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $key
    i32.const 2928
    call $__rt_str_eq
    if
      local.get $send
      local.tee 3
      i32.const 16
      call $__rt_alloc
      local.set 4
      local.get 4
      i32.const 2
      i32.store
      local.get 4
      i32.const 1032
      i32.store offset=8
      local.get 4
      local.get 3
      i32.load
      return_call_indirect (type 2)
    end
  )
  (func $__rt_lambda_187 (;66;) (type 1) (param $__env i32) (param $p i32) (result i32)
    (local $send i32) (local i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $p
    i32.load
    call $__rt_int_to_str
    i32.const 2940
    i32.const 2956
    i32.const 12
    call $__rt_alloc
    local.set 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 3
    i32.const 3
    i32.store
    local.get 3
    i32.const 4
    i32.store offset=4
    local.get 3
    local.get 4
    i32.store offset=8
    local.get 4
    i32.const 2964
    i32.const 2972
    local.get $p
    i32.load offset=4
    call $ui_leaf
    i32.store
    local.get 4
    i32.const 2696
    i32.const 2576
    i32.const 2984
    local.get $p
    f64.load offset=8
    call $__rt_float_to_str
    call $__rt_str_concat.87
    call $ui_leaf
    i32.store offset=4
    local.get 4
    i32.const 2836
    i32.const 2992
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 5
    i32.const 11
    i32.store
    local.get 5
    local.get $send
    i32.store offset=4
    local.get 5
    local.get $p
    i32.store offset=8
    local.get 5
    call $ui_btn
    i32.store offset=8
    local.get 3
    call $ui_el
    return_call $ui_keyed
  )
  (func $__rt_lambda_188 (;67;) (type 4) (param $__env i32)
    (local $send i32) (local $p i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $__env
    i32.load offset=8
    local.set $p
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 3
    i32.store
    local.get 4
    local.get $p
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $list_map__S8_S2 (;68;) (type 1) (param $xs i32) (param $f i32) (result i32)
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
            i32.const 393221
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
            i32.const 393221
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
  (func $__rt_lambda_190 (;69;) (type 4) (param $__env i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 2
    i32.const 16
    call $__rt_alloc
    local.set 3
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 3076
    i32.store offset=8
    local.get 3
    local.get 2
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_lambda_191 (;70;) (type 4) (param $__env i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 2
    i32.const 16
    call $__rt_alloc
    local.set 3
    local.get 3
    i32.const 0
    i32.store
    local.get 3
    i32.const 3116
    i32.store offset=8
    local.get 3
    local.get 2
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_wrap_150 (;71;) (type 9) (param $__env i32) (param $p0 i32) (param $p1 i32) (result i32)
    local.get $p0
    local.get $p1
    return_call $update
  )
  (func $__rt_wrap_155 (;72;) (type 9) (param $__env i32) (param $p0 i32) (param $p1 i32) (result i32)
    local.get $p0
    local.get $p1
    return_call $view
  )
  (func $__rt_wrap_152 (;73;) (type 15) (param $__env i32) (param $p0 i32) (param $p1 i32) (param $p2 i32)
    (local $__inl_m i32) (local $__inl_msg i32) (local $__inl_send i32) (local $__inl___match i32) (local $__inl_path i32) (local $__inl___inl_url i32) (local $__inl___inl_body i32) (local $__inl___inl_on_ok i32) (local $__inl___inl_on_err i32) (local i32) (local i32)
    block
      local.get $p0
      local.set $__inl_m
      local.get $p1
      local.set $__inl_msg
      local.get $p2
      local.set $__inl_send
      local.get $__inl_msg
      local.set $__inl___match
      local.get $__inl___match
      i32.load
      i32.const 0
      i32.eq
      if
        local.get $__inl___match
        i32.load offset=8
        local.set $__inl_path
        local.get $__inl_path
        call $router_push
      else
        local.get $__inl___match
        i32.load
        i32.const 5
        i32.eq
        if
          local.get $__inl_m
          i32.load offset=16
          i32.load
          i32.const 0
          i32.gt_s
          if
            block
              i32.const 2612
              local.set $__inl___inl_url
              local.get $__inl_m
              i32.load offset=16
              call $order_json
              local.set $__inl___inl_body
              i32.const 8
              call $__rt_alloc
              local.set 13
              local.get 13
              i32.const 2
              i32.store
              local.get 13
              local.get $__inl_send
              i32.store offset=4
              local.get 13
              local.set $__inl___inl_on_ok
              i32.const 8
              call $__rt_alloc
              local.set 14
              local.get 14
              i32.const 3
              i32.store
              local.get 14
              local.get $__inl_send
              i32.store offset=4
              local.get 14
              local.set $__inl___inl_on_err
              i32.const 1384
              local.get $__inl___inl_url
              i32.const 1392
              local.get $__inl___inl_body
              local.get $__inl___inl_on_ok
              local.get $__inl___inl_on_err
              call $http_request
            end
          end
        else
          block
          end
        end
      end
    end
  )
  (func $app_run_fx__S9_E1 (;74;) (type 10) (param $selector i32) (param $init i32) (param $update i32) (param $view i32) (param $effect i32) (result i32)
    (local $none i32) (local $rt_app i32) (local $send i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 1036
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
    i32.const 17
    i32.store
    local.get 13
    local.get $rt_app
    i32.store offset=4
    local.get 13
    local.set $send
    local.get $rt_app
    local.get $init
    local.get $send
    call $app_draw__S9_E1
    local.get $send
  )
  (func $__rt_lambda_196 (;75;) (type 2) (param $__env i32) (param $m i32)
    (local $rt_app i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $rt_app
    local.get $m
    return_call $app_step__S9_E1
  )
  (func $app_step__S9_E1 (;76;) (type 2) (param $rt_app i32) (param $msg i32)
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
    i32.const 18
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
      i32.const 65559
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
    call_indirect (type 9)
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
      i32.const 65547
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
    call $app_draw__S9_E1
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
      i32.const 65541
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
      i32.const 65548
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
    return_call_indirect (type 15)
  )
  (func $__rt_lambda_198 (;77;) (type 2) (param $__env i32) (param $m i32)
    (local $rt_app i32)
    local.get $__env
    i32.load offset=4
    local.set $rt_app
    local.get $rt_app
    local.get $m
    return_call $app_step__S9_E1
  )
  (func $app_draw__S9_E1 (;78;) (type 3) (param $rt_app i32) (param $model i32) (param $send i32)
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
    call_indirect (type 9)
    local.set $tree
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 19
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
    i32.const 20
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
    i32.const 21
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
  (func $__rt_lambda_200 (;79;) (type 4) (param $__env i32)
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
        i32.const 65604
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
        i32.const 65550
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
  (func $__rt_lambda_201 (;80;) (type 4) (param $__env i32)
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
      return_call $app_restore__S9_E1
    end
  )
  (func $app_restore__S9_E1 (;81;) (type 2) (param $rt_app i32) (param $send i32)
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
      i32.const 65552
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
    i32.const 1036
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
      i32.const 65541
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
          i32.const 65614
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
        call_indirect (type 9)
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
          i32.const 65549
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
  (func $__rt_lambda_203 (;82;) (type 4) (param $__env i32)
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
      return_call $app_redraw__S9_E1
    end
  )
  (func $app_redraw__S9_E1 (;83;) (type 2) (param $rt_app i32) (param $send i32)
    (local $none i32) (local $view i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 1036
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
      i32.const 65606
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
    call_indirect (type 9)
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
      i32.const 65541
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
  (func $__rt_lambda_205 (;84;) (type 2) (param $__env i32) (param $path i32)
    (local $send i32) (local i32) (local i32)
    local.get $__env
    i32.load offset=4
    local.set $send
    local.get $send
    local.tee 3
    i32.const 16
    call $__rt_alloc
    local.set 4
    local.get 4
    i32.const 1
    i32.store
    local.get 4
    local.get $path
    i32.store offset=8
    local.get 4
    local.get 3
    i32.load
    return_call_indirect (type 2)
  )
  (func $__rt_alloc (;85;) (type 0) (param i32) (result i32)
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
  (func $__rt_memcpy (;86;) (type 3) (param i32) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 2
    memory.copy
  )
  (func $__rt_str_concat.87 (;87;) (type 1) (param i32) (param i32) (result i32)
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
  (func $__rt_str_eq (;88;) (type 1) (param i32) (param i32) (result i32)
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
  (func $__rt_str_slice (;89;) (type 9) (param i32) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 3
    local.get 1
    i32.const 0
    i32.lt_s
    if
      i32.const 0
      local.set 1
    end
    local.get 1
    local.get 3
    i32.gt_s
    if
      local.get 3
      local.set 1
    end
    local.get 2
    local.get 1
    i32.lt_s
    if
      local.get 1
      local.set 2
    end
    local.get 2
    local.get 3
    i32.gt_s
    if
      local.get 3
      local.set 2
    end
    local.get 2
    local.get 1
    i32.sub
    local.set 4
    i32.const 4
    local.get 4
    i32.add
    call $__rt_alloc
    local.set 5
    local.get 5
    local.get 4
    i32.store
    local.get 5
    i32.const 4
    i32.add
    local.get 0
    i32.const 4
    i32.add
    local.get 1
    i32.add
    local.get 4
    call $__rt_memcpy
    local.get 5
  )
  (func $__rt_str_index_of (;90;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 2
    local.get 1
    i32.load
    local.set 3
    local.get 3
    i32.eqz
    if
      i32.const 0
      return
    end
    local.get 3
    local.get 2
    i32.gt_s
    if
      i32.const -1
      return
    end
    local.get 2
    local.get 3
    i32.sub
    local.set 4
    i32.const 0
    local.set 5
    block
      loop
        local.get 5
        local.get 4
        i32.gt_s
        br_if 1
        i32.const 0
        local.set 6
        i32.const 1
        local.set 7
        block
          loop
            local.get 6
            local.get 3
            i32.ge_s
            br_if 1
            local.get 0
            local.get 5
            i32.add
            local.get 6
            i32.add
            i32.load8_u offset=4
            local.get 1
            local.get 6
            i32.add
            i32.load8_u offset=4
            i32.ne
            if
              i32.const 0
              local.set 7
              br 2
            end
            local.get 6
            i32.const 1
            i32.add
            local.set 6
            br 0
          end
        end
        local.get 7
        if
          local.get 5
          return
        end
        local.get 5
        i32.const 1
        i32.add
        local.set 5
        br 0
      end
    end
    i32.const -1
  )
  (func $__rt_str_starts_with (;91;) (type 1) (param i32) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 2
    local.get 1
    i32.load
    local.set 3
    local.get 3
    local.get 2
    i32.gt_s
    if
      i32.const 0
      return
    end
    i32.const 0
    local.set 4
    block
      loop
        local.get 4
        local.get 3
        i32.ge_s
        br_if 1
        local.get 0
        local.get 4
        i32.add
        i32.load8_u offset=4
        local.get 1
        local.get 4
        i32.add
        i32.load8_u offset=4
        i32.ne
        if
          i32.const 0
          return
        end
        local.get 4
        i32.const 1
        i32.add
        local.set 4
        br 0
      end
    end
    i32.const 1
  )
  (func $__rt_char_to_str (;92;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    local.get 0
    i32.const 1114112
    i32.ge_u
    local.get 0
    i32.const 55296
    i32.sub
    i32.const 2048
    i32.lt_u
    i32.or
    if
      i32.const 65533
      local.set 0
    end
    local.get 0
    i32.const 128
    i32.lt_s
    if
      i32.const 1
      local.set 2
      i32.const 0
      local.get 0
      i32.const 0
      i32.shr_u
      i32.or
      local.set 3
    else
      local.get 0
      i32.const 2048
      i32.lt_s
      if
        i32.const 2
        local.set 2
        i32.const 192
        local.get 0
        i32.const 6
        i32.shr_u
        i32.or
        local.get 0
        i32.const 0
        i32.shr_u
        i32.const 63
        i32.and
        i32.const 128
        i32.or
        i32.const 8
        i32.shl
        i32.or
        local.set 3
      else
        local.get 0
        i32.const 65536
        i32.lt_s
        if
          i32.const 3
          local.set 2
          i32.const 224
          local.get 0
          i32.const 12
          i32.shr_u
          i32.or
          local.get 0
          i32.const 6
          i32.shr_u
          i32.const 63
          i32.and
          i32.const 128
          i32.or
          i32.const 8
          i32.shl
          i32.or
          local.get 0
          i32.const 0
          i32.shr_u
          i32.const 63
          i32.and
          i32.const 128
          i32.or
          i32.const 16
          i32.shl
          i32.or
          local.set 3
        else
          i32.const 4
          local.set 2
          i32.const 240
          local.get 0
          i32.const 18
          i32.shr_u
          i32.or
          local.get 0
          i32.const 12
          i32.shr_u
          i32.const 63
          i32.and
          i32.const 128
          i32.or
          i32.const 8
          i32.shl
          i32.or
          local.get 0
          i32.const 6
          i32.shr_u
          i32.const 63
          i32.and
          i32.const 128
          i32.or
          i32.const 16
          i32.shl
          i32.or
          local.get 0
          i32.const 0
          i32.shr_u
          i32.const 63
          i32.and
          i32.const 128
          i32.or
          i32.const 24
          i32.shl
          i32.or
          local.set 3
        end
      end
    end
    i32.const 8
    call $__rt_alloc
    local.tee 1
    local.get 2
    i32.store
    local.get 1
    local.get 3
    i32.store offset=4
    local.get 1
  )
  (func $__rt_float_to_str (;93;) (type 7) (param f64) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i64) (local i64) (local i64) (local i32) (local i32)
    local.get 0
    local.get 0
    f64.ne
    if
      i32.const 8
      call $__rt_alloc
      local.tee 5
      i32.const 3
      i32.store
      local.get 5
      i32.const 5136718
      i32.store offset=4
      local.get 5
      return
    end
    local.get 0
    f64.const 0.0
    f64.lt
    if
      i32.const 1
      local.set 1
      local.get 0
      f64.neg
      local.set 0
    end
    local.get 0
    f64.const inf
    f64.eq
    if
      i32.const 13
      call $__rt_alloc
      local.tee 5
      i32.const 8
      local.get 1
      i32.add
      i32.store
      local.get 5
      i32.const 45
      i32.store8 offset=4
      local.get 5
      local.get 1
      i32.add
      i64.const 8751735898823355977
      i64.store offset=4 align=1
      local.get 5
      return
    end
    local.get 0
    f64.const 9.223372036854776e18
    f64.ge
    if
      loop
        local.get 0
        f64.const 9.99995
        f64.ge
        if
          local.get 0
          f64.const 10.0
          f64.div
          local.set 0
          local.get 11
          i32.const 1
          i32.add
          local.set 11
          br 1
        end
      end
      i32.const 4
      i32.const 5
      local.get 11
      i32.const 100
      i32.lt_s
      select
      local.set 12
    end
    local.get 0
    f64.const 900000000000000.0
    f64.ge
    if
      local.get 0
      i64.trunc_f64_s
      local.set 8
      local.get 0
      local.get 8
      f64.convert_i64_s
      f64.sub
      f64.const 10000.0
      f64.mul
      f64.const 0.5
      f64.add
      i64.trunc_f64_s
      local.set 9
      i64.const 1
      local.set 7
    else
      local.get 0
      f64.const 10000.0
      f64.mul
      f64.const 0.5
      f64.add
      i64.trunc_f64_s
      local.set 7
      local.get 7
      i64.const 10000
      i64.div_s
      local.set 8
      local.get 7
      i64.const 10000
      i64.rem_s
      local.set 9
    end
    local.get 7
    i64.eqz
    if
      i32.const 0
      local.set 1
    end
    local.get 9
    i64.eqz
    if (result i32)
      i32.const 0
    else
      i32.const 4
    end
    local.set 3
    block
      loop
        local.get 3
        i32.const 0
        i32.le_s
        br_if 1
        local.get 9
        i64.const 10
        i64.rem_s
        i64.eqz
        i32.eqz
        br_if 1
        local.get 9
        i64.const 10
        i64.div_s
        local.set 9
        local.get 3
        i32.const 1
        i32.sub
        local.set 3
        br 0
      end
    end
    local.get 8
    i64.eqz
    if
      i32.const 1
      local.set 2
    else
      local.get 8
      local.set 10
      i32.const 0
      local.set 2
      block
        loop
          local.get 10
          i64.eqz
          br_if 1
          local.get 10
          i64.const 10
          i64.div_s
          local.set 10
          local.get 2
          i32.const 1
          i32.add
          local.set 2
          br 0
        end
      end
    end
    local.get 1
    local.get 2
    i32.add
    local.get 3
    i32.const 0
    i32.gt_s
    if (result i32)
      i32.const 1
      local.get 3
      i32.add
    else
      i32.const 0
    end
    i32.add
    local.set 4
    i32.const 4
    local.get 4
    i32.add
    local.get 12
    i32.add
    call $__rt_alloc
    local.set 5
    local.get 5
    local.get 4
    local.get 12
    i32.add
    i32.store
    local.get 1
    if
      local.get 5
      i32.const 45
      i32.store8 offset=4
    end
    local.get 1
    local.get 2
    i32.add
    i32.const 1
    i32.sub
    local.set 6
    local.get 8
    local.set 10
    block
      loop
        local.get 6
        local.get 1
        i32.lt_s
        br_if 1
        local.get 5
        local.get 6
        i32.add
        local.get 10
        i64.const 10
        i64.rem_s
        i32.wrap_i64
        i32.const 48
        i32.add
        i32.store8 offset=4
        local.get 10
        i64.const 10
        i64.div_s
        local.set 10
        local.get 6
        i32.const 1
        i32.sub
        local.set 6
        br 0
      end
    end
    local.get 3
    i32.const 0
    i32.gt_s
    if
      local.get 5
      local.get 1
      local.get 2
      i32.add
      i32.add
      i32.const 46
      i32.store8 offset=4
      local.get 4
      i32.const 1
      i32.sub
      local.set 6
      block
        loop
          local.get 3
          i32.const 0
          i32.le_s
          br_if 1
          local.get 5
          local.get 6
          i32.add
          local.get 9
          i64.const 10
          i64.rem_s
          i32.wrap_i64
          i32.const 48
          i32.add
          i32.store8 offset=4
          local.get 9
          i64.const 10
          i64.div_s
          local.set 9
          local.get 6
          i32.const 1
          i32.sub
          local.set 6
          local.get 3
          i32.const 1
          i32.sub
          local.set 3
          br 0
        end
      end
    end
    local.get 12
    if
      local.get 5
      local.get 4
      i32.add
      i32.const 11109
      i32.store16 offset=4 align=1
      local.get 4
      local.get 12
      i32.add
      i32.const 1
      i32.sub
      local.set 6
      loop
        local.get 5
        local.get 6
        i32.add
        local.get 11
        i32.const 10
        i32.rem_s
        i32.const 48
        i32.add
        i32.store8 offset=4
        local.get 6
        i32.const 1
        i32.sub
        local.set 6
        local.get 11
        i32.const 10
        i32.div_s
        local.tee 11
        br_if 0
      end
    end
    local.get 5
  )
  (func $__rt_list_remove_4 (;94;) (type 2) (param i32) (param i32)
    (local i32) (local i32) (local i32)
    local.get 1
    local.get 0
    i32.load align=1
    local.tee 2
    i32.ge_u
    if
      return
    end
    local.get 0
    local.get 2
    i32.const 1
    i32.sub
    local.tee 2
    i32.store align=1
    local.get 0
    i32.load offset=8 align=1
    local.get 1
    i32.const 4
    i32.mul
    i32.add
    local.tee 3
    i32.const 4
    i32.add
    local.set 4
    local.get 2
    local.get 1
    i32.sub
    i32.const 4
    i32.mul
    local.set 2
    local.get 3
    local.get 4
    local.get 2
    memory.copy
  )
  (func $__rt_int_to_str (;95;) (type 0) (param i32) (result i32)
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
  (func $__rt_list_push_4 (;96;) (type 2) (param i32) (param i32)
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
  (func $__rt_cmd_flush (;97;) (type 12)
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
  (func $__rt_invoke_void (;98;) (type 4) (param i32)
    local.get 0
    local.get 0
    i32.load
    call_indirect (type 4)
  )
  (func $__rt_invoke_i32 (;99;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $__rt_invoke_str (;100;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $__rt_alloc_str (;101;) (type 0) (param i32) (result i32)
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
  (func $__rt_mem_ensure (;102;) (type 4) (param i32)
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
  (func $__rt_gc_due (;103;) (type 8) (result i32)
    global.get $g6
    global.get $g7
    i32.gt_u
  )
  (func $__rt_gc_begin (;104;) (type 12)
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
    i32.const 3280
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
    i32.const 3280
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
          i32.const 3280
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
        i32.const 3277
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
  (func $__rt_gc_mark (;105;) (type 4) (param i32)
    (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.const 7
    i32.and
    if
      return
    end
    local.get 0
    i32.const 3288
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
    i32.const 3280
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
  (func $__rt_gc_end (;106;) (type 12)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    global.get $g8
    global.get $g0
    i32.const 3280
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
    i32.const 3280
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
  (data (i32.const 1024) "\02\00\00\00--\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\06\00\00\00button\00\00\04\00\00\00type\04\00\00\00text\0b\00\00\00placeholder\00\05\00\00\00input\00\00\00\04\00\00\00form\01\00\00\00a\00\00\00\04\00\00\00href\05\00\00\00click\00\00\00\08\00\00\00checkbox\07\00\00\00checked\00\06\00\00\00change\00\00\04\00\00\00true\05\00\00\00focus\00\00\00\04\00\00\00blur\06\00\00\00scroll\00\00\07\00\00\00keydown\00\01\00\00\00\0a\00\00\00\02\00\00\00h2\00\00\0f\00\00\00rt-dialog-title\00\02\00\00\00id\00\00\06\00\00\00-title\00\00\0f\00\00\00aria-labelledby\00\06\00\00\00dialog\00\00\09\00\00\00rt-dialog\00\00\00\06\00\00\00cancel\00\00\05\00\00\00close\00\00\00\05\00\00\00class\00\00\00\06\00\00\00select\00\00\04\00\00\00POST#\00\00\00{\22Content-Type\22:\22application/json\22}\00;\00\00\00{\22Content-Type\22:\22application/json\22,\22Authorization\22:\22Bearer \00\02\00\00\00\22}\00\00\02\00\00\00\0a\0a\00\00\02\00\00\00: \00\00\01\00\00\00\22\00\00\00\02\00\00\00\5c\22\00\00\02\00\00\00\5c\5c\00\00\02\00\00\00\5cn\00\00\02\00\00\00\5ct\00\00\02\00\00\00\5cr\00\00\04\00\00\00\5cu00\04\00\00\00null\05\00\00\00false\00\00\00\09\00\00\00000000000\00\00\00\01\00\00\00[\00\00\00\01\00\00\00,\00\00\00\01\00\00\00]\00\00\00\01\00\00\00{\00\00\00\01\00\00\00:\00\00\00\01\00\00\00}\00\00\00\13\00\00\00escape sin terminar\00\22\00\00\00escape \5cu inv\c3\a1lido en cadena JSON\00\00!\00\00\00escape desconocido en cadena JSON\00\00\00\16\00\00\00cadena JSON sin cerrar\00\00\16\00\00\00n\c3\bamero JSON inv\c3\a1lido\00\00&\00\00\00un n\c3\bamero JSON no puede empezar por 0\00\00#\00\00\00faltan decimales en un n\c3\bamero JSON\00%\00\00\00falta el exponente en un n\c3\bamero JSON\00\00\00\15\00\00\00entero fuera de rango\00\00\00\16\00\00\00fin inesperado de JSON\00\00\15\00\00\00token JSON inesperado\00\00\00#\00\00\00se esperaba ',' o ']' en array JSON\00\15\00\00\00array JSON sin cerrar\00\00\00'\00\00\00se esperaba clave string en objeto JSON\00\1f\00\00\00se esperaba ':' tras clave JSON\00$\00\00\00se esperaba ',' o '}' en objeto JSON\16\00\00\00objeto JSON sin cerrar\00\00\19\00\00\00contenido extra tras JSON\00\00\00\01\00\00\00.\00\00\00\17\00\00\00: se esperaba un entero\00\18\00\00\00: se esperaba un n\c3\bamero\1a\00\00\00: se esperaba true o false\00\00\16\00\00\00: se esperaba un texto\00\00\01\00\00\00?\00\00\00\01\00\00\00#\00\00\00\01\00\00\00=\00\00\00\01\00\00\00&\00\00\00\01\00\00\00/\00\00\00\01\00\00\00*\00\00\00\08\00\00\00?volver=\06\00\00\00volver\00\00\02\00\00\00//\00\00\17\00\00\00El carrito est\c3\a1 vac\c3\ado\00\0b\00\00\00Enviando...\00\13\00\00\00Pedido confirmado: \00\0b\00\00\00Error HTTP \00\04\00\00\00name\05\00\00\00price\00\00\00\05\00\00\00total\00\00\00\05\00\00\00items\00\00\00\0b\00\00\00/api/orders\00\05\00\00\00promo\00\00\00\0e\00\00\00Promo activa: \00\00\0a\00\00\00Sin cup\c3\b3n\00\00\02\00\00\00li\00\00\08\00\00\00cart-row\04\00\00\00span\06\00\00\00 \e2\80\94 $\00\00\06\00\00\00danger\00\00\06\00\00\00Quitar\00\00\07\00\00\00section\00\04\00\00\00cart\01\00\00\00p\00\00\00\02\00\00\00ul\00\00\09\00\00\00cart-list\00\00\00\06\00\00\00strong\00\00\08\00\00\00Total: $\0d\00\00\00checkout-form\00\00\00\07\00\00\00primary\00\0d\00\00\00Enviar pedido\00\00\00\06\00\00\00status\00\00\07\00\00\00catalog\00\06\00\00\00search\00\00\12\00\00\00Buscar producto...\00\00\06\00\00\00Escape\00\00\03\00\00\00div\00\04\00\00\00grid\04\00\00\00card\02\00\00\00h3\00\00\05\00\00\00title\00\00\00\01\00\00\00$\00\00\00\07\00\00\00A\c3\b1adir\00\04\00\00\00shop\02\00\00\00h1\00\00\05\00\00\00brand\00\00\00\08\00\00\00rt+ Shop\03\00\00\00nav\00\03\00\00\00tab\00\09\00\00\00Productos\00\00\00\0a\00\00\00/productos\00\00\09\00\00\00Carrito (\00\00\00\01\00\00\00)\00\00\00\11\00\00\00/carrito?promo=rt\00\00\00\08\00\00\00/carrito\11\00\00\00Teclado Mec\c3\a1nico\00\00\00\0a\00\00\00Monitor 4K\00\00\11\00\00\00Mouse Ergon\c3\b3mico\00\00\00\0a\00\00\00#shop-root\00\00'\00\00\00el nombre de ui_var debe empezar por --\00")
)
