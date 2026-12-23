(module ;; counter
  (type (;0;) (func (param i32) (param i32)))
  (type (;1;) (func (param i32) (result i32)))
  (type (;2;) (func))
  (import "rt" "dom_set_text" (func $dom_set_text (;0;) (type 0) (param i32) (param i32)))
  (import "rt" "dom_set_int" (func $dom_set_int (;1;) (type 0) (param i32) (param i32)))
  (import "rt" "dom_on_click" (func $dom_on_click (;2;) (type 0) (param i32) (param i32)))
  (memory 1)
  (global $count (mut i32) (i32.const 0))
  (export "memory" (memory 0))
  (export "fib" (func $fib))
  (export "on_increment" (func $on_increment))
  (export "on_reset" (func $on_reset))
  (export "init" (func $init))
  (func $fib (;3;) (type 1) (param $n i32) (result i32)
    local.get $n
    i32.const 1
    i32.le_s
    if (result i32)
      local.get $n
    else
      block (result i32)
        local.get $n
        i32.const 1
        i32.sub
        call $fib
        local.get $n
        i32.const 2
        i32.sub
        call $fib
        i32.add
      end
    end
  )
  (func $render (;4;) (type 2)
    i32.const 1024
    global.get $count
    call $dom_set_int
    i32.const 1044
    global.get $count
    call $fib
    return_call $dom_set_int
  )
  (func $on_increment (;5;) (type 2)
    global.get $count
    i32.const 1
    i32.add
    global.set $count
    return_call $render
  )
  (func $on_reset (;6;) (type 2)
    i32.const 0
    global.set $count
    return_call $render
  )
  (func $init (;7;) (type 2)
    i32.const 1060
    i32.const 1072
    call $dom_set_text
    call $render
    i32.const 1116
    i32.const 1128
    call $dom_on_click
    i32.const 1144
    i32.const 1160
    return_call $dom_on_click
  )
  (data (i32.const 1024) "\0d\00\00\00counter-value\00\00\00\09\00\00\00fib-value\00\00\00\05\00\00\00title\00\00\00&\00\00\00rt+ \e2\80\94 WebAssembly nativo para la web\00\00\07\00\00\00btn-inc\00\0c\00\00\00on_increment\09\00\00\00btn-reset\00\00\00\08\00\00\00on_reset")
)
