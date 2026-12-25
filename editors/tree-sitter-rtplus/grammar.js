/**
 * Gramática Tree-sitter de RT+. Sigue a src/lexer.rs y src/parser.rs, pero acepta algo más:
 * solo da estructura al editor, los errores los explica `rtplus lsp`.
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

// Las mismas prioridades que `infix_bp` en src/parser.rs.
const PREC = {
  statement: -1,
  lambda: 0,
  pipe: 1,
  or: 3,
  and: 5,
  compare: 7,
  bitOr: 9,
  bitXor: 11,
  bitAnd: 13,
  shift: 15,
  add: 17,
  multiply: 19,
  cast: 21,
  unary: 22,
  postfix: 23,
};

const list1 = (rule, sep) => seq(rule, repeat(seq(sep, rule)));
const commaList1 = (rule) => seq(list1(rule, ','), optional(','));
const commaList = (rule) => optional(commaList1(rule));

module.exports = grammar({
  name: 'rtplus',

  // Los reconoce src/scanner.c, porque dependen de los saltos de línea o de lo que viene detrás.
  externals: ($) => [
    $.block_comment,
    $._string_content,
    // `(`, `[` y `-` solo continúan una expresión si están en la misma línea.
    $._call_open,
    $._index_open,
    $._infix_minus,
    // `{` seguida de `campo:` o de `..`.
    $._struct_open,
    // Marca vacía: tras `return` hay un valor en la misma línea.
    $._return_value,
    $._error_sentinel,
  ],

  extras: ($) => [/\s/, $.line_comment, $.block_comment],

  word: ($) => $.identifier,

  supertypes: ($) => [$._expression, $._type, $._declaration],

  conflicts: ($) => [
    // `a.b` puede ser un campo o el tipo `modulo.Tipo`; `a {}`, un struct vacío o `a` y un bloque.
    [$._expression, $._type_name],
    [$._expression, $.qualified_type],
    // `a < b` o `a<b>(...)`.
    [$._expression, $._type_name, $.generic_function],
    // En `x as modulo.Tipo` el punto es del tipo.
    [$._type_name, $.qualified_type],
  ],

  rules: {
    source_file: ($) => seq(optional($.module_declaration), repeat($._declaration)),

    module_declaration: ($) => seq('module', field('name', $.identifier), optional(';')),

    _declaration: ($) =>
      choice(
        $.import_declaration,
        $.host_import_declaration,
        $.export_declaration,
        $.struct_declaration,
        $.enum_declaration,
        $.global_declaration,
        $.function_declaration,
        $.test_declaration,
      ),

    import_declaration: ($) =>
      seq(
        'import',
        field('path', $.string),
        optional(seq('as', field('alias', $.identifier))),
        optional(';'),
      ),

    // import "env"."log"(texto: str) -> int as registrar
    host_import_declaration: ($) =>
      seq(
        optional('pub'),
        'import',
        field('module', choice($.identifier, $.string)),
        '.',
        field('name', choice($.identifier, $.string)),
        field('parameters', $.parameters),
        optional(seq('->', field('return_type', $._type))),
        optional(seq('as', field('alias', $.identifier))),
        optional(';'),
      ),

    export_declaration: ($) =>
      seq(
        'export',
        field('name', $.identifier),
        optional(seq('as', field('alias', $.string))),
        optional(';'),
      ),

    struct_declaration: ($) =>
      seq(
        optional('pub'),
        optional('json'),
        'struct',
        field('name', alias($.identifier, $.type_identifier)),
        optional(field('type_parameters', $.type_parameters)),
        field('body', $.field_declaration_list),
      ),

    field_declaration_list: ($) => seq('{', repeat($.field_declaration), '}'),

    field_declaration: ($) =>
      seq(
        field('name', alias($.identifier, $.field_identifier)),
        ':',
        field('type', $._type),
        optional(seq('as', field('json_name', $.string))),
        optional(','),
      ),

    enum_declaration: ($) =>
      seq(
        optional('pub'),
        optional('json'),
        'enum',
        field('name', alias($.identifier, $.type_identifier)),
        optional(field('type_parameters', $.type_parameters)),
        field('body', $.variant_declaration_list),
      ),

    variant_declaration_list: ($) => seq('{', repeat($.variant_declaration), '}'),

    variant_declaration: ($) =>
      seq(
        field('name', alias($.identifier, $.variant_identifier)),
        optional(seq('(', commaList($._type), ')')),
        optional(seq('as', field('json_name', $.string))),
        optional(','),
      ),

    global_declaration: ($) =>
      seq(
        optional('pub'),
        choice('const', 'mut'),
        field('name', $.identifier),
        ':',
        field('type', $._type),
        '=',
        field('value', $._expression),
        optional(';'),
      ),

    function_declaration: ($) =>
      seq(
        optional(choice('pub', 'export')),
        'fn',
        field('name', $.identifier),
        optional(field('type_parameters', $.type_parameters)),
        field('parameters', $.parameters),
        optional(seq('->', field('return_type', $._type))),
        field('body', $.block),
      ),

    test_declaration: ($) => seq('test', field('name', $.string), field('body', $.block)),

    type_parameters: ($) => seq('<', commaList(alias($.identifier, $.type_identifier)), '>'),

    parameters: ($) => seq('(', commaList($.parameter), ')'),

    parameter: ($) => seq(field('name', $.identifier), ':', field('type', $._type)),

    // Tipos

    _type: ($) =>
      choice(
        $.primitive_type,
        $._type_name,
        $.generic_type,
        $.list_type,
        $.tuple_type,
        $.function_type,
      ),

    // Estos no llevan argumentos: en `x as int < y` el `<` compara.
    primitive_type: (_) =>
      choice('int', 'i32', 'i64', 'float', 'f32', 'f64', 'bool', 'str', 'void'),

    _type_name: ($) => choice(alias($.identifier, $.type_identifier), $.qualified_type),

    qualified_type: ($) =>
      prec.dynamic(
        1,
        seq(
          field('module', $.identifier),
          '.',
          field('name', alias($.identifier, $.type_identifier)),
        ),
      ),

    generic_type: ($) =>
      prec(1, seq(field('name', $._type_name), field('type_arguments', $.type_arguments))),

    type_arguments: ($) => seq('<', commaList1($._type), '>'),

    list_type: ($) => seq('[', $._type, ']'),

    tuple_type: ($) => seq('(', commaList($._type), ')'),

    function_type: ($) =>
      prec.right(
        seq('fn', '(', commaList($._type), ')', optional(seq('->', field('return_type', $._type)))),
      ),

    // Instrucciones

    block: ($) => seq('{', repeat(seq($._statement, optional(';'))), '}'),

    _statement: ($) =>
      choice(
        $.let_statement,
        $.assignment_statement,
        $.while_statement,
        $.for_statement,
        $.return_statement,
        $.break_statement,
        $.continue_statement,
        $.expression_statement,
      ),

    expression_statement: ($) => prec(PREC.statement, $._expression),

    let_statement: ($) =>
      prec(
        PREC.statement,
        seq(
          'let',
          choice(
            seq(
              optional('mut'),
              field('name', $.identifier),
              optional(seq(':', field('type', $._type))),
            ),
            field('name', $.tuple_pattern),
          ),
          '=',
          field('value', $._expression),
        ),
      ),

    tuple_pattern: ($) => seq('(', commaList(choice($.identifier, $.wildcard)), ')'),

    assignment_statement: ($) =>
      prec(
        PREC.statement,
        seq(
          field('name', $.identifier),
          field('operator', choice('=', '+=', '-=', '*=', '/=', '%=')),
          field('value', $._expression),
        ),
      ),

    while_statement: ($) =>
      seq('while', field('condition', $._expression), field('body', $.block)),

    for_statement: ($) =>
      seq(
        'for',
        field('name', $.identifier),
        'in',
        field('value', choice($._expression, $.range)),
        field('body', $.block),
      ),

    // `a..b` solo existe en `for`.
    range: ($) => seq(field('start', $._expression), '..', field('end', $._expression)),

    return_statement: ($) =>
      prec(PREC.statement, seq('return', optional(seq($._return_value, $._expression)))),

    break_statement: (_) => 'break',

    continue_statement: (_) => 'continue',

    // Expresiones

    _expression: ($) =>
      choice(
        $.identifier,
        $.integer,
        $.float,
        $.boolean,
        $.string,
        $.wildcard,
        $.list,
        $.tuple,
        $.parenthesized_expression,
        $.unary_expression,
        $.binary_expression,
        $.cast_expression,
        $.call_expression,
        $.index_expression,
        $.field_expression,
        $.scoped_variant,
        $.struct_expression,
        $.lambda,
        $.if_expression,
        $.match_expression,
        $.assert_expression,
        $.panic_expression,
        $.block,
      ),

    parenthesized_expression: ($) => seq('(', $._expression, ')'),

    tuple: ($) => seq('(', $._expression, ',', commaList($._expression), ')'),

    list: ($) => seq('[', commaList($._expression), ']'),

    unary_expression: ($) =>
      prec(PREC.unary, seq(field('operator', choice('-', 'not')), field('operand', $._expression))),

    binary_expression: ($) =>
      choice(
        ...[
          [PREC.pipe, '|>'],
          [PREC.or, 'or'],
          [PREC.and, 'and'],
          [PREC.compare, choice('==', '!=', '<', '<=', '>', '>=')],
          [PREC.bitOr, '|'],
          [PREC.bitXor, '^'],
          [PREC.bitAnd, '&'],
          [PREC.shift, choice('<<', '>>')],
          [PREC.add, choice('+', alias($._infix_minus, '-'))],
          [PREC.multiply, choice('*', '/', '%')],
        ].map(([level, operator]) =>
          prec.left(
            level,
            seq(
              field('left', $._expression),
              field('operator', operator),
              field('right', $._expression),
            ),
          ),
        ),
      ),

    cast_expression: ($) =>
      prec.left(PREC.cast, seq(field('value', $._expression), 'as', field('type', $._type))),

    call_expression: ($) =>
      prec(
        PREC.postfix,
        seq(
          field('function', choice($._expression, $.generic_function)),
          field('arguments', $.arguments),
        ),
      ),

    generic_function: ($) =>
      prec.dynamic(
        1,
        seq(field('name', $.identifier), field('type_arguments', $.type_arguments)),
      ),

    arguments: ($) => seq(alias($._call_open, '('), commaList($._expression), ')'),

    index_expression: ($) =>
      prec(
        PREC.postfix,
        seq(
          field('value', $._expression),
          alias($._index_open, '['),
          field('index', $._expression),
          ']',
        ),
      ),

    field_expression: ($) =>
      prec(
        PREC.postfix,
        seq(
          field('value', $._expression),
          '.',
          field('field', choice(alias($.identifier, $.field_identifier), $.tuple_index)),
        ),
      ),

    // En `x.1.0` cada número es un índice, no el decimal `1.0`.
    tuple_index: (_) => /[0-9]+/,

    // Tipo::Variante, modulo.Tipo::Variante, Tipo<int>::Variante
    scoped_variant: ($) =>
      seq(
        field('type', choice($._type_name, $.generic_type)),
        '::',
        field('name', alias($.identifier, $.variant_identifier)),
      ),

    struct_expression: ($) =>
      prec.dynamic(
        1,
        seq(
          field('type', choice($._type_name, $.generic_type)),
          field('body', $.field_initializer_list),
        ),
      ),

    field_initializer_list: ($) =>
      choice(
        seq('{', '}'),
        seq(
          alias($._struct_open, '{'),
          choice(
            seq($.spread, optional(','), commaList($.field_initializer)),
            commaList1($.field_initializer),
          ),
          '}',
        ),
      ),

    spread: ($) => seq('..', $._expression),

    field_initializer: ($) =>
      seq(
        field('name', alias($.identifier, $.field_identifier)),
        ':',
        field('value', $._expression),
      ),

    lambda: ($) =>
      prec.right(
        PREC.lambda,
        seq(
          field('parameters', $.lambda_parameters),
          optional(seq('->', field('return_type', $._type))),
          field('body', $._expression),
        ),
      ),

    lambda_parameters: ($) =>
      seq(
        '|',
        commaList(choice($.parameter, alias($.untyped_parameter, $.parameter))),
        '|',
      ),

    untyped_parameter: ($) => field('name', $.identifier),

    if_expression: ($) =>
      prec.right(
        seq(
          'if',
          field('condition', $._expression),
          field('consequence', $.block),
          optional(seq('else', field('alternative', choice($.block, $.if_expression)))),
        ),
      ),

    match_expression: ($) => seq('match', field('value', $._expression), field('body', $.match_block)),

    match_block: ($) => seq('{', repeat(seq($.match_arm, optional(','))), '}'),

    match_arm: ($) =>
      seq(
        field('pattern', $.match_pattern),
        optional(seq('if', field('guard', $._expression))),
        '=>',
        field(
          'value',
          choice($._expression, $.return_statement, $.break_statement, $.continue_statement),
        ),
      ),

    match_pattern: ($) =>
      list1(
        choice(
          $._literal_pattern,
          alias($.identifier, $.variant_identifier),
          $.scoped_variant,
          $.variant_pattern,
        ),
        '|',
      ),

    _literal_pattern: ($) =>
      choice($.wildcard, $.integer, $.negative_integer, $.boolean, $.string),

    negative_integer: ($) => seq('-', $.integer),

    variant_pattern: ($) =>
      seq(
        field('variant', choice(alias($.identifier, $.variant_identifier), $.scoped_variant)),
        '(',
        commaList(choice($._subpattern, $.or_pattern)),
        ')',
      ),

    // Dentro de los paréntesis, un nombre suelto da nombre al valor.
    _subpattern: ($) =>
      choice($._literal_pattern, $.identifier, $.scoped_variant, $.variant_pattern),

    or_pattern: ($) => seq($._subpattern, repeat1(seq('|', $._subpattern))),

    assert_expression: ($) =>
      seq('assert', '(', $._expression, ',', $._expression, optional(','), ')'),

    panic_expression: ($) => seq('panic', '(', $._expression, optional(','), ')'),

    // Piezas sueltas

    string: ($) =>
      seq(
        '"',
        repeat(
          choice(alias($._string_content, $.string_content), $.escape_sequence, $.interpolation),
        ),
        token.immediate('"'),
      ),

    escape_sequence: (_) => token.immediate(/\\(u\{[0-9a-fA-F]*\}|[^\n])/),

    interpolation: ($) => seq(token.immediate('${'), $._expression, '}'),

    integer: (_) => /(0[xX][0-9a-fA-F_]+|0[bB][01_]+|[0-9][0-9_]*)(i32|i64)?/,

    float: (_) => /[0-9][0-9_]*(\.[0-9][0-9_]*([eE][+-]?[0-9_]+)?|[eE][+-]?[0-9_]+)(f32|f64)?/,

    boolean: (_) => choice('true', 'false'),

    wildcard: (_) => '_',

    identifier: (_) => /[_\p{XID_Start}][_\p{XID_Continue}]*/,

    line_comment: (_) => token(seq('//', /[^\n]*/)),
  },
});
