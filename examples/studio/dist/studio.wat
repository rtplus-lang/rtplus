(module ;; studio
  (type (;0;) (func (param i32) (result i32)))
  (type (;1;) (func (param i32) (param i32) (result i32)))
  (type (;2;) (func (param i32) (param i32)))
  (type (;3;) (func (param i32) (param i32) (param i32)))
  (type (;4;) (func (param i32)))
  (type (;5;) (func (param i32) (param f64)))
  (type (;6;) (func (param i32) (param i32) (param i32) (param i32) (param i32)))
  (type (;7;) (func (param f64) (result i32)))
  (type (;8;) (func (param i32) (result f64)))
  (type (;9;) (func (param i32) (param i32) (param i32) (param i32)))
  (type (;10;) (func (param i32) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (type (;11;) (func (result i32)))
  (type (;12;) (func (param i32) (param i32) (param i32) (result i32)))
  (type (;13;) (func (param i32) (param i32) (param i32) (param i32) (result i32)))
  (type (;14;) (func))
  (type (;15;) (func (param i64) (result i32)))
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
  (import "rt" "text_float" (func $text_float (;25;) (type 7) (param f64) (result i32)))
  (import "rt" "text_to_float" (func $text_to_float (;26;) (type 8) (param i32) (result f64)))
  (import "rt" "canvas_get" (func $canvas_get (;27;) (type 0) (param i32) (result i32)))
  (import "rt" "canvas_clear" (func $canvas_clear (;28;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "canvas_fill_style" (func $canvas_fill_style (;29;) (type 2) (param i32) (param i32)))
  (import "rt" "canvas_fill_rect" (func $canvas_fill_rect (;30;) (type 6) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "canvas_fill_circle" (func $canvas_fill_circle (;31;) (type 9) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "canvas_stroke_line" (func $canvas_stroke_line (;32;) (type 10) (param i32) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "canvas_fill_text" (func $canvas_fill_text (;33;) (type 9) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "router_get_hash" (func $router_get_hash (;34;) (type 11) (result i32)))
  (import "rt" "router_set_hash" (func $router_set_hash (;35;) (type 4) (param i32)))
  (import "rt" "router_on_change" (func $router_on_change (;36;) (type 4) (param i32)))
  (import "rt" "router_get_path" (func $router_get_path (;37;) (type 11) (result i32)))
  (import "rt" "router_push" (func $router_push (;38;) (type 4) (param i32)))
  (import "rt" "router_on_popstate" (func $router_on_popstate (;39;) (type 4) (param i32)))
  (import "rt" "http_get" (func $http_get (;40;) (type 3) (param i32) (param i32) (param i32)))
  (import "rt" "http_request" (func $http_request (;41;) (type 10) (param i32) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "http_exchange" (func $http_exchange (;42;) (type 6) (param i32) (param i32) (param i32) (param i32) (param i32)))
  (import "rt" "storage_get" (func $storage_get (;43;) (type 0) (param i32) (result i32)))
  (import "rt" "storage_set" (func $storage_set (;44;) (type 2) (param i32) (param i32)))
  (import "rt" "timer_timeout" (func $timer_timeout (;45;) (type 2) (param i32) (param i32)))
  (import "rt" "raf_request" (func $raf_request (;46;) (type 4) (param i32)))
  (import "rt" "__rt_trap" (func $__rt_trap (;47;) (type 3) (param i32) (param i32) (param i32)))
  (table 5 5 funcref)
  (memory 1)
  (global $root_handle (mut i32) (i32.const 0))
  (global $input_handle (mut i32) (i32.const 0))
  (global $canvas_ctx (mut i32) (i32.const 0))
  (global $mounted (mut i32) (i32.const 1024))
  (global $current_route (mut i32) (i32.const 1040))
  (global $draft_text (mut i32) (i32.const 1052))
  (global $notes (mut i32) (i32.const 1056))
  (global $g7 (mut i32) (i32.const 3000))
  (global $g8 (mut i32) (i32.const 0))
  (global $g9 (mut i32) (i32.const 0))
  (global $g10 (mut i32) (i32.const 0))
  (global $g11 (mut i32) (i32.const 0))
  (global $g12 (mut i32) (i32.const 0))
  (global $g13 (mut i32) (i32.const 0))
  (global $g14 (mut i32) (i32.const 4194304))
  (global $g15 (mut i32) (i32.const 0))
  (global $g16 (mut i32) (i32.const 0))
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
  (elem (i32.const 0) func $__rt_lambda_158 $__rt_lambda_159 $__rt_lambda_160 $__rt_lambda_161 $__rt_lambda_162)
  (func $ui_el (;48;) (type 12) (param $tag i32) (param $cls i32) (param $children i32) (result i32)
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
    i32.const 1052
    i32.store offset=4
    local.get 6
    local.get $cls
    i32.store offset=8
    local.get 6
    i32.const 1052
    i32.store offset=12
    local.get 6
    i32.const 1052
    i32.store offset=16
    local.get 6
    local.get $ea
    i32.store offset=20
    local.get 6
    local.get $children
    i32.store offset=24
    local.get 6
    i32.const 1024
    i32.store offset=28
    local.get 6
    i32.const 1024
    i32.store offset=32
    local.get 6
    i32.const 1024
    i32.store offset=36
    local.get 6
    i32.const 1024
    i32.store offset=40
    local.get 6
    i32.const 1024
    i32.store offset=44
    local.get 6
  )
  (func $ui_leaf (;49;) (type 12) (param $tag i32) (param $cls i32) (param $text i32) (result i32)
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
    i32.const 1052
    i32.store offset=4
    local.get 9
    local.get $cls
    i32.store offset=8
    local.get 9
    local.get $text
    i32.store offset=12
    local.get 9
    i32.const 1052
    i32.store offset=16
    local.get 9
    local.get $ea
    i32.store offset=20
    local.get 9
    local.get $ec
    i32.store offset=24
    local.get 9
    i32.const 1024
    i32.store offset=28
    local.get 9
    i32.const 1024
    i32.store offset=32
    local.get 9
    i32.const 1024
    i32.store offset=36
    local.get 9
    i32.const 1024
    i32.store offset=40
    local.get 9
    i32.const 1024
    i32.store offset=44
    local.get 9
  )
  (func $ui_btn (;50;) (type 12) (param $cls i32) (param $text i32) (param $cb i32) (result i32)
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
    i32.const 1068
    i32.store
    local.get 9
    i32.const 1052
    i32.store offset=4
    local.get 9
    local.get $cls
    i32.store offset=8
    local.get 9
    local.get $text
    i32.store offset=12
    local.get 9
    i32.const 1052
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
    i32.const 1024
    i32.store offset=32
    local.get 9
    i32.const 1024
    i32.store offset=36
    local.get 9
    i32.const 1024
    i32.store offset=40
    local.get 9
    i32.const 1024
    i32.store offset=44
    local.get 9
  )
  (func $ui_find_attr (;51;) (type 1) (param $attrs i32) (param $name i32) (result i32)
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
            i32.const 0
            i32.const 202
            i32.const 5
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
            i32.const 202
            i32.const 5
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
    i32.const 1024
  )
  (func $ui_mounted (;52;) (type 13) (param $h i32) (param $node i32) (param $children i32) (param $old i32) (result i32)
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
                i32.const 0
                i32.const 259
                i32.const 13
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
                i32.const 259
                i32.const 13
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
                i32.const 261
                i32.const 26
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
  (func $ui_same_options (;53;) (type 1) (param $old i32) (param $next i32) (result i32)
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
          i32.const 0
          i32.const 293
          i32.const 17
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
          i32.const 0
          i32.const 294
          i32.const 17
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
          i32.const 301
          i32.const 13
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
  (func $ui_mount_before (;54;) (type 12) (param $parent i32) (param $node i32) (param $ref_handle i32) (result i32)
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
    i32.const 1052
    call $__rt_str_eq
    i32.eqz
    if
      global.get $g8
      i32.const 13
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g8
      i32.add
      local.set 11
      local.get 11
      i32.const 6
      i32.store8
      global.get $g8
      i32.const 13
      i32.add
      global.set $g8
      local.get 11
      local.get $h
      i32.store offset=1
      local.get 11
      i32.const 1356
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
            i32.const 0
            i32.const 316
            i32.const 5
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
            i32.const 316
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 14
          i32.wrap_i64
          local.set $__for_idx
          global.get $g8
          i32.const 13
          i32.add
          i32.const 1008
          i32.gt_s
          if
            call $__rt_cmd_flush
          end
          i32.const 16
          global.get $g8
          i32.add
          local.set 15
          local.get 15
          i32.const 6
          i32.store8
          global.get $g8
          i32.const 13
          i32.add
          global.set $g8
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
      i32.const 1052
      call $__rt_str_eq
      i32.eqz
    else
      i32.const 0
    end
    if
      global.get $g8
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g8
      i32.add
      local.set 16
      local.get 16
      i32.const 1
      i32.store8
      global.get $g8
      i32.const 9
      i32.add
      global.set $g8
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
            i32.const 0
            i32.const 323
            i32.const 5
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
            i32.const 323
            i32.const 5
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
    i32.const 1052
    call $__rt_str_eq
    i32.eqz
    if
      global.get $g8
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g8
      i32.add
      local.set 22
      local.get 22
      i32.const 10
      i32.store8
      global.get $g8
      i32.const 9
      i32.add
      global.set $g8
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
    i32.const 1024
    return_call $ui_mounted
  )
  (func $ui_unmount (;55;) (type 4) (param $node i32)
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
            i32.const 0
            i32.const 338
            i32.const 5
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
            i32.const 338
            i32.const 5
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
    return_call $dom_remove
  )
  (func $ui_key_hash (;56;) (type 0) (param $key i32) (result i32)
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
          i32.const 352
          i32.const 14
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
          i32.const 352
          i32.const 13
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
          i32.const 353
          i32.const 13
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
  (func $ui_index_keys (;57;) (type 1) (param $nodes i32) (param $chain i32) (result i32)
    (local $heads i32) (local $size i32) (local $i i32) (local $__for_list i32) (local $__for_idx i32) (local $_n i32) (local $b i32) (local i32) (local i32) (local i64) (local i64) (local i64) (local i32) (local i32) (local i64) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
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
      i32.const 362
      i32.const 16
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
      i32.const 362
      i32.const 16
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
          i32.const 366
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
            i32.const 0
            i32.const 368
            i32.const 5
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
            i32.const 368
            i32.const 5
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
          i32.const 373
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 17
        i32.wrap_i64
        local.set $i
        local.get $nodes
        local.set 18
        local.get $i
        local.set 19
        local.get 19
        local.get 18
        i32.load
        i32.ge_u
        if
          i32.const 0
          i32.const 374
          i32.const 29
          call $__rt_trap
          unreachable
        end
        local.get 18
        i32.load offset=8
        local.get 19
        i32.const 4
        i32.mul
        i32.add
        i32.load
        i32.load offset=8
        call $ui_key_hash
        local.get $size
        i32.rem_s
        local.set $b
        local.get $chain
        local.set 20
        local.get $i
        local.set 21
        local.get $heads
        local.set 23
        local.get $b
        local.set 24
        local.get 24
        local.get 23
        i32.load
        i32.ge_u
        if
          i32.const 0
          i32.const 375
          i32.const 26
          call $__rt_trap
          unreachable
        end
        local.get 23
        i32.load offset=8
        local.get 24
        i32.const 4
        i32.mul
        i32.add
        i32.load
        local.set 22
        local.get 21
        local.get 20
        i32.load
        i32.ge_u
        if
          i32.const 0
          i32.const 375
          i32.const 9
          call $__rt_trap
          unreachable
        end
        local.get 20
        i32.load offset=8
        local.get 21
        i32.const 4
        i32.mul
        i32.add
        local.get 22
        i32.store
        local.get $heads
        local.set 25
        local.get $b
        local.set 26
        local.get $i
        local.set 27
        local.get 26
        local.get 25
        i32.load
        i32.ge_u
        if
          i32.const 0
          i32.const 376
          i32.const 9
          call $__rt_trap
          unreachable
        end
        local.get 25
        i32.load offset=8
        local.get 26
        i32.const 4
        i32.mul
        i32.add
        local.get 27
        i32.store
        br 0
      end
    end
    local.get $heads
  )
  (func $ui_patch_same (;58;) (type 1) (param $old i32) (param $next i32) (result i32)
    (local $h i32) (local $__for_list i32) (local $__for_idx i32) (local $old_a i32) (local $__match i32) (local $__for_list.7 i32) (local $__for_idx.8 i32) (local $next_a i32) (local $__match.10 i32) (local $ov i32) (local $changed i32) (local $old_text i32) (local $next_text i32) (local $has_keys i32) (local $__for_list.16 i32) (local $__for_idx.17 i32) (local $oc i32) (local $__for_list.19 i32) (local $__for_idx.20 i32) (local $nc i32) (local $old_len i32) (local $next_len i32) (local $patched i32) (local $min_len i32) (local $i i32) (local $j i32) (local $used i32) (local $u i32) (local $match_idx i32) (local $low i32) (local $heads i32) (local $chain i32) (local $ni i32) (local $nc.35 i32) (local $found i32) (local $oi i32) (local $oi.38 i32) (local $rev_patched i32) (local $next_ref i32) (local $last_kept i32) (local $rk i32) (local $mi i32) (local $p i32) (local $m i32) (local $fk i32) (local $reset_select i32) (local $__inl_old i32) (local $__inl_next i32) (local $__inl_old.50 i32) (local $__inl_next.51 i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32)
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
      i32.const 1052
      call $__rt_str_eq
      if
        global.get $g8
        i32.const 9
        i32.add
        i32.const 1008
        i32.gt_s
        if
          call $__rt_cmd_flush
        end
        i32.const 16
        global.get $g8
        i32.add
        local.set 52
        local.get 52
        i32.const 9
        i32.store8
        global.get $g8
        i32.const 9
        i32.add
        global.set $g8
        local.get 52
        local.get $h
        i32.store offset=1
        local.get 52
        i32.const 1356
        i32.store offset=5
      else
        block
          global.get $g8
          i32.const 13
          i32.add
          i32.const 1008
          i32.gt_s
          if
            call $__rt_cmd_flush
          end
          i32.const 16
          global.get $g8
          i32.add
          local.set 53
          local.get 53
          i32.const 6
          i32.store8
          global.get $g8
          i32.const 13
          i32.add
          global.set $g8
          local.get 53
          local.get $h
          i32.store offset=1
          local.get 53
          i32.const 1356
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
            i32.const 0
            i32.const 390
            i32.const 5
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
            i32.const 390
            i32.const 5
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
            global.get $g8
            i32.const 9
            i32.add
            i32.const 1008
            i32.gt_s
            if
              call $__rt_cmd_flush
            end
            i32.const 16
            global.get $g8
            i32.add
            local.set 57
            local.get 57
            i32.const 9
            i32.store8
            global.get $g8
            i32.const 9
            i32.add
            global.set $g8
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
            i32.const 0
            i32.const 396
            i32.const 5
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
            i32.const 396
            i32.const 5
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
            global.get $g8
            i32.const 13
            i32.add
            i32.const 1008
            i32.gt_s
            if
              call $__rt_cmd_flush
            end
            i32.const 16
            global.get $g8
            i32.add
            local.set 61
            local.get 61
            i32.const 6
            i32.store8
            global.get $g8
            i32.const 13
            i32.add
            global.set $g8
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
        i32.const 1052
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
        i32.const 1052
      end
    end
    local.set $next_text
    local.get $old_text
    local.get $next_text
    call $__rt_str_eq
    i32.eqz
    if
      global.get $g8
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g8
      i32.add
      local.set 62
      local.get 62
      i32.const 1
      i32.store8
      global.get $g8
      i32.const 9
      i32.add
      global.set $g8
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
            i32.const 0
            i32.const 417
            i32.const 5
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
            i32.const 417
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 65
          i32.wrap_i64
          local.set $__for_idx.17
          local.get $oc
          i32.load offset=8
          i32.const 1052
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
              i32.const 0
              i32.const 424
              i32.const 9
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
              i32.const 424
              i32.const 9
              call $__rt_trap
              unreachable
            end
            local.get 68
            i32.wrap_i64
            local.set $__for_idx.20
            local.get $nc
            i32.load offset=4
            i32.const 1052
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
            i32.const 0
            i32.const 440
            i32.const 39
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
            i32.const 0
            i32.const 440
            i32.const 56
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
            i32.const 441
            i32.const 17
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
            i32.const 0
            i32.const 444
            i32.const 46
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
            i32.const 445
            i32.const 17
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
            i32.const 0
            i32.const 449
            i32.const 24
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
            i32.const 450
            i32.const 17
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
              i32.const 457
              i32.const 17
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
              i32.const 0
              i32.const 467
              i32.const 22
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
                    i32.const 0
                    i32.const 468
                    i32.const 37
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
                  i32.const 469
                  i32.const 23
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
                  i32.const 0
                  i32.const 473
                  i32.const 32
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
                  local.get $heads
                  i32.load
                  i32.rem_s
                  local.set 99
                  local.get 99
                  local.get 98
                  i32.load
                  i32.ge_u
                  if
                    i32.const 0
                    i32.const 479
                    i32.const 34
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
                      local.set 100
                      local.get $oi
                      local.set 101
                      local.get 101
                      local.get 100
                      i32.load
                      i32.ge_u
                      if
                        i32.const 0
                        i32.const 481
                        i32.const 32
                        call $__rt_trap
                        unreachable
                      end
                      local.get 100
                      i32.load offset=8
                      local.get 101
                      i32.const 4
                      i32.mul
                      i32.add
                      i32.load
                      i32.eqz
                      if (result i32)
                        block (result i32)
                          local.get $old
                          i32.load offset=28
                          local.set 102
                          local.get $oi
                          local.set 103
                          local.get 103
                          local.get 102
                          i32.load
                          i32.ge_u
                          if
                            i32.const 0
                            i32.const 481
                            i32.const 57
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
                      local.set 104
                      local.get $oi
                      local.set 105
                      local.get 105
                      local.get 104
                      i32.load
                      i32.ge_u
                      if
                        i32.const 0
                        i32.const 485
                        i32.const 30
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
              local.set 106
              local.get $found
              local.set 107
              i32.const 1
              local.set 108
              local.get 107
              local.get 106
              i32.load
              i32.ge_u
              if
                i32.const 0
                i32.const 490
                i32.const 17
                call $__rt_trap
                unreachable
              end
              local.get 106
              i32.load offset=8
              local.get 107
              i32.const 4
              i32.mul
              i32.add
              local.get 108
              i32.store
            end
            local.get $match_idx
            local.get $found
            call $__rt_list_push_4
            local.get $ni
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 109
            local.get 109
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 493
              i32.const 18
              call $__rt_trap
              unreachable
            end
            local.get 109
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
            local.set 110
            local.get $oi.38
            local.set 111
            local.get 111
            local.get 110
            i32.load
            i32.ge_u
            if
              i32.const 0
              i32.const 497
              i32.const 20
              call $__rt_trap
              unreachable
            end
            local.get 110
            i32.load offset=8
            local.get 111
            i32.const 4
            i32.mul
            i32.add
            i32.load
            i32.eqz
            if
              local.get $old
              i32.load offset=28
              local.set 112
              local.get $oi.38
              local.set 113
              local.get 113
              local.get 112
              i32.load
              i32.ge_u
              if
                i32.const 0
                i32.const 498
                i32.const 28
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
              call $ui_unmount
            end
            local.get $oi.38
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 114
            local.get 114
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 500
              i32.const 18
              call $__rt_trap
              unreachable
            end
            local.get 114
            i32.wrap_i64
            local.set $oi.38
            br 0
          end
        end
        i32.const 12
        call $__rt_alloc
        local.set 115
        i32.const 16
        call $__rt_alloc
        local.set 116
        local.get 115
        i32.const 0
        i32.store
        local.get 115
        i32.const 4
        i32.store offset=4
        local.get 115
        local.get 116
        i32.store offset=8
        local.get 115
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
            local.tee 117
            local.get 117
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 508
              i32.const 18
              call $__rt_trap
              unreachable
            end
            local.get 117
            i32.wrap_i64
            local.set $rk
            local.get $match_idx
            local.set 118
            local.get $rk
            local.set 119
            local.get 119
            local.get 118
            i32.load
            i32.ge_u
            if
              i32.const 0
              i32.const 509
              i32.const 22
              call $__rt_trap
              unreachable
            end
            local.get 118
            i32.load offset=8
            local.get 119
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
              local.set 120
              local.get $mi
              local.set 121
              local.get 121
              local.get 120
              i32.load
              i32.ge_u
              if
                i32.const 0
                i32.const 511
                i32.const 39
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
              local.get $next
              i32.load offset=24
              local.set 122
              local.get $rk
              local.set 123
              local.get 123
              local.get 122
              i32.load
              i32.ge_u
              if
                i32.const 0
                i32.const 511
                i32.const 57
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
                local.set 124
                local.get $rk
                local.set 125
                local.get 125
                local.get 124
                i32.load
                i32.ge_u
                if
                  i32.const 0
                  i32.const 519
                  i32.const 36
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
            local.tee 126
            local.get 126
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 526
              i32.const 18
              call $__rt_trap
              unreachable
            end
            local.get 126
            i32.wrap_i64
            local.set $fk
            local.get $patched
            local.get $rev_patched
            local.set 127
            local.get $fk
            local.set 128
            local.get 128
            local.get 127
            i32.load
            i32.ge_u
            if
              i32.const 0
              i32.const 527
              i32.const 27
              call $__rt_trap
              unreachable
            end
            local.get 127
            i32.load offset=8
            local.get 128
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
    i32.const 1368
    call $__rt_str_eq
    if (result i32)
      local.get $next
      i32.load offset=16
      i32.const 1052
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
      global.get $g8
      i32.const 9
      i32.add
      i32.const 1008
      i32.gt_s
      if
        call $__rt_cmd_flush
      end
      i32.const 16
      global.get $g8
      i32.add
      local.set 129
      local.get 129
      i32.const 10
      i32.store8
      global.get $g8
      i32.const 9
      i32.add
      global.set $g8
      local.get 129
      local.get $h
      i32.store offset=1
      local.get 129
      local.get $next
      i32.load offset=16
      i32.store offset=5
    end
    local.get $h
    local.get $next
    local.get $patched
    i32.const 16
    call $__rt_alloc
    local.set 130
    local.get 130
    i32.const 1
    i32.store
    local.get 130
    local.get $old
    i32.store offset=8
    local.get 130
    return_call $ui_mounted
  )
  (func $ui_patch (;59;) (type 12) (param $parent i32) (param $old i32) (param $next i32) (result i32)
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
  (func $ui_render (;60;) (type 12) (param $root_handle i32) (param $prev i32) (param $next i32) (result i32)
    (local $__match i32) (local $old i32) (local $mounted i32) (local $__inl_parent i32) (local $__inl_node i32)
    i32.const 0
    global.set $g8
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
  (func $json_hex4 (;61;) (type 1) (param $s i32) (param $pos i32) (result i32)
    (local $v i32) (local $i i32) (local $b i32) (local $d i32) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64)
    local.get $pos
    i64.extend_i32_s
    i64.const 4
    i64.add
    local.tee 6
    local.get 6
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 34
      i32.const 8
      call $__rt_trap
      unreachable
    end
    local.get 6
    i32.wrap_i64
    local.get $s
    i32.load
    i32.gt_s
    if
      i32.const -1
      return
    end
    i32.const 0
    local.set $v
    local.get $pos
    local.set $i
    block
      loop
        local.get $i
        local.get $pos
        i64.extend_i32_s
        i64.const 4
        i64.add
        local.tee 7
        local.get 7
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 39
          i32.const 15
          call $__rt_trap
          unreachable
        end
        local.get 7
        i32.wrap_i64
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $s
        local.get $i
        i32.add
        i32.load8_u offset=4
        local.set $b
        i32.const -1
        local.set $d
        local.get $b
        i32.const 48
        i32.ge_s
        if (result i32)
          local.get $b
          i32.const 57
          i32.le_s
        else
          i32.const 0
        end
        if
          local.get $b
          i64.extend_i32_s
          i64.const 48
          i64.sub
          local.tee 8
          local.get 8
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 43
            i32.const 17
            call $__rt_trap
            unreachable
          end
          local.get 8
          i32.wrap_i64
          local.set $d
        else
          local.get $b
          i32.const 97
          i32.ge_s
          if (result i32)
            local.get $b
            i32.const 102
            i32.le_s
          else
            i32.const 0
          end
          if
            local.get $b
            i64.extend_i32_s
            i64.const 87
            i64.sub
            local.tee 9
            local.get 9
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 45
              i32.const 17
              call $__rt_trap
              unreachable
            end
            local.get 9
            i32.wrap_i64
            local.set $d
          else
            local.get $b
            i32.const 65
            i32.ge_s
            if (result i32)
              local.get $b
              i32.const 70
              i32.le_s
            else
              i32.const 0
            end
            if
              local.get $b
              i64.extend_i32_s
              i64.const 55
              i64.sub
              local.tee 10
              local.get 10
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 47
                i32.const 17
                call $__rt_trap
                unreachable
              end
              local.get 10
              i32.wrap_i64
              local.set $d
            end
          end
        end
        local.get $d
        i32.const 0
        i32.lt_s
        if
          i32.const -1
          return
        end
        local.get $v
        i64.extend_i32_s
        i64.const 16
        i64.mul
        local.tee 11
        local.get 11
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 52
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 11
        i32.wrap_i64
        i64.extend_i32_s
        local.get $d
        i64.extend_i32_s
        i64.add
        local.tee 12
        local.get 12
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 52
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 12
        i32.wrap_i64
        local.set $v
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
          i32.const 53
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
    local.get $v
  )
  (func $json_write_str (;62;) (type 2) (param $s i32) (param $out i32)
    (local $n i32) (local $from i32) (local $i i32) (local $b i32) (local $__inl_n i32) (local $__inl_n.7 i32) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64)
    local.get $s
    i32.load
    local.set $n
    local.get $out
    i32.const 1380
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
            i32.const 1388
          else
            local.get $b
            i32.const 92
            i32.eq
            if (result i32)
              i32.const 1396
            else
              local.get $b
              i32.const 10
              i32.eq
              if (result i32)
                i32.const 1404
              else
                local.get $b
                i32.const 9
                i32.eq
                if (result i32)
                  i32.const 1412
                else
                  local.get $b
                  i32.const 13
                  i32.eq
                  if (result i32)
                    i32.const 1420
                  else
                    block (result i32)
                      i32.const 1428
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
                            i32.const 29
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
                              i32.const 45
                              call $__rt_trap
                              unreachable
                            end
                            local.get 9
                            i32.wrap_i64
                          end
                        end
                        call $__rt_char_to_str
                      end
                      call $__rt_str_concat.93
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
                            i32.const 29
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
                              i32.const 45
                              call $__rt_trap
                              unreachable
                            end
                            local.get 11
                            i32.wrap_i64
                          end
                        end
                        call $__rt_char_to_str
                      end
                      call $__rt_str_concat.93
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
            i32.const 20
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
    i32.const 1380
    call $__rt_list_push_4
  )
  (func $json_stringify (;63;) (type 0) (param $j i32) (result i32)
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
  (func $json_write (;64;) (type 2) (param $j i32) (param $out i32)
    (local $__match i32) (local $b i32) (local $n i32) (local $n.5 i64) (local $x f64) (local $s i32) (local $xs i32) (local $i i32) (local $entries i32) (local $i.11 i32) (local $e i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64)
    local.get $j
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if
      local.get $out
      i32.const 1436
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
          i32.const 1196
        else
          block (result i32)
            i32.const 1444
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
                  i32.const 1436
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
                    i32.const 1472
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
                          i32.const 1480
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
                          i32.const 0
                          i32.const 103
                          i32.const 28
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
                          i32.const 21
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
                    i32.const 1488
                    call $__rt_list_push_4
                  end
                else
                  local.get $__match
                  i32.load offset=8
                  local.set $entries
                  block
                    local.get $out
                    i32.const 1496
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
                          i32.const 1480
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
                          i32.const 0
                          i32.const 113
                          i32.const 25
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
                        i32.const 1504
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
                          i32.const 21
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
                    i32.const 1512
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
  (func $json_skip_ws (;65;) (type 1) (param $s i32) (param $start_pos i32) (result i32)
    (local $pos i32) (local $n i32) (local $b i32) (local i64)
    local.get $start_pos
    local.set $pos
    local.get $s
    i32.load
    local.set $n
    block
      loop
        local.get $pos
        local.get $n
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $s
        local.get $pos
        i32.add
        i32.load8_u offset=4
        local.set $b
        local.get $b
        i32.const 32
        i32.eq
        if (result i32)
          i32.const 1
        else
          local.get $b
          i32.const 9
          i32.eq
        end
        if (result i32)
          i32.const 1
        else
          local.get $b
          i32.const 10
          i32.eq
        end
        if (result i32)
          i32.const 1
        else
          local.get $b
          i32.const 13
          i32.eq
        end
        if
          local.get $pos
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
            i32.const 130
            i32.const 19
            call $__rt_trap
            unreachable
          end
          local.get 5
          i32.wrap_i64
          local.set $pos
        else
          block
            br 3
          end
          unreachable
        end
        br 0
      end
    end
    local.get $pos
  )
  (func $json_parse_str_raw (;66;) (type 1) (param $s i32) (param $start_pos i32) (result i32)
    (local $n i32) (local $i i32) (local $out i32) (local $from i32) (local $b i32) (local $last i32) (local $at i32) (local $esc i32) (local $c i32) (local $paired i32) (local $low i32) (local $__inl_val i32) (local $__inl_pos i32) (local $__inl_val.15 i32) (local $__inl_pos.16 i32) (local $__inl_pos.17 i32) (local $__inl_msg i32) (local $__inl_pos.19 i32) (local $__inl_msg.20 i32) (local $__inl_pos.21 i32) (local $__inl_msg.22 i32) (local $__inl_pos.23 i32) (local $__inl_msg.24 i32) (local i64) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i32) (local i32) (local i64) (local i64) (local i32) (local i32)
    local.get $s
    i32.load
    local.set $n
    local.get $start_pos
    i64.extend_i32_s
    i64.const 1
    i64.add
    local.tee 25
    local.get 25
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 148
      i32.const 17
      call $__rt_trap
      unreachable
    end
    local.get 25
    i32.wrap_i64
    local.set $i
    i32.const 12
    call $__rt_alloc
    local.set 26
    i32.const 16
    call $__rt_alloc
    local.set 27
    local.get 26
    i32.const 0
    i32.store
    local.get 26
    i32.const 4
    i32.store offset=4
    local.get 26
    local.get 27
    i32.store offset=8
    local.get 26
    local.set $out
    local.get $i
    local.set $from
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
        i32.const 34
        i32.eq
        if
          local.get $s
          local.get $from
          local.get $i
          call $__rt_str_slice
          local.set $last
          local.get $out
          i32.load
          i32.const 0
          i32.eq
          if
            block (result i32)
              i32.const 16
              call $__rt_alloc
              local.set 28
              local.get 28
              i32.const 5
              i32.store
              local.get 28
              local.get $last
              i32.store offset=8
              local.get 28
              local.set $__inl_val
              local.get $i
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 29
              local.get 29
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 156
                i32.const 64
                call $__rt_trap
                unreachable
              end
              local.get 29
              i32.wrap_i64
              local.set $__inl_pos
              i32.const 16
              call $__rt_alloc
              local.set 30
              local.get 30
              i32.const 1
              i32.store
              local.get 30
              local.get $__inl_val
              i32.store offset=4
              local.get 30
              local.get $__inl_pos
              i32.store offset=8
              local.get 30
              i32.const 1052
              i32.store offset=12
              local.get 30
            end
            return
          end
          local.get $out
          local.get $last
          call $__rt_list_push_4
          block (result i32)
            i32.const 16
            call $__rt_alloc
            local.set 31
            local.get 31
            i32.const 5
            i32.store
            local.get 31
            local.get $out
            call $__rt_str_concat
            i32.store offset=8
            local.get 31
            local.set $__inl_val.15
            local.get $i
            i64.extend_i32_s
            i64.const 1
            i64.add
            local.tee 32
            local.get 32
            i32.wrap_i64
            i64.extend_i32_s
            i64.ne
            if
              i32.const -1
              i32.const 158
              i32.const 56
              call $__rt_trap
              unreachable
            end
            local.get 32
            i32.wrap_i64
            local.set $__inl_pos.16
            i32.const 16
            call $__rt_alloc
            local.set 33
            local.get 33
            i32.const 1
            i32.store
            local.get 33
            local.get $__inl_val.15
            i32.store offset=4
            local.get 33
            local.get $__inl_pos.16
            i32.store offset=8
            local.get 33
            i32.const 1052
            i32.store offset=12
            local.get 33
          end
          return
        end
        local.get $b
        i32.const 92
        i32.eq
        if
          local.get $i
          local.set $at
          local.get $i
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
            i32.const 162
            i32.const 17
            call $__rt_trap
            unreachable
          end
          local.get 34
          i32.wrap_i64
          local.set $i
          local.get $i
          local.get $n
          i32.ge_s
          if
            block (result i32)
              local.get $i
              local.set $__inl_pos.17
              i32.const 1520
              local.set $__inl_msg
              i32.const 16
              call $__rt_alloc
              local.set 35
              local.get 35
              i32.const 0
              i32.store
              local.get 35
              i32.const 8
              call $__rt_alloc
              local.set 36
              local.get 36
              i32.const 0
              i32.store
              local.get 36
              i32.store offset=4
              local.get 35
              local.get $__inl_pos.17
              i32.store offset=8
              local.get 35
              local.get $__inl_msg
              i32.store offset=12
              local.get 35
            end
            return
          end
          local.get $s
          local.get $i
          i32.add
          i32.load8_u offset=4
          local.set $esc
          i32.const 0
          local.set $c
          local.get $esc
          i32.const 110
          i32.eq
          if
            i32.const 10
            local.set $c
          else
            local.get $esc
            i32.const 116
            i32.eq
            if
              i32.const 9
              local.set $c
            else
              local.get $esc
              i32.const 114
              i32.eq
              if
                i32.const 13
                local.set $c
              else
                local.get $esc
                i32.const 98
                i32.eq
                if
                  i32.const 8
                  local.set $c
                else
                  local.get $esc
                  i32.const 102
                  i32.eq
                  if
                    i32.const 12
                    local.set $c
                  else
                    local.get $esc
                    i32.const 34
                    i32.eq
                    if (result i32)
                      i32.const 1
                    else
                      local.get $esc
                      i32.const 92
                      i32.eq
                    end
                    if (result i32)
                      i32.const 1
                    else
                      local.get $esc
                      i32.const 47
                      i32.eq
                    end
                    if
                      local.get $esc
                      local.set $c
                    else
                      local.get $esc
                      i32.const 117
                      i32.eq
                      if
                        local.get $s
                        local.get $i
                        i64.extend_i32_s
                        i64.const 1
                        i64.add
                        local.tee 37
                        local.get 37
                        i32.wrap_i64
                        i64.extend_i32_s
                        i64.ne
                        if
                          i32.const -1
                          i32.const 173
                          i32.const 34
                          call $__rt_trap
                          unreachable
                        end
                        local.get 37
                        i32.wrap_i64
                        call $json_hex4
                        local.set $c
                        local.get $c
                        i32.const 0
                        i32.lt_s
                        if
                          block (result i32)
                            local.get $i
                            local.set $__inl_pos.19
                            i32.const 1544
                            local.set $__inl_msg.20
                            i32.const 16
                            call $__rt_alloc
                            local.set 38
                            local.get 38
                            i32.const 0
                            i32.store
                            local.get 38
                            i32.const 8
                            call $__rt_alloc
                            local.set 39
                            local.get 39
                            i32.const 0
                            i32.store
                            local.get 39
                            i32.store offset=4
                            local.get 38
                            local.get $__inl_pos.19
                            i32.store offset=8
                            local.get 38
                            local.get $__inl_msg.20
                            i32.store offset=12
                            local.get 38
                          end
                          return
                        end
                        local.get $i
                        i64.extend_i32_s
                        i64.const 4
                        i64.add
                        local.tee 40
                        local.get 40
                        i32.wrap_i64
                        i64.extend_i32_s
                        i64.ne
                        if
                          i32.const -1
                          i32.const 175
                          i32.const 21
                          call $__rt_trap
                          unreachable
                        end
                        local.get 40
                        i32.wrap_i64
                        local.set $i
                        local.get $c
                        i32.const 55296
                        i32.ge_s
                        if (result i32)
                          local.get $c
                          i32.const 57343
                          i32.le_s
                        else
                          i32.const 0
                        end
                        if
                          local.get $c
                          i32.const 56320
                          i32.lt_s
                          if (result i32)
                            local.get $i
                            i64.extend_i32_s
                            i64.const 2
                            i64.add
                            local.tee 41
                            local.get 41
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 179
                              i32.const 48
                              call $__rt_trap
                              unreachable
                            end
                            local.get 41
                            i32.wrap_i64
                            local.get $n
                            i32.lt_s
                          else
                            i32.const 0
                          end
                          if (result i32)
                            local.get $s
                            local.get $i
                            i64.extend_i32_s
                            i64.const 1
                            i64.add
                            local.tee 42
                            local.get 42
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 179
                              i32.const 74
                              call $__rt_trap
                              unreachable
                            end
                            local.get 42
                            i32.wrap_i64
                            i32.add
                            i32.load8_u offset=4
                            i32.const 92
                            i32.eq
                          else
                            i32.const 0
                          end
                          if (result i32)
                            local.get $s
                            local.get $i
                            i64.extend_i32_s
                            i64.const 2
                            i64.add
                            local.tee 43
                            local.get 43
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 179
                              i32.const 103
                              call $__rt_trap
                              unreachable
                            end
                            local.get 43
                            i32.wrap_i64
                            i32.add
                            i32.load8_u offset=4
                            i32.const 117
                            i32.eq
                          else
                            i32.const 0
                          end
                          local.set $paired
                          local.get $paired
                          if (result i32)
                            local.get $s
                            local.get $i
                            i64.extend_i32_s
                            i64.const 3
                            i64.add
                            local.tee 44
                            local.get 44
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 180
                              i32.const 56
                              call $__rt_trap
                              unreachable
                            end
                            local.get 44
                            i32.wrap_i64
                            call $json_hex4
                          else
                            block (result i32)
                              i32.const -1
                            end
                          end
                          local.set $low
                          local.get $low
                          i32.const 56320
                          i32.ge_s
                          if (result i32)
                            local.get $low
                            i32.const 57343
                            i32.le_s
                          else
                            i32.const 0
                          end
                          if
                            i64.const 65536
                            local.get $c
                            i64.extend_i32_s
                            i64.const 55296
                            i64.sub
                            local.tee 45
                            local.get 45
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 182
                              i32.const 37
                              call $__rt_trap
                              unreachable
                            end
                            local.get 45
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.const 1024
                            i64.mul
                            local.tee 46
                            local.get 46
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 182
                              i32.const 37
                              call $__rt_trap
                              unreachable
                            end
                            local.get 46
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.add
                            local.tee 47
                            local.get 47
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 182
                              i32.const 29
                              call $__rt_trap
                              unreachable
                            end
                            local.get 47
                            i32.wrap_i64
                            i64.extend_i32_s
                            local.get $low
                            i64.extend_i32_s
                            i64.const 56320
                            i64.sub
                            local.tee 48
                            local.get 48
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 182
                              i32.const 58
                              call $__rt_trap
                              unreachable
                            end
                            local.get 48
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.add
                            local.tee 49
                            local.get 49
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 182
                              i32.const 29
                              call $__rt_trap
                              unreachable
                            end
                            local.get 49
                            i32.wrap_i64
                            local.set $c
                            local.get $i
                            i64.extend_i32_s
                            i64.const 6
                            i64.add
                            local.tee 50
                            local.get 50
                            i32.wrap_i64
                            i64.extend_i32_s
                            i64.ne
                            if
                              i32.const -1
                              i32.const 183
                              i32.const 29
                              call $__rt_trap
                              unreachable
                            end
                            local.get 50
                            i32.wrap_i64
                            local.set $i
                          end
                        end
                      else
                        block
                          block (result i32)
                            local.get $i
                            local.set $__inl_pos.21
                            i32.const 1584
                            local.set $__inl_msg.22
                            i32.const 16
                            call $__rt_alloc
                            local.set 51
                            local.get 51
                            i32.const 0
                            i32.store
                            local.get 51
                            i32.const 8
                            call $__rt_alloc
                            local.set 52
                            local.get 52
                            i32.const 0
                            i32.store
                            local.get 52
                            i32.store offset=4
                            local.get 51
                            local.get $__inl_pos.21
                            i32.store offset=8
                            local.get 51
                            local.get $__inl_msg.22
                            i32.store offset=12
                            local.get 51
                          end
                          return
                        end
                        unreachable
                      end
                    end
                  end
                end
              end
            end
          end
          local.get $out
          local.get $s
          local.get $from
          local.get $at
          call $__rt_str_slice
          call $__rt_list_push_4
          local.get $out
          local.get $c
          call $__rt_char_to_str
          call $__rt_list_push_4
          local.get $i
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 53
          local.get 53
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 190
            i32.const 20
            call $__rt_trap
            unreachable
          end
          local.get 53
          i32.wrap_i64
          local.set $from
        end
        local.get $i
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 54
        local.get 54
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 192
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 54
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    block (result i32)
      local.get $start_pos
      local.set $__inl_pos.23
      i32.const 1624
      local.set $__inl_msg.24
      i32.const 16
      call $__rt_alloc
      local.set 55
      local.get 55
      i32.const 0
      i32.store
      local.get 55
      i32.const 8
      call $__rt_alloc
      local.set 56
      local.get 56
      i32.const 0
      i32.store
      local.get 56
      i32.store offset=4
      local.get 55
      local.get $__inl_pos.23
      i32.store offset=8
      local.get 55
      local.get $__inl_msg.24
      i32.store offset=12
      local.get 55
    end
  )
  (func $json_skip_digits (;67;) (type 1) (param $s i32) (param $pos i32) (result i32)
    (local $i i32) (local i64)
    local.get $pos
    local.set $i
    block
      loop
        local.get $i
        local.get $s
        i32.load
        i32.lt_s
        if (result i32)
          local.get $s
          local.get $i
          i32.add
          i32.load8_u offset=4
          i32.const 48
          i32.ge_s
        else
          i32.const 0
        end
        if (result i32)
          local.get $s
          local.get $i
          i32.add
          i32.load8_u offset=4
          i32.const 57
          i32.le_s
        else
          i32.const 0
        end
        i32.eqz
        br_if 1
        local.get $i
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 3
        local.get 3
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 201
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 3
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    local.get $i
  )
  (func $json_big (;68;) (type 0) (param $raw i32) (result i32)
    (local $neg i32) (local $min i64) (local $v i64) (local $i i32) (local $d i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64) (local i32) (local i32) (local i64) (local i64) (local i64)
    local.get $raw
    i32.const 0
    i32.add
    i32.load8_u offset=4
    i32.const 45
    i32.eq
    local.set $neg
    i64.const -9223372036854775808
    local.set $min
    i64.const 0
    local.set $v
    local.get $neg
    if (result i32)
      i32.const 1
    else
      block (result i32)
        i32.const 0
      end
    end
    local.set $i
    block
      loop
        local.get $i
        local.get $raw
        i32.load
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $raw
        local.get $i
        i32.add
        i32.load8_u offset=4
        i64.extend_i32_s
        i64.const 48
        i64.sub
        local.tee 6
        local.get 6
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 214
          i32.const 17
          call $__rt_trap
          unreachable
        end
        local.get 6
        i32.wrap_i64
        i64.extend_i32_s
        local.set $d
        local.get $v
        local.get $min
        local.set 7
        local.get $d
        local.set 8
        local.get 7
        local.get 8
        i64.add
        local.set 9
        local.get 7
        local.get 9
        i64.xor
        local.get 9
        local.get 8
        i64.xor
        i64.and
        i64.const 0
        i64.lt_s
        if
          i32.const -1
          i32.const 215
          i32.const 16
          call $__rt_trap
          unreachable
        end
        local.get 9
        i64.const 10
        i64.div_s
        i64.lt_s
        if
          i32.const 1024
          return
        end
        local.get $v
        local.set 13
        i64.const 10
        local.set 14
        local.get 13
        local.get 14
        i64.mul
        local.set 15
        local.get 13
        i64.eqz
        if (result i32)
          i32.const 0
        else
          local.get 13
          i64.const -1
          i64.eq
          if (result i32)
            local.get 14
            i64.const -9223372036854775808
            i64.eq
          else
            local.get 15
            local.get 13
            i64.div_s
            local.get 14
            i64.ne
          end
        end
        if
          i32.const -1
          i32.const 218
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 15
        local.set 10
        local.get $d
        local.set 11
        local.get 10
        local.get 11
        i64.sub
        local.set 12
        local.get 10
        local.get 12
        i64.xor
        local.get 10
        local.get 11
        i64.xor
        i64.and
        i64.const 0
        i64.lt_s
        if
          i32.const -1
          i32.const 218
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 12
        local.set $v
        local.get $i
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
          i32.const 219
          i32.const 13
          call $__rt_trap
          unreachable
        end
        local.get 16
        i32.wrap_i64
        local.set $i
        br 0
      end
    end
    local.get $neg
    if
      i32.const 16
      call $__rt_alloc
      local.set 17
      local.get 17
      i32.const 1
      i32.store
      local.get 17
      local.get $v
      i64.store offset=8
      local.get 17
      return
    end
    local.get $v
    local.get $min
    i64.eq
    if (result i32)
      i32.const 1024
    else
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 18
        local.get 18
        i32.const 1
        i32.store
        local.get 18
        i64.const 0
        local.set 19
        local.get $v
        local.set 20
        local.get 19
        local.get 20
        i64.sub
        local.set 21
        local.get 19
        local.get 21
        i64.xor
        local.get 19
        local.get 20
        i64.xor
        i64.and
        i64.const 0
        i64.lt_s
        if
          i32.const -1
          i32.const 224
          i32.const 38
          call $__rt_trap
          unreachable
        end
        local.get 21
        i64.store offset=8
        local.get 18
      end
    end
  )
  (func $json_parse_num (;69;) (type 1) (param $s i32) (param $start_pos i32) (result i32)
    (local $n i32) (local $first i32) (local $i i32) (local $is_float i32) (local $end i32) (local $from i32) (local $end.8 i32) (local $raw i32) (local $__match i32) (local $num i32) (local $__match.12 i32) (local $num.13 i64) (local $__inl_pos i32) (local $__inl_msg i32) (local $__inl_pos.16 i32) (local $__inl_msg.17 i32) (local $__inl_pos.18 i32) (local $__inl_msg.19 i32) (local $__inl_pos.20 i32) (local $__inl_msg.21 i32) (local $__inl_val i32) (local $__inl_pos.23 i32) (local $__inl_val.24 i32) (local $__inl_pos.25 i32) (local $__inl_val.26 i32) (local $__inl_pos.27 i32) (local $__inl_pos.28 i32) (local $__inl_msg.29 i32) (local i64) (local i32) (local i32) (local i64) (local i32) (local i32) (local i64) (local i64) (local i32) (local i32) (local i64) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $s
    i32.load
    local.set $n
    local.get $s
    local.get $start_pos
    i32.add
    i32.load8_u offset=4
    i32.const 45
    i32.eq
    if (result i32)
      local.get $start_pos
      i64.extend_i32_s
      i64.const 1
      i64.add
      local.tee 30
      local.get 30
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 229
        i32.const 51
        call $__rt_trap
        unreachable
      end
      local.get 30
      i32.wrap_i64
    else
      block (result i32)
        local.get $start_pos
      end
    end
    local.set $first
    local.get $s
    local.get $first
    call $json_skip_digits
    local.set $i
    local.get $i
    local.get $first
    i32.eq
    if
      block (result i32)
        local.get $start_pos
        local.set $__inl_pos
        i32.const 1652
        local.set $__inl_msg
        i32.const 16
        call $__rt_alloc
        local.set 31
        local.get 31
        i32.const 0
        i32.store
        local.get 31
        i32.const 8
        call $__rt_alloc
        local.set 32
        local.get 32
        i32.const 0
        i32.store
        local.get 32
        i32.store offset=4
        local.get 31
        local.get $__inl_pos
        i32.store offset=8
        local.get 31
        local.get $__inl_msg
        i32.store offset=12
        local.get 31
      end
      return
    end
    local.get $s
    local.get $first
    i32.add
    i32.load8_u offset=4
    i32.const 48
    i32.eq
    if (result i32)
      local.get $i
      local.get $first
      i64.extend_i32_s
      i64.const 1
      i64.add
      local.tee 33
      local.get 33
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 234
        i32.const 41
        call $__rt_trap
        unreachable
      end
      local.get 33
      i32.wrap_i64
      i32.gt_s
    else
      i32.const 0
    end
    if
      block (result i32)
        local.get $start_pos
        local.set $__inl_pos.16
        i32.const 1680
        local.set $__inl_msg.17
        i32.const 16
        call $__rt_alloc
        local.set 34
        local.get 34
        i32.const 0
        i32.store
        local.get 34
        i32.const 8
        call $__rt_alloc
        local.set 35
        local.get 35
        i32.const 0
        i32.store
        local.get 35
        i32.store offset=4
        local.get 34
        local.get $__inl_pos.16
        i32.store offset=8
        local.get 34
        local.get $__inl_msg.17
        i32.store offset=12
        local.get 34
      end
      return
    end
    i32.const 0
    local.set $is_float
    local.get $i
    local.get $n
    i32.lt_s
    if (result i32)
      local.get $s
      local.get $i
      i32.add
      i32.load8_u offset=4
      i32.const 46
      i32.eq
    else
      i32.const 0
    end
    if
      local.get $s
      local.get $i
      i64.extend_i32_s
      i64.const 1
      i64.add
      local.tee 36
      local.get 36
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 239
        i32.const 39
        call $__rt_trap
        unreachable
      end
      local.get 36
      i32.wrap_i64
      call $json_skip_digits
      local.set $end
      local.get $end
      local.get $i
      i64.extend_i32_s
      i64.const 1
      i64.add
      local.tee 37
      local.get 37
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 240
        i32.const 19
        call $__rt_trap
        unreachable
      end
      local.get 37
      i32.wrap_i64
      i32.eq
      if
        block (result i32)
          local.get $end
          local.set $__inl_pos.18
          i32.const 1724
          local.set $__inl_msg.19
          i32.const 16
          call $__rt_alloc
          local.set 38
          local.get 38
          i32.const 0
          i32.store
          local.get 38
          i32.const 8
          call $__rt_alloc
          local.set 39
          local.get 39
          i32.const 0
          i32.store
          local.get 39
          i32.store offset=4
          local.get 38
          local.get $__inl_pos.18
          i32.store offset=8
          local.get 38
          local.get $__inl_msg.19
          i32.store offset=12
          local.get 38
        end
        return
      end
      local.get $end
      local.set $i
      i32.const 1
      local.set $is_float
    end
    local.get $i
    local.get $n
    i32.lt_s
    if (result i32)
      local.get $s
      local.get $i
      i32.add
      i32.load8_u offset=4
      i32.const 101
      i32.eq
      if (result i32)
        i32.const 1
      else
        local.get $s
        local.get $i
        i32.add
        i32.load8_u offset=4
        i32.const 69
        i32.eq
      end
    else
      i32.const 0
    end
    if
      local.get $i
      i64.extend_i32_s
      i64.const 1
      i64.add
      local.tee 40
      local.get 40
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 247
        i32.const 24
        call $__rt_trap
        unreachable
      end
      local.get 40
      i32.wrap_i64
      local.set $from
      local.get $from
      local.get $n
      i32.lt_s
      if (result i32)
        local.get $s
        local.get $from
        i32.add
        i32.load8_u offset=4
        i32.const 43
        i32.eq
        if (result i32)
          i32.const 1
        else
          local.get $s
          local.get $from
          i32.add
          i32.load8_u offset=4
          i32.const 45
          i32.eq
        end
      else
        i32.const 0
      end
      if
        local.get $from
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 41
        local.get 41
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 249
          i32.const 20
          call $__rt_trap
          unreachable
        end
        local.get 41
        i32.wrap_i64
        local.set $from
      end
      local.get $s
      local.get $from
      call $json_skip_digits
      local.set $end.8
      local.get $end.8
      local.get $from
      i32.eq
      if
        block (result i32)
          local.get $end.8
          local.set $__inl_pos.20
          i32.const 1764
          local.set $__inl_msg.21
          i32.const 16
          call $__rt_alloc
          local.set 42
          local.get 42
          i32.const 0
          i32.store
          local.get 42
          i32.const 8
          call $__rt_alloc
          local.set 43
          local.get 43
          i32.const 0
          i32.store
          local.get 43
          i32.store offset=4
          local.get 42
          local.get $__inl_pos.20
          i32.store offset=8
          local.get 42
          local.get $__inl_msg.21
          i32.store offset=12
          local.get 42
        end
        return
      end
      local.get $end.8
      local.set $i
      i32.const 1
      local.set $is_float
    end
    local.get $s
    local.get $start_pos
    local.get $i
    call $__rt_str_slice
    local.set $raw
    local.get $is_float
    if (result i32)
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 44
        local.get 44
        i32.const 4
        i32.store
        local.get 44
        local.get $raw
        call $text_to_float
        f64.store offset=8
        local.get 44
        local.set $__inl_val
        local.get $i
        local.set $__inl_pos.23
        i32.const 16
        call $__rt_alloc
        local.set 45
        local.get 45
        i32.const 1
        i32.store
        local.get 45
        local.get $__inl_val
        i32.store offset=4
        local.get 45
        local.get $__inl_pos.23
        i32.store offset=8
        local.get 45
        i32.const 1052
        i32.store offset=12
        local.get 45
      end
    else
      block (result i32)
        local.get $raw
        call $__rt_str_to_int
        local.set $__match
        local.get $__match
        i32.load
        i32.const 1
        i32.eq
        if (result i32)
          local.get $__match
          i32.load offset=8
          local.set $num
          block (result i32)
            i32.const 16
            call $__rt_alloc
            local.set 46
            local.get 46
            i32.const 2
            i32.store
            local.get 46
            local.get $num
            i32.store offset=8
            local.get 46
            local.set $__inl_val.24
            local.get $i
            local.set $__inl_pos.25
            i32.const 16
            call $__rt_alloc
            local.set 47
            local.get 47
            i32.const 1
            i32.store
            local.get 47
            local.get $__inl_val.24
            i32.store offset=4
            local.get 47
            local.get $__inl_pos.25
            i32.store offset=8
            local.get 47
            i32.const 1052
            i32.store offset=12
            local.get 47
          end
        else
          local.get $raw
          call $json_big
          local.set $__match.12
          local.get $__match.12
          i32.load
          i32.const 1
          i32.eq
          if (result i32)
            local.get $__match.12
            i64.load offset=8
            local.set $num.13
            block (result i32)
              i32.const 16
              call $__rt_alloc
              local.set 48
              local.get 48
              i32.const 3
              i32.store
              local.get 48
              local.get $num.13
              i64.store offset=8
              local.get 48
              local.set $__inl_val.26
              local.get $i
              local.set $__inl_pos.27
              i32.const 16
              call $__rt_alloc
              local.set 49
              local.get 49
              i32.const 1
              i32.store
              local.get 49
              local.get $__inl_val.26
              i32.store offset=4
              local.get 49
              local.get $__inl_pos.27
              i32.store offset=8
              local.get 49
              i32.const 1052
              i32.store offset=12
              local.get 49
            end
          else
            block (result i32)
              local.get $start_pos
              local.set $__inl_pos.28
              i32.const 1808
              local.set $__inl_msg.29
              i32.const 16
              call $__rt_alloc
              local.set 50
              local.get 50
              i32.const 0
              i32.store
              local.get 50
              i32.const 8
              call $__rt_alloc
              local.set 51
              local.get 51
              i32.const 0
              i32.store
              local.get 51
              i32.store offset=4
              local.get 50
              local.get $__inl_pos.28
              i32.store offset=8
              local.get 50
              local.get $__inl_msg.29
              i32.store offset=12
              local.get 50
            end
          end
        end
      end
    end
  )
  (func $json_parse_val (;70;) (type 1) (param $s i32) (param $pos0 i32) (result i32)
    (local $pos i32) (local $n i32) (local $b i32) (local $__inl_pos i32) (local $__inl_msg i32) (local $__inl_val i32) (local $__inl_pos.8 i32) (local $__inl_val.9 i32) (local $__inl_pos.10 i32) (local $__inl_val.11 i32) (local $__inl_pos.12 i32) (local $__inl_pos.13 i32) (local $__inl_msg.14 i32) (local i32) (local i32) (local i64) (local i64) (local i32) (local i64) (local i32) (local i64) (local i64) (local i32) (local i64) (local i32) (local i64) (local i64) (local i32) (local i64) (local i32) (local i32) (local i32)
    local.get $s
    local.get $pos0
    call $json_skip_ws
    local.set $pos
    local.get $s
    i32.load
    local.set $n
    local.get $pos
    local.get $n
    i32.ge_s
    if
      block (result i32)
        local.get $pos
        local.set $__inl_pos
        i32.const 1836
        local.set $__inl_msg
        i32.const 16
        call $__rt_alloc
        local.set 15
        local.get 15
        i32.const 0
        i32.store
        local.get 15
        i32.const 8
        call $__rt_alloc
        local.set 16
        local.get 16
        i32.const 0
        i32.store
        local.get 16
        i32.store offset=4
        local.get 15
        local.get $__inl_pos
        i32.store offset=8
        local.get 15
        local.get $__inl_msg
        i32.store offset=12
        local.get 15
      end
      return
    end
    local.get $s
    local.get $pos
    i32.add
    i32.load8_u offset=4
    local.set $b
    local.get $b
    i32.const 34
    i32.eq
    if
      local.get $s
      local.get $pos
      return_call $json_parse_str_raw
      return
    end
    local.get $b
    i32.const 123
    i32.eq
    if
      local.get $s
      local.get $pos
      return_call $json_parse_obj
      return
    end
    local.get $b
    i32.const 91
    i32.eq
    if
      local.get $s
      local.get $pos
      return_call $json_parse_arr
      return
    end
    local.get $b
    i32.const 116
    i32.eq
    if (result i32)
      local.get $pos
      i64.extend_i32_s
      i64.const 4
      i64.add
      local.tee 17
      local.get 17
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 288
        i32.const 21
        call $__rt_trap
        unreachable
      end
      local.get 17
      i32.wrap_i64
      local.get $n
      i32.le_s
    else
      i32.const 0
    end
    if (result i32)
      local.get $s
      local.get $pos
      local.get $pos
      i64.extend_i32_s
      i64.const 4
      i64.add
      local.tee 18
      local.get 18
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 288
        i32.const 56
        call $__rt_trap
        unreachable
      end
      local.get 18
      i32.wrap_i64
      call $__rt_str_slice
      i32.const 1196
      call $__rt_str_eq
    else
      i32.const 0
    end
    if
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 19
        local.get 19
        i32.const 1
        i32.store
        local.get 19
        i32.const 1
        i32.store offset=8
        local.get 19
        local.set $__inl_val
        local.get $pos
        i64.extend_i32_s
        i64.const 4
        i64.add
        local.tee 20
        local.get 20
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 289
          i32.const 42
          call $__rt_trap
          unreachable
        end
        local.get 20
        i32.wrap_i64
        local.set $__inl_pos.8
        i32.const 16
        call $__rt_alloc
        local.set 21
        local.get 21
        i32.const 1
        i32.store
        local.get 21
        local.get $__inl_val
        i32.store offset=4
        local.get 21
        local.get $__inl_pos.8
        i32.store offset=8
        local.get 21
        i32.const 1052
        i32.store offset=12
        local.get 21
      end
      return
    end
    local.get $b
    i32.const 102
    i32.eq
    if (result i32)
      local.get $pos
      i64.extend_i32_s
      i64.const 5
      i64.add
      local.tee 22
      local.get 22
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 291
        i32.const 21
        call $__rt_trap
        unreachable
      end
      local.get 22
      i32.wrap_i64
      local.get $n
      i32.le_s
    else
      i32.const 0
    end
    if (result i32)
      local.get $s
      local.get $pos
      local.get $pos
      i64.extend_i32_s
      i64.const 5
      i64.add
      local.tee 23
      local.get 23
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 291
        i32.const 56
        call $__rt_trap
        unreachable
      end
      local.get 23
      i32.wrap_i64
      call $__rt_str_slice
      i32.const 1444
      call $__rt_str_eq
    else
      i32.const 0
    end
    if
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 24
        local.get 24
        i32.const 1
        i32.store
        local.get 24
        i32.const 0
        i32.store offset=8
        local.get 24
        local.set $__inl_val.9
        local.get $pos
        i64.extend_i32_s
        i64.const 5
        i64.add
        local.tee 25
        local.get 25
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 292
          i32.const 43
          call $__rt_trap
          unreachable
        end
        local.get 25
        i32.wrap_i64
        local.set $__inl_pos.10
        i32.const 16
        call $__rt_alloc
        local.set 26
        local.get 26
        i32.const 1
        i32.store
        local.get 26
        local.get $__inl_val.9
        i32.store offset=4
        local.get 26
        local.get $__inl_pos.10
        i32.store offset=8
        local.get 26
        i32.const 1052
        i32.store offset=12
        local.get 26
      end
      return
    end
    local.get $b
    i32.const 110
    i32.eq
    if (result i32)
      local.get $pos
      i64.extend_i32_s
      i64.const 4
      i64.add
      local.tee 27
      local.get 27
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 294
        i32.const 21
        call $__rt_trap
        unreachable
      end
      local.get 27
      i32.wrap_i64
      local.get $n
      i32.le_s
    else
      i32.const 0
    end
    if (result i32)
      local.get $s
      local.get $pos
      local.get $pos
      i64.extend_i32_s
      i64.const 4
      i64.add
      local.tee 28
      local.get 28
      i32.wrap_i64
      i64.extend_i32_s
      i64.ne
      if
        i32.const -1
        i32.const 294
        i32.const 56
        call $__rt_trap
        unreachable
      end
      local.get 28
      i32.wrap_i64
      call $__rt_str_slice
      i32.const 1436
      call $__rt_str_eq
    else
      i32.const 0
    end
    if
      block (result i32)
        i32.const 8
        call $__rt_alloc
        local.set 29
        local.get 29
        i32.const 0
        i32.store
        local.get 29
        local.set $__inl_val.11
        local.get $pos
        i64.extend_i32_s
        i64.const 4
        i64.add
        local.tee 30
        local.get 30
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 295
          i32.const 36
          call $__rt_trap
          unreachable
        end
        local.get 30
        i32.wrap_i64
        local.set $__inl_pos.12
        i32.const 16
        call $__rt_alloc
        local.set 31
        local.get 31
        i32.const 1
        i32.store
        local.get 31
        local.get $__inl_val.11
        i32.store offset=4
        local.get 31
        local.get $__inl_pos.12
        i32.store offset=8
        local.get 31
        i32.const 1052
        i32.store offset=12
        local.get 31
      end
      return
    end
    local.get $b
    i32.const 45
    i32.eq
    if (result i32)
      i32.const 1
    else
      local.get $b
      i32.const 48
      i32.ge_s
      if (result i32)
        local.get $b
        i32.const 57
        i32.le_s
      else
        i32.const 0
      end
    end
    if
      local.get $s
      local.get $pos
      return_call $json_parse_num
      return
    end
    block (result i32)
      local.get $pos
      local.set $__inl_pos.13
      i32.const 1864
      local.set $__inl_msg.14
      i32.const 16
      call $__rt_alloc
      local.set 32
      local.get 32
      i32.const 0
      i32.store
      local.get 32
      i32.const 8
      call $__rt_alloc
      local.set 33
      local.get 33
      i32.const 0
      i32.store
      local.get 33
      i32.store offset=4
      local.get 32
      local.get $__inl_pos.13
      i32.store offset=8
      local.get 32
      local.get $__inl_msg.14
      i32.store offset=12
      local.get 32
    end
  )
  (func $json_parse_arr (;71;) (type 1) (param $s i32) (param $pos0 i32) (result i32)
    (local $n i32) (local $pos i32) (local $items i32) (local $r i32) (local $__inl_val i32) (local $__inl_pos i32) (local $__inl_val.8 i32) (local $__inl_pos.9 i32) (local $__inl_pos.10 i32) (local $__inl_msg i32) (local $__inl_pos.12 i32) (local $__inl_msg.13 i32) (local i64) (local i32) (local i32) (local i32) (local i64) (local i32) (local i64) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $s
    i32.load
    local.set $n
    local.get $s
    local.get $pos0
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
      i32.const 305
      i32.const 35
      call $__rt_trap
      unreachable
    end
    local.get 14
    i32.wrap_i64
    call $json_skip_ws
    local.set $pos
    i32.const 12
    call $__rt_alloc
    local.set 15
    i32.const 16
    call $__rt_alloc
    local.set 16
    local.get 15
    i32.const 0
    i32.store
    local.get 15
    i32.const 4
    i32.store offset=4
    local.get 15
    local.get 16
    i32.store offset=8
    local.get 15
    local.set $items
    local.get $pos
    local.get $n
    i32.lt_s
    if (result i32)
      local.get $s
      local.get $pos
      i32.add
      i32.load8_u offset=4
      i32.const 93
      i32.eq
    else
      i32.const 0
    end
    if
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 17
        local.get 17
        i32.const 6
        i32.store
        local.get 17
        local.get $items
        i32.store offset=8
        local.get 17
        local.set $__inl_val
        local.get $pos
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
          i32.const 308
          i32.const 42
          call $__rt_trap
          unreachable
        end
        local.get 18
        i32.wrap_i64
        local.set $__inl_pos
        i32.const 16
        call $__rt_alloc
        local.set 19
        local.get 19
        i32.const 1
        i32.store
        local.get 19
        local.get $__inl_val
        i32.store offset=4
        local.get 19
        local.get $__inl_pos
        i32.store offset=8
        local.get 19
        i32.const 1052
        i32.store offset=12
        local.get 19
      end
      return
    end
    block
      loop
        local.get $pos
        local.get $n
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $s
        local.get $pos
        call $json_parse_val
        local.set $r
        local.get $r
        i32.load
        i32.eqz
        if
          local.get $r
          return
        end
        local.get $items
        local.get $r
        i32.load offset=4
        call $__rt_list_push_4
        local.get $s
        local.get $r
        i32.load offset=8
        call $json_skip_ws
        local.set $pos
        local.get $pos
        local.get $n
        i32.lt_s
        if (result i32)
          local.get $s
          local.get $pos
          i32.add
          i32.load8_u offset=4
          i32.const 44
          i32.eq
        else
          i32.const 0
        end
        if
          local.get $pos
          i64.extend_i32_s
          i64.const 1
          i64.add
          local.tee 20
          local.get 20
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 316
            i32.const 19
            call $__rt_trap
            unreachable
          end
          local.get 20
          i32.wrap_i64
          local.set $pos
        else
          local.get $pos
          local.get $n
          i32.lt_s
          if (result i32)
            local.get $s
            local.get $pos
            i32.add
            i32.load8_u offset=4
            i32.const 93
            i32.eq
          else
            i32.const 0
          end
          if
            block (result i32)
              i32.const 16
              call $__rt_alloc
              local.set 21
              local.get 21
              i32.const 6
              i32.store
              local.get 21
              local.get $items
              i32.store offset=8
              local.get 21
              local.set $__inl_val.8
              local.get $pos
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 22
              local.get 22
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 318
                i32.const 46
                call $__rt_trap
                unreachable
              end
              local.get 22
              i32.wrap_i64
              local.set $__inl_pos.9
              i32.const 16
              call $__rt_alloc
              local.set 23
              local.get 23
              i32.const 1
              i32.store
              local.get 23
              local.get $__inl_val.8
              i32.store offset=4
              local.get 23
              local.get $__inl_pos.9
              i32.store offset=8
              local.get 23
              i32.const 1052
              i32.store offset=12
              local.get 23
            end
            return
          else
            block
              block (result i32)
                local.get $pos
                local.set $__inl_pos.10
                i32.const 1892
                local.set $__inl_msg
                i32.const 16
                call $__rt_alloc
                local.set 24
                local.get 24
                i32.const 0
                i32.store
                local.get 24
                i32.const 8
                call $__rt_alloc
                local.set 25
                local.get 25
                i32.const 0
                i32.store
                local.get 25
                i32.store offset=4
                local.get 24
                local.get $__inl_pos.10
                i32.store offset=8
                local.get 24
                local.get $__inl_msg
                i32.store offset=12
                local.get 24
              end
              return
            end
            unreachable
          end
          unreachable
        end
        br 0
      end
    end
    block (result i32)
      local.get $pos0
      local.set $__inl_pos.12
      i32.const 1932
      local.set $__inl_msg.13
      i32.const 16
      call $__rt_alloc
      local.set 26
      local.get 26
      i32.const 0
      i32.store
      local.get 26
      i32.const 8
      call $__rt_alloc
      local.set 27
      local.get 27
      i32.const 0
      i32.store
      local.get 27
      i32.store offset=4
      local.get 26
      local.get $__inl_pos.12
      i32.store offset=8
      local.get 26
      local.get $__inl_msg.13
      i32.store offset=12
      local.get 26
    end
  )
  (func $json_parse_obj (;72;) (type 1) (param $s i32) (param $pos0 i32) (result i32)
    (local $n i32) (local $pos i32) (local $entries i32) (local $kr i32) (local $__match i32) (local $k i32) (local $key_str i32) (local $vr i32) (local $__inl_val i32) (local $__inl_pos i32) (local $__inl_pos.12 i32) (local $__inl_msg i32) (local $__inl_pos.14 i32) (local $__inl_msg.15 i32) (local $__inl_val.16 i32) (local $__inl_pos.17 i32) (local $__inl_pos.18 i32) (local $__inl_msg.19 i32) (local $__inl_pos.20 i32) (local $__inl_msg.21 i32) (local i64) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i64) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get $s
    i32.load
    local.set $n
    local.get $s
    local.get $pos0
    i64.extend_i32_s
    i64.const 1
    i64.add
    local.tee 22
    local.get 22
    i32.wrap_i64
    i64.extend_i32_s
    i64.ne
    if
      i32.const -1
      i32.const 328
      i32.const 35
      call $__rt_trap
      unreachable
    end
    local.get 22
    i32.wrap_i64
    call $json_skip_ws
    local.set $pos
    i32.const 12
    call $__rt_alloc
    local.set 23
    i32.const 16
    call $__rt_alloc
    local.set 24
    local.get 23
    i32.const 0
    i32.store
    local.get 23
    i32.const 4
    i32.store offset=4
    local.get 23
    local.get 24
    i32.store offset=8
    local.get 23
    local.set $entries
    local.get $pos
    local.get $n
    i32.lt_s
    if (result i32)
      local.get $s
      local.get $pos
      i32.add
      i32.load8_u offset=4
      i32.const 125
      i32.eq
    else
      i32.const 0
    end
    if
      block (result i32)
        i32.const 16
        call $__rt_alloc
        local.set 25
        local.get 25
        i32.const 7
        i32.store
        local.get 25
        local.get $entries
        i32.store offset=8
        local.get 25
        local.set $__inl_val
        local.get $pos
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 26
        local.get 26
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 331
          i32.const 44
          call $__rt_trap
          unreachable
        end
        local.get 26
        i32.wrap_i64
        local.set $__inl_pos
        i32.const 16
        call $__rt_alloc
        local.set 27
        local.get 27
        i32.const 1
        i32.store
        local.get 27
        local.get $__inl_val
        i32.store offset=4
        local.get 27
        local.get $__inl_pos
        i32.store offset=8
        local.get 27
        i32.const 1052
        i32.store offset=12
        local.get 27
      end
      return
    end
    block
      loop
        local.get $pos
        local.get $n
        i32.lt_s
        i32.eqz
        br_if 1
        local.get $s
        local.get $pos
        call $json_skip_ws
        local.set $pos
        local.get $pos
        local.get $n
        i32.ge_s
        if (result i32)
          i32.const 1
        else
          local.get $s
          local.get $pos
          i32.add
          i32.load8_u offset=4
          i32.const 34
          i32.ne
        end
        if
          block (result i32)
            local.get $pos
            local.set $__inl_pos.12
            i32.const 1960
            local.set $__inl_msg
            i32.const 16
            call $__rt_alloc
            local.set 28
            local.get 28
            i32.const 0
            i32.store
            local.get 28
            i32.const 8
            call $__rt_alloc
            local.set 29
            local.get 29
            i32.const 0
            i32.store
            local.get 29
            i32.store offset=4
            local.get 28
            local.get $__inl_pos.12
            i32.store offset=8
            local.get 28
            local.get $__inl_msg
            i32.store offset=12
            local.get 28
          end
          return
        end
        local.get $s
        local.get $pos
        call $json_parse_str_raw
        local.set $kr
        local.get $kr
        i32.load
        i32.eqz
        if
          local.get $kr
          return
        end
        local.get $kr
        i32.load offset=4
        local.set $__match
        local.get $__match
        i32.load
        i32.const 5
        i32.eq
        if (result i32)
          local.get $__match
          i32.load offset=8
          local.set $k
          local.get $k
        else
          i32.const 1052
        end
        local.set $key_str
        local.get $s
        local.get $kr
        i32.load offset=8
        call $json_skip_ws
        local.set $pos
        local.get $pos
        local.get $n
        i32.ge_s
        if (result i32)
          i32.const 1
        else
          local.get $s
          local.get $pos
          i32.add
          i32.load8_u offset=4
          i32.const 58
          i32.ne
        end
        if
          block (result i32)
            local.get $pos
            local.set $__inl_pos.14
            i32.const 2004
            local.set $__inl_msg.15
            i32.const 16
            call $__rt_alloc
            local.set 30
            local.get 30
            i32.const 0
            i32.store
            local.get 30
            i32.const 8
            call $__rt_alloc
            local.set 31
            local.get 31
            i32.const 0
            i32.store
            local.get 31
            i32.store offset=4
            local.get 30
            local.get $__inl_pos.14
            i32.store offset=8
            local.get 30
            local.get $__inl_msg.15
            i32.store offset=12
            local.get 30
          end
          return
        end
        local.get $s
        local.get $pos
        i64.extend_i32_s
        i64.const 1
        i64.add
        local.tee 32
        local.get 32
        i32.wrap_i64
        i64.extend_i32_s
        i64.ne
        if
          i32.const -1
          i32.const 348
          i32.const 36
          call $__rt_trap
          unreachable
        end
        local.get 32
        i32.wrap_i64
        call $json_parse_val
        local.set $vr
        local.get $vr
        i32.load
        i32.eqz
        if
          local.get $vr
          return
        end
        local.get $entries
        i32.const 8
        call $__rt_alloc
        local.set 33
        local.get 33
        local.get $key_str
        i32.store
        local.get 33
        local.get $vr
        i32.load offset=4
        i32.store offset=4
        local.get 33
        call $__rt_list_push_4
        local.get $s
        local.get $vr
        i32.load offset=8
        call $json_skip_ws
        local.set $pos
        local.get $pos
        local.get $n
        i32.lt_s
        if (result i32)
          local.get $s
          local.get $pos
          i32.add
          i32.load8_u offset=4
          i32.const 44
          i32.eq
        else
          i32.const 0
        end
        if
          local.get $pos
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
            i32.const 353
            i32.const 19
            call $__rt_trap
            unreachable
          end
          local.get 34
          i32.wrap_i64
          local.set $pos
        else
          local.get $pos
          local.get $n
          i32.lt_s
          if (result i32)
            local.get $s
            local.get $pos
            i32.add
            i32.load8_u offset=4
            i32.const 125
            i32.eq
          else
            i32.const 0
          end
          if
            block (result i32)
              i32.const 16
              call $__rt_alloc
              local.set 35
              local.get 35
              i32.const 7
              i32.store
              local.get 35
              local.get $entries
              i32.store offset=8
              local.get 35
              local.set $__inl_val.16
              local.get $pos
              i64.extend_i32_s
              i64.const 1
              i64.add
              local.tee 36
              local.get 36
              i32.wrap_i64
              i64.extend_i32_s
              i64.ne
              if
                i32.const -1
                i32.const 355
                i32.const 48
                call $__rt_trap
                unreachable
              end
              local.get 36
              i32.wrap_i64
              local.set $__inl_pos.17
              i32.const 16
              call $__rt_alloc
              local.set 37
              local.get 37
              i32.const 1
              i32.store
              local.get 37
              local.get $__inl_val.16
              i32.store offset=4
              local.get 37
              local.get $__inl_pos.17
              i32.store offset=8
              local.get 37
              i32.const 1052
              i32.store offset=12
              local.get 37
            end
            return
          else
            block
              block (result i32)
                local.get $pos
                local.set $__inl_pos.18
                i32.const 2040
                local.set $__inl_msg.19
                i32.const 16
                call $__rt_alloc
                local.set 38
                local.get 38
                i32.const 0
                i32.store
                local.get 38
                i32.const 8
                call $__rt_alloc
                local.set 39
                local.get 39
                i32.const 0
                i32.store
                local.get 39
                i32.store offset=4
                local.get 38
                local.get $__inl_pos.18
                i32.store offset=8
                local.get 38
                local.get $__inl_msg.19
                i32.store offset=12
                local.get 38
              end
              return
            end
            unreachable
          end
          unreachable
        end
        br 0
      end
    end
    block (result i32)
      local.get $pos0
      local.set $__inl_pos.20
      i32.const 2080
      local.set $__inl_msg.21
      i32.const 16
      call $__rt_alloc
      local.set 40
      local.get 40
      i32.const 0
      i32.store
      local.get 40
      i32.const 8
      call $__rt_alloc
      local.set 41
      local.get 41
      i32.const 0
      i32.store
      local.get 41
      i32.store offset=4
      local.get 40
      local.get $__inl_pos.20
      i32.store offset=8
      local.get 40
      local.get $__inl_msg.21
      i32.store offset=12
      local.get 40
    end
  )
  (func $json_parse (;73;) (type 0) (param $src i32) (result i32)
    (local $r i32) (local $tail i32) (local i32) (local i32) (local i32)
    local.get $src
    i32.const 0
    call $json_parse_val
    local.set $r
    local.get $r
    i32.load
    i32.eqz
    if
      i32.const 16
      call $__rt_alloc
      local.set 3
      local.get 3
      i32.const 1
      i32.store
      local.get 3
      local.get $r
      i32.load offset=12
      i32.store offset=8
      local.get 3
      return
    end
    local.get $src
    local.get $r
    i32.load offset=8
    call $json_skip_ws
    local.set $tail
    local.get $tail
    local.get $src
    i32.load
    i32.ne
    if
      i32.const 16
      call $__rt_alloc
      local.set 4
      local.get 4
      i32.const 1
      i32.store
      local.get 4
      i32.const 2108
      i32.store offset=8
      local.get 4
      return
    end
    i32.const 16
    call $__rt_alloc
    local.set 5
    local.get 5
    i32.const 0
    i32.store
    local.get 5
    local.get $r
    i32.load offset=4
    i32.store offset=8
    local.get 5
  )
  (func $json_get (;74;) (type 1) (param $obj i32) (param $key i32) (result i32)
    (local $__match i32) (local $entries i32) (local $__for_list i32) (local $__for_idx i32) (local $e i32) (local i32) (local i32) (local i64) (local i32)
    local.get $obj
    local.set $__match
    local.get $__match
    i32.load
    i32.const 7
    i32.eq
    if (result i32)
      local.get $__match
      i32.load offset=8
      local.set $entries
      block (result i32)
        block
          local.get $entries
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
                i32.const 0
                i32.const 378
                i32.const 13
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
              local.set $e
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
                i32.const 378
                i32.const 13
                call $__rt_trap
                unreachable
              end
              local.get 9
              i32.wrap_i64
              local.set $__for_idx
              local.get $e
              i32.load
              local.get $key
              call $__rt_str_eq
              if
                i32.const 16
                call $__rt_alloc
                local.set 10
                local.get 10
                i32.const 1
                i32.store
                local.get 10
                local.get $e
                i32.load offset=4
                i32.store offset=8
                local.get 10
                return
              end
              br 0
            end
          end
        end
        i32.const 1024
      end
    else
      i32.const 1024
    end
  )
  (func $save_notes (;75;) (type 14)
    (local $items i32) (local $__for_list i32) (local $__for_idx i32) (local $n i32) (local $obj i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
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
    local.set $items
    block
      global.get $notes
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
            i32.const 0
            i32.const 19
            i32.const 5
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
            i32.const 19
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 9
          i32.wrap_i64
          local.set $__for_idx
          local.get $items
          i32.const 16
          call $__rt_alloc
          local.set 10
          local.get 10
          i32.const 5
          i32.store
          local.get 10
          local.get $n
          i32.store offset=8
          local.get 10
          call $__rt_list_push_4
          br 0
        end
      end
    end
    i32.const 16
    call $__rt_alloc
    local.set 11
    local.get 11
    i32.const 7
    i32.store
    local.get 11
    i32.const 12
    call $__rt_alloc
    local.set 12
    i32.const 16
    call $__rt_alloc
    local.set 13
    local.get 12
    i32.const 1
    i32.store
    local.get 12
    i32.const 4
    i32.store offset=4
    local.get 12
    local.get 13
    i32.store offset=8
    local.get 13
    i32.const 8
    call $__rt_alloc
    local.set 14
    local.get 14
    i32.const 2480
    i32.store
    local.get 14
    i32.const 16
    call $__rt_alloc
    local.set 15
    local.get 15
    i32.const 6
    i32.store
    local.get 15
    local.get $items
    i32.store offset=8
    local.get 15
    i32.store offset=4
    local.get 14
    i32.store
    local.get 12
    i32.store offset=8
    local.get 11
    local.set $obj
    i32.const 2492
    local.get $obj
    call $json_stringify
    return_call $storage_set
  )
  (func $load_notes (;76;) (type 14)
    (local $raw i32) (local $__match i32) (local $doc i32) (local $__match.3 i32) (local $val i32) (local $__match.5 i32) (local $xs i32) (local $loaded i32) (local $__for_list i32) (local $__for_idx i32) (local $item i32) (local $__match.11 i32) (local $s i32) (local $__inl_j i32) (local $__inl___match i32) (local $__inl_s i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32)
    i32.const 2492
    call $storage_get
    local.set $raw
    local.get $raw
    i32.load
    i32.const 0
    i32.eq
    if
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
      i32.const 2512
      i32.store
      local.get 17
      i32.const 2540
      i32.store offset=4
      local.get 16
      global.set $notes
      return
    end
    local.get $raw
    call $json_parse
    local.set $__match
    local.get $__match
    i32.load
    i32.const 0
    i32.eq
    if
      local.get $__match
      i32.load offset=8
      local.set $doc
      local.get $doc
      i32.const 2480
      call $json_get
      local.set $__match.3
      local.get $__match.3
      i32.load
      i32.const 1
      i32.eq
      if
        local.get $__match.3
        i32.load offset=8
        local.set $val
        local.get $val
        local.set $__match.5
        local.get $__match.5
        i32.load
        i32.const 6
        i32.eq
        if
          local.get $__match.5
          i32.load offset=8
          local.set $xs
          block
            i32.const 12
            call $__rt_alloc
            local.set 18
            i32.const 16
            call $__rt_alloc
            local.set 19
            local.get 18
            i32.const 0
            i32.store
            local.get 18
            i32.const 4
            i32.store offset=4
            local.get 18
            local.get 19
            i32.store offset=8
            local.get 18
            local.set $loaded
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
                  local.set 20
                  local.get $__for_idx
                  local.set 21
                  local.get 21
                  local.get 20
                  i32.load
                  i32.ge_u
                  if
                    i32.const 0
                    i32.const 37
                    i32.const 21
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
                  local.set $item
                  local.get $__for_idx
                  i64.extend_i32_s
                  i64.const 1
                  i64.add
                  local.tee 22
                  local.get 22
                  i32.wrap_i64
                  i64.extend_i32_s
                  i64.ne
                  if
                    i32.const -1
                    i32.const 37
                    i32.const 21
                    call $__rt_trap
                    unreachable
                  end
                  local.get 22
                  i32.wrap_i64
                  local.set $__for_idx
                  block (result i32)
                    local.get $item
                    local.set $__inl_j
                    local.get $__inl_j
                    local.set $__inl___match
                    local.get $__inl___match
                    i32.load
                    i32.const 5
                    i32.eq
                    if (result i32)
                      local.get $__inl___match
                      i32.load offset=8
                      local.set $__inl_s
                      i32.const 16
                      call $__rt_alloc
                      local.set 23
                      local.get 23
                      i32.const 1
                      i32.store
                      local.get 23
                      local.get $__inl_s
                      i32.store offset=8
                      local.get 23
                    else
                      i32.const 1024
                    end
                  end
                  local.set $__match.11
                  local.get $__match.11
                  i32.load
                  i32.const 1
                  i32.eq
                  if
                    local.get $__match.11
                    i32.load offset=8
                    local.set $s
                    local.get $loaded
                    local.get $s
                    call $__rt_list_push_4
                  else
                    block
                    end
                  end
                  br 0
                end
              end
            end
            local.get $loaded
            global.set $notes
          end
        else
          block
          end
        end
      else
        block
        end
      end
    else
      block
      end
    end
  )
  (func $draw_chart (;77;) (type 14)
    (local $i i32) (local $__for_list i32) (local $__for_idx i32) (local $n i32) (local $h i32) (local $bar_h i32) (local $x i32) (local i32) (local i32) (local i64) (local i64) (local i64) (local i64) (local i64) (local i64)
    global.get $canvas_ctx
    i32.const 0
    i32.eq
    if
      return
    end
    global.get $canvas_ctx
    i32.const 320
    i32.const 120
    call $canvas_clear
    global.get $canvas_ctx
    i32.const 2580
    call $canvas_fill_style
    global.get $canvas_ctx
    i32.const 0
    i32.const 0
    i32.const 320
    i32.const 120
    call $canvas_fill_rect
    i32.const 0
    local.set $i
    block
      global.get $notes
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
            i32.const 0
            i32.const 61
            i32.const 5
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
            i32.const 61
            i32.const 5
            call $__rt_trap
            unreachable
          end
          local.get 9
          i32.wrap_i64
          local.set $__for_idx
          local.get $n
          i32.load
          i64.extend_i32_s
          i64.const 3
          i64.mul
          local.tee 10
          local.get 10
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 62
            i32.const 17
            call $__rt_trap
            unreachable
          end
          local.get 10
          i32.wrap_i64
          local.set $h
          local.get $h
          i32.const 90
          i32.gt_s
          if (result i32)
            i32.const 90
          else
            block (result i32)
              local.get $h
            end
          end
          local.set $bar_h
          i64.const 16
          local.get $i
          i64.extend_i32_s
          i64.const 44
          i64.mul
          local.tee 11
          local.get 11
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 64
            i32.const 22
            call $__rt_trap
            unreachable
          end
          local.get 11
          i32.wrap_i64
          i64.extend_i32_s
          i64.add
          local.tee 12
          local.get 12
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 64
            i32.const 17
            call $__rt_trap
            unreachable
          end
          local.get 12
          i32.wrap_i64
          local.set $x
          global.get $canvas_ctx
          i32.const 2592
          call $canvas_fill_style
          global.get $canvas_ctx
          local.get $x
          i64.const 105
          local.get $bar_h
          i64.extend_i32_s
          i64.sub
          local.tee 13
          local.get 13
          i32.wrap_i64
          i64.extend_i32_s
          i64.ne
          if
            i32.const -1
            i32.const 66
            i32.const 41
            call $__rt_trap
            unreachable
          end
          local.get 13
          i32.wrap_i64
          i32.const 30
          local.get $bar_h
          call $canvas_fill_rect
          local.get $i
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
            i32.const 67
            i32.const 13
            call $__rt_trap
            unreachable
          end
          local.get 14
          i32.wrap_i64
          local.set $i
          br 0
        end
      end
    end
    global.get $canvas_ctx
    i32.const 2604
    call $canvas_fill_style
    global.get $canvas_ctx
    i32.const 2616
    global.get $notes
    i32.load
    call $__rt_int_to_str
    call $__rt_str_concat.93
    i32.const 12
    i32.const 18
    return_call $canvas_fill_text
  )
  (func $add_note (;78;) (type 14)
    (local $clean i32)
    global.get $draft_text
    call $__rt_str_trim
    local.set $clean
    local.get $clean
    i32.load
    i32.const 0
    i32.eq
    if
      return
    end
    global.get $notes
    local.get $clean
    call $__rt_list_push_4
    i32.const 1052
    global.set $draft_text
    global.get $input_handle
    i32.const 0
    i32.ne
    if
      global.get $input_handle
      i32.const 1052
      call $dom_set_value
    end
    call $save_notes
    return_call $render_app
  )
  (func $nav_to (;79;) (type 4) (param $route i32)
    local.get $route
    global.set $current_route
    local.get $route
    call $router_set_hash
    return_call $render_app
  )
  (func $build_view (;80;) (type 11) (result i32)
    (local $nav i32) (local $rows i32) (local $__for_list i32) (local $__for_idx i32) (local $n i32) (local $content i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i32) (local i64) (local i32) (local i32) (local i32) (local i32) (local i32)
    i32.const 2628
    i32.const 2636
    i32.const 12
    call $__rt_alloc
    local.set 6
    i32.const 16
    call $__rt_alloc
    local.set 7
    local.get 6
    i32.const 2
    i32.store
    local.get 6
    i32.const 4
    i32.store offset=4
    local.get 6
    local.get 7
    i32.store offset=8
    local.get 7
    i32.const 2644
    i32.const 2652
    i32.const 8
    call $__rt_alloc
    local.set 8
    local.get 8
    i32.const 0
    i32.store
    local.get 8
    call $ui_btn
    i32.store
    local.get 7
    i32.const 2644
    i32.const 2664
    i32.const 8
    call $__rt_alloc
    local.set 9
    local.get 9
    i32.const 1
    i32.store
    local.get 9
    call $ui_btn
    i32.store offset=4
    local.get 6
    call $ui_el
    local.set $nav
    global.get $current_route
    i32.const 2676
    call $__rt_str_eq
    if (result i32)
      i32.const 2688
      i32.const 2700
      i32.const 12
      call $__rt_alloc
      local.set 10
      i32.const 16
      call $__rt_alloc
      local.set 11
      local.get 10
      i32.const 1
      i32.store
      local.get 10
      i32.const 4
      i32.store offset=4
      local.get 10
      local.get 11
      i32.store offset=8
      local.get 11
      i32.const 2712
      i32.const 2720
      i32.const 2728
      global.get $notes
      i32.load
      call $__rt_int_to_str
      call $__rt_str_concat.93
      i32.const 2788
      call $__rt_str_concat.93
      call $ui_leaf
      i32.store
      local.get 10
      call $ui_el
    else
      block (result i32)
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
        local.set $rows
        block
          global.get $notes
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
                i32.const 0
                i32.const 105
                i32.const 9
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
              local.set $n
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
                i32.const 105
                i32.const 9
                call $__rt_trap
                unreachable
              end
              local.get 16
              i32.wrap_i64
              local.set $__for_idx
              local.get $rows
              i32.const 2800
              i32.const 2808
              local.get $n
              call $ui_leaf
              call $__rt_list_push_4
              br 0
            end
          end
        end
        i32.const 2688
        i32.const 2700
        i32.const 12
        call $__rt_alloc
        local.set 17
        i32.const 16
        call $__rt_alloc
        local.set 18
        local.get 17
        i32.const 2
        i32.store
        local.get 17
        i32.const 4
        i32.store offset=4
        local.get 17
        local.get 18
        i32.store offset=8
        local.get 18
        i32.const 2824
        i32.const 2836
        i32.const 8
        call $__rt_alloc
        local.set 19
        local.get 19
        i32.const 2
        i32.store
        local.get 19
        call $ui_btn
        i32.store
        local.get 18
        i32.const 2852
        i32.const 2860
        local.get $rows
        call $ui_el
        i32.store offset=4
        local.get 17
        call $ui_el
      end
    end
    local.set $content
    i32.const 2876
    i32.const 2884
    i32.const 12
    call $__rt_alloc
    local.set 20
    i32.const 16
    call $__rt_alloc
    local.set 21
    local.get 20
    i32.const 3
    i32.store
    local.get 20
    i32.const 4
    i32.store offset=4
    local.get 20
    local.get 21
    i32.store offset=8
    local.get 21
    i32.const 1256
    i32.const 2900
    i32.const 2912
    global.get $current_route
    call $__rt_str_concat.93
    i32.const 2928
    call $__rt_str_concat.93
    call $ui_leaf
    i32.store
    local.get 21
    local.get $nav
    i32.store offset=4
    local.get 21
    local.get $content
    i32.store offset=8
    local.get 20
    return_call $ui_el
  )
  (func $render_app (;81;) (type 14)
    (local $next i32) (local i32)
    call $build_view
    local.set $next
    i32.const 16
    call $__rt_alloc
    local.set 1
    local.get 1
    i32.const 1
    i32.store
    local.get 1
    global.get $root_handle
    global.get $mounted
    local.get $next
    call $ui_render
    i32.store offset=8
    local.get 1
    global.set $mounted
    global.get $current_route
    i32.const 2676
    call $__rt_str_eq
    if
      return_call $draw_chart
    end
  )
  (func $init (;82;) (type 14)
    (local $initial_hash i32) (local i32) (local i32)
    i32.const 2936
    call $dom_query
    global.set $root_handle
    i32.const 2952
    call $dom_query
    global.set $input_handle
    i32.const 2968
    call $canvas_get
    global.set $canvas_ctx
    call $router_get_hash
    local.set $initial_hash
    local.get $initial_hash
    i32.const 2988
    call $__rt_str_starts_with
    if
      local.get $initial_hash
      global.set $current_route
    end
    call $load_notes
    global.get $input_handle
    i32.const 0
    i32.ne
    if
      global.get $input_handle
      i32.const 8
      call $__rt_alloc
      local.set 1
      local.get 1
      i32.const 3
      i32.store
      local.get 1
      call $dom_set_input_fn
    end
    i32.const 8
    call $__rt_alloc
    local.set 2
    local.get 2
    i32.const 4
    i32.store
    local.get 2
    call $router_on_change
    return_call $render_app
  )
  (func $__rt_eq_LS0 (;83;) (type 1) (param $a i32) (param $b i32) (result i32)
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
            i32.const 0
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
            i32.const 0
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
  (func $__rt_str_concat (;84;) (type 0) (param $parts i32) (result i32)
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
            i32.const 0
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
            i32.const 0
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
  (func $__rt_i64_to_str (;85;) (type 15) (param $n i64) (result i32)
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
        i32.const 1456
        local.get $low
        i32.load
        i32.const 9
        call $__rt_str_slice
        call $__rt_str_concat.93
        local.get $low
        call $__rt_str_concat.93
      end
    end
  )
  (func $__rt_lambda_158 (;86;) (type 4) (param $__env i32)
    i32.const 1040
    return_call $nav_to
  )
  (func $__rt_lambda_159 (;87;) (type 4) (param $__env i32)
    i32.const 2676
    return_call $nav_to
  )
  (func $__rt_lambda_160 (;88;) (type 4) (param $__env i32)
    return_call $add_note
  )
  (func $__rt_lambda_161 (;89;) (type 2) (param $__env i32) (param $val i32)
    block
      local.get $val
      global.set $draft_text
    end
  )
  (func $__rt_lambda_162 (;90;) (type 2) (param $__env i32) (param $h i32)
    block
      local.get $h
      i32.const 2988
      call $__rt_str_starts_with
      if
        local.get $h
        global.set $current_route
        return_call $render_app
      end
    end
  )
  (func $__rt_alloc (;91;) (type 0) (param i32) (result i32)
    (local i32) (local i32)
    local.get 0
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.set 0
    global.get $g13
    local.get 0
    i32.add
    global.set $g13
    block
      loop
        global.get $g10
        global.get $g9
        i32.sub
        local.get 0
        i32.ge_u
        if
          global.get $g9
          local.tee 1
          local.get 0
          i32.add
          global.set $g9
          br 2
        end
        local.get 0
        i32.const 1024
        i32.gt_u
        if
          global.get $g12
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
          global.get $g9
          global.get $g10
          i32.lt_u
          if
            global.get $g9
            global.get $g10
            global.get $g9
            i32.sub
            i32.store align=1
            global.get $g9
            i32.const 0
            i32.store offset=4 align=1
          end
          global.get $g11
          local.tee 2
          if
            local.get 2
            i32.load offset=8 align=1
            global.set $g11
          else
            global.get $g12
            local.tee 2
            if
              local.get 2
              i32.load offset=8 align=1
              global.set $g12
            end
          end
          local.get 2
          global.set $g9
          local.get 2
          if
            local.get 2
            local.get 2
            i32.load align=1
            i32.add
            global.set $g10
            br 2
          end
          i32.const 0
          global.set $g10
        end
        global.get $g7
        local.tee 1
        local.get 0
        i32.add
        local.tee 2
        local.get 1
        i32.lt_u
        if
          unreachable
        end
        local.get 2
        call $__rt_mem_ensure
        local.get 2
        global.set $g7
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
    local.get 1
  )
  (func $__rt_memcpy (;92;) (type 3) (param i32) (param i32) (param i32)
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
  (func $__rt_str_concat.93 (;93;) (type 1) (param i32) (param i32) (result i32)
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
  (func $__rt_str_eq (;94;) (type 1) (param i32) (param i32) (result i32)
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
  (func $__rt_str_slice (;95;) (type 12) (param i32) (param i32) (param i32) (result i32)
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
  (func $__rt_str_starts_with (;96;) (type 1) (param i32) (param i32) (result i32)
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
  (func $__rt_str_trim (;97;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i32)
    i32.const 0
    local.set 1
    local.get 0
    i32.load
    local.set 2
    block
      loop
        local.get 1
        local.get 2
        i32.ge_s
        br_if 1
        local.get 0
        local.get 1
        i32.add
        i32.load8_u offset=4
        local.set 3
        local.get 3
        i32.const 32
        i32.eq
        local.get 3
        i32.const 9
        i32.eq
        i32.or
        local.get 3
        i32.const 10
        i32.eq
        i32.or
        local.get 3
        i32.const 13
        i32.eq
        i32.or
        i32.eqz
        br_if 1
        local.get 1
        i32.const 1
        i32.add
        local.set 1
        br 0
      end
    end
    block
      loop
        local.get 2
        local.get 1
        i32.le_s
        br_if 1
        local.get 0
        local.get 2
        i32.const 1
        i32.sub
        i32.add
        i32.load8_u offset=4
        local.set 3
        local.get 3
        i32.const 32
        i32.eq
        local.get 3
        i32.const 9
        i32.eq
        i32.or
        local.get 3
        i32.const 10
        i32.eq
        i32.or
        local.get 3
        i32.const 13
        i32.eq
        i32.or
        i32.eqz
        br_if 1
        local.get 2
        i32.const 1
        i32.sub
        local.set 2
        br 0
      end
    end
    local.get 0
    local.get 1
    local.get 2
    call $__rt_str_slice
  )
  (func $__rt_str_to_int (;98;) (type 0) (param i32) (result i32)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.load
    local.set 1
    local.get 1
    i32.eqz
    if
      i32.const 1024
      return
    end
    local.get 0
    i32.load8_u offset=4
    local.set 5
    local.get 5
    i32.const 45
    i32.eq
    if
      i32.const 1
      local.set 3
      i32.const 1
      local.set 2
    else
      local.get 5
      i32.const 43
      i32.eq
      if
        i32.const 1
        local.set 2
      end
    end
    local.get 2
    local.get 1
    i32.ge_s
    if
      i32.const 1024
      return
    end
    block
      loop
        local.get 2
        local.get 1
        i32.ge_s
        br_if 1
        local.get 0
        local.get 2
        i32.add
        i32.load8_u offset=4
        local.set 5
        local.get 5
        i32.const 48
        i32.lt_s
        local.get 5
        i32.const 57
        i32.gt_s
        i32.or
        if
          i32.const 1024
          return
        end
        local.get 4
        i32.const 214748364
        i32.gt_u
        local.get 4
        i32.const 214748364
        i32.eq
        local.get 5
        i32.const 48
        i32.sub
        i32.const 7
        local.get 3
        i32.add
        i32.gt_u
        i32.and
        i32.or
        if
          i32.const 1024
          return
        end
        local.get 4
        i32.const 10
        i32.mul
        local.get 5
        i32.const 48
        i32.sub
        i32.add
        local.set 4
        local.get 2
        i32.const 1
        i32.add
        local.set 2
        br 0
      end
    end
    local.get 3
    if
      i32.const 0
      local.get 4
      i32.sub
      local.set 4
    end
    i32.const 16
    call $__rt_alloc
    local.set 6
    local.get 6
    i32.const 1
    i32.store
    local.get 6
    local.get 4
    i32.store offset=8
    local.get 6
  )
  (func $__rt_char_to_str (;99;) (type 0) (param i32) (result i32)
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
  (func $__rt_int_to_str (;100;) (type 0) (param i32) (result i32)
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
  (func $__rt_list_push_4 (;101;) (type 2) (param i32) (param i32)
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
  (func $__rt_cmd_flush (;102;) (type 14)
    global.get $g8
    i32.const 0
    i32.gt_s
    if
      i32.const 16
      global.get $g8
      call $dom_flush
      i32.const 0
      global.set $g8
    end
  )
  (func $__rt_invoke_void (;103;) (type 4) (param i32)
    local.get 0
    local.get 0
    i32.load
    call_indirect (type 4)
  )
  (func $__rt_invoke_i32 (;104;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $__rt_invoke_str (;105;) (type 2) (param i32) (param i32)
    local.get 0
    local.get 1
    local.get 0
    i32.load
    call_indirect (type 2)
  )
  (func $__rt_alloc_str (;106;) (type 0) (param i32) (result i32)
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
  (func $__rt_mem_ensure (;107;) (type 4) (param i32)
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
        unreachable
      end
    end
  )
  (func $__rt_gc_due (;108;) (type 11) (result i32)
    global.get $g13
    global.get $g14
    i32.gt_u
  )
  (func $__rt_gc_begin (;109;) (type 14)
    (local i32) (local i32) (local i32) (local i32)
    global.get $g9
    global.get $g10
    i32.lt_u
    if
      global.get $g9
      global.get $g10
      global.get $g9
      i32.sub
      i32.store align=1
      global.get $g9
      i32.const 0
      i32.store offset=4 align=1
    end
    i32.const 0
    global.set $g9
    i32.const 0
    global.set $g10
    global.get $g7
    local.tee 0
    global.set $g15
    local.get 0
    global.get $g7
    i32.const 3000
    i32.sub
    i32.const 6
    i32.shr_u
    i32.add
    i32.const 15
    i32.add
    i32.const -8
    i32.and
    local.tee 2
    global.set $g16
    local.get 2
    call $__rt_mem_ensure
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
    i32.const 3000
    local.set 0
    block
      loop
        local.get 0
        global.get $g7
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
          i32.const 3000
          i32.sub
          i32.const 3
          i32.shr_u
          local.set 2
          global.get $g15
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
    global.get $g16
    local.get 1
    i32.const 2
    i32.shl
    i32.add
    call $__rt_mem_ensure
    global.get $mounted
    call $__rt_gc_mark
    global.get $current_route
    call $__rt_gc_mark
    global.get $draft_text
    call $__rt_gc_mark
    global.get $notes
    call $__rt_gc_mark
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
        i32.const 2997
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
  (func $__rt_gc_mark (;110;) (type 4) (param i32)
    (local i32) (local i32) (local i32) (local i32)
    local.get 0
    i32.const 7
    i32.and
    if
      return
    end
    local.get 0
    i32.const 3008
    i32.lt_u
    if
      return
    end
    local.get 0
    global.get $g7
    i32.gt_u
    if
      return
    end
    local.get 0
    i32.const 8
    i32.sub
    local.tee 0
    i32.const 3000
    i32.sub
    i32.const 3
    i32.shr_u
    local.set 1
    global.get $g15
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
    global.get $g16
    local.get 0
    i32.store align=1
    global.get $g16
    i32.const 4
    i32.add
    global.set $g16
  )
  (func $__rt_gc_end (;111;) (type 14)
    (local i32) (local i32) (local i32) (local i32) (local i32) (local i32)
    global.get $g15
    global.get $g7
    i32.const 3000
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
        global.get $g16
        local.get 0
        i32.eq
        br_if 1
        global.get $g16
        i32.const 4
        i32.sub
        local.tee 1
        global.set $g16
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
    global.set $g11
    i32.const 0
    global.set $g12
    i32.const 3000
    local.set 1
    block
      loop
        local.get 1
        global.get $g7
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
              global.get $g12
              i32.store offset=8 align=1
              local.get 3
              global.set $g12
            else
              local.get 2
              i32.const 16
              i32.ge_u
              if
                local.get 3
                global.get $g11
                i32.store offset=8 align=1
                local.get 3
                global.set $g11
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
      global.set $g7
    end
    i32.const 0
    global.set $g13
    local.get 4
    local.get 4
    i32.const 1073741824
    i32.lt_u
    i32.shl
    local.set 4
    local.get 4
    i32.const 4194304
    local.get 4
    i32.const 4194304
    i32.gt_u
    select
    global.set $g14
  )
  (data (i32.const 1024) "\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\07\00\00\00#/notes\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\06\00\00\00button\00\00\04\00\00\00type\04\00\00\00text\0b\00\00\00placeholder\00\05\00\00\00input\00\00\00\04\00\00\00form\01\00\00\00a\00\00\00\04\00\00\00href\05\00\00\00click\00\00\00\08\00\00\00checkbox\07\00\00\00checked\00\06\00\00\00change\00\00\04\00\00\00true\05\00\00\00focus\00\00\00\04\00\00\00blur\06\00\00\00scroll\00\00\07\00\00\00keydown\00\01\00\00\00\0a\00\00\00\02\00\00\00h2\00\00\0c\00\00\00dialog-title\02\00\00\00id\00\00\06\00\00\00-title\00\00\0f\00\00\00aria-labelledby\00\06\00\00\00dialog\00\00\06\00\00\00cancel\00\00\05\00\00\00close\00\00\00\05\00\00\00class\00\00\00\06\00\00\00select\00\00\01\00\00\00\22\00\00\00\02\00\00\00\5c\22\00\00\02\00\00\00\5c\5c\00\00\02\00\00\00\5cn\00\00\02\00\00\00\5ct\00\00\02\00\00\00\5cr\00\00\04\00\00\00\5cu00\04\00\00\00null\05\00\00\00false\00\00\00\09\00\00\00000000000\00\00\00\01\00\00\00[\00\00\00\01\00\00\00,\00\00\00\01\00\00\00]\00\00\00\01\00\00\00{\00\00\00\01\00\00\00:\00\00\00\01\00\00\00}\00\00\00\13\00\00\00escape sin terminar\00\22\00\00\00escape \5cu inv\c3\a1lido en cadena JSON\00\00!\00\00\00escape desconocido en cadena JSON\00\00\00\16\00\00\00cadena JSON sin cerrar\00\00\16\00\00\00n\c3\bamero JSON inv\c3\a1lido\00\00&\00\00\00un n\c3\bamero JSON no puede empezar por 0\00\00#\00\00\00faltan decimales en un n\c3\bamero JSON\00%\00\00\00falta el exponente en un n\c3\bamero JSON\00\00\00\15\00\00\00entero fuera de rango\00\00\00\16\00\00\00fin inesperado de JSON\00\00\15\00\00\00token JSON inesperado\00\00\00#\00\00\00se esperaba ',' o ']' en array JSON\00\15\00\00\00array JSON sin cerrar\00\00\00'\00\00\00se esperaba clave string en objeto JSON\00\1f\00\00\00se esperaba ':' tras clave JSON\00$\00\00\00se esperaba ',' o '}' en objeto JSON\16\00\00\00objeto JSON sin cerrar\00\00\19\00\00\00contenido extra tras JSON\00\00\00\01\00\00\00.\00\00\00\17\00\00\00: se esperaba un entero\00\18\00\00\00: se esperaba un n\c3\bamero\1a\00\00\00: se esperaba true o false\00\00\16\00\00\00: se esperaba un texto\00\00\01\00\00\00?\00\00\00\01\00\00\00#\00\00\00\01\00\00\00=\00\00\00\01\00\00\00&\00\00\00\01\00\00\00/\00\00\00\01\00\00\00*\00\00\00\08\00\00\00?volver=\06\00\00\00volver\00\00\02\00\00\00//\00\00\04\00\00\00POST#\00\00\00{\22Content-Type\22:\22application/json\22}\00;\00\00\00{\22Content-Type\22:\22application/json\22,\22Authorization\22:\22Bearer \00\02\00\00\00\22}\00\00\02\00\00\00\0a\0a\00\00\02\00\00\00: \00\00\05\00\00\00notes\00\00\00\0f\00\00\00rt_studio_notes\00\17\00\00\00Aprender rt+ standalone\00!\00\00\00Renderizar UI declarativa en WASM\00\00\00\07\00\00\00#0f172a\00\07\00\00\00#38bdf8\00\07\00\00\00#e2e8f0\00\07\00\00\00Notas: \00\03\00\00\00nav\00\04\00\00\00tabs\03\00\00\00tab\00\05\00\00\00Notas\00\00\00\08\00\00\00Gr\c3\a1fica\07\00\00\00#/chart\00\07\00\00\00section\00\05\00\00\00panel\00\00\00\01\00\00\00p\00\00\00\04\00\00\00hint7\00\00\00Gr\c3\a1fica 2D renderizada en <canvas> desde WebAssembly (\00\07\00\00\00 notas)\00\02\00\00\00li\00\00\09\00\00\00note-item\00\00\00\07\00\00\00primary\00\0c\00\00\00Agregar nota\02\00\00\00ul\00\00\09\00\00\00note-list\00\00\00\03\00\00\00div\00\0a\00\00\00studio-app\00\00\07\00\00\00heading\00\0c\00\00\00rt+ Studio (\01\00\00\00)\00\00\00\09\00\00\00#app-root\00\00\00\0b\00\00\00#note-input\00\0d\00\00\00#chart-canvas\00\00\00\02\00\00\00#/\00\00")
)
