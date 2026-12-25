(line_comment) @annotation

(function_declaration
  ["pub" "export"]? @context
  "fn" @context
  name: (_) @name
  body: (block . "{" @open "}" @close .)) @item

(struct_declaration
  "pub"? @context
  "json"? @context
  "struct" @context
  name: (_) @name) @item

(field_declaration name: (_) @name) @item

(enum_declaration
  "pub"? @context
  "json"? @context
  "enum" @context
  name: (_) @name) @item

(variant_declaration name: (_) @name) @item

(global_declaration
  "pub"? @context
  ["const" "mut"] @context
  name: (_) @name) @item

(host_import_declaration
  "pub"? @context
  "import" @context
  name: (_) @name) @item

(test_declaration
  "test" @context
  name: (_) @name) @item
