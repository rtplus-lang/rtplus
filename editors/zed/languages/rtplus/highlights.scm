; Si varios patrones coinciden con un nodo, Zed usa el último.

(identifier) @variable
(wildcard) @variable.special

; Tipos

(type_identifier) @type
(primitive_type) @type.builtin
((type_identifier) @type.builtin
  (#any-of? @type.builtin "Option" "Result" "never"))

; Datos

(field_identifier) @property
(tuple_index) @number
(variant_identifier) @variant

(parameter name: (identifier) @variable.parameter)

((identifier) @constant
  (#match? @constant "^[A-Z][A-Z0-9_]+$"))

; Funciones

(function_declaration name: (identifier) @function)
(host_import_declaration name: (identifier) @function)
(export_declaration name: (identifier) @function)
(generic_function name: (identifier) @function)

(call_expression function: (identifier) @function)
(call_expression
  function: (field_expression field: (field_identifier) @function))

; `x |> f`, sin paréntesis
(binary_expression
  operator: "|>"
  right: (identifier) @function)
(binary_expression
  operator: "|>"
  right: (field_expression field: (field_identifier) @function))

; Variantes que se escriben sin su tipo

([(identifier) (variant_identifier)] @constant.builtin
  (#eq? @constant.builtin "None"))
((call_expression function: (identifier) @variant)
  (#any-of? @variant "Some" "Ok" "Err"))

; Literales

(string) @string
(escape_sequence) @string.escape
[(integer) (float)] @number
(boolean) @boolean

[(line_comment) (block_comment)] @comment

(interpolation
  "${" @punctuation.special
  "}" @punctuation.special) @embedded

; Palabras reservadas

[
  "and"
  "as"
  "assert"
  "const"
  "else"
  "enum"
  "export"
  "fn"
  "for"
  "if"
  "import"
  "in"
  "json"
  "let"
  "match"
  "module"
  "mut"
  "not"
  "or"
  "panic"
  "pub"
  "return"
  "struct"
  "test"
  "while"
  (break_statement)
  (continue_statement)
] @keyword

; Signos

[
  "|>"
  "->"
  "=>"
  "="
  "+="
  "-="
  "*="
  "/="
  "%="
  "=="
  "!="
  "<="
  ">="
  "<<"
  ">>"
  "+"
  "-"
  "*"
  "/"
  "%"
  "&"
  "^"
  ".."
] @operator

(binary_expression operator: ["<" ">" "|"] @operator)
(match_pattern "|" @operator)
(or_pattern "|" @operator)

["(" ")" "[" "]" "{" "}"] @punctuation.bracket
(type_arguments ["<" ">"] @punctuation.bracket)
(type_parameters ["<" ">"] @punctuation.bracket)
(lambda_parameters "|" @punctuation.bracket)

["," ";" ":" "." "::"] @punctuation.delimiter
