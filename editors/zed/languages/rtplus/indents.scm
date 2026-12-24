(_ "{" "}" @end) @indent
(_ "[" "]" @end) @indent
(_ "(" ")" @end) @indent

; Una cadena de `|>`, o un valor, que sigue en la línea de abajo
[
  (let_statement)
  (assignment_statement)
  (global_declaration)
] @indent
