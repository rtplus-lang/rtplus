// Lo que no se puede reconocer mirando un solo carácter. Ver `externals` en grammar.js.
#include "tree_sitter/parser.h"

enum TokenType {
  BLOCK_COMMENT,
  STRING_CONTENT,
  CALL_OPEN,
  INDEX_OPEN,
  INFIX_MINUS,
  STRUCT_OPEN,
  RETURN_VALUE,
  ERROR_SENTINEL,
};

void *tree_sitter_rtplus_external_scanner_create(void) { return NULL; }
void tree_sitter_rtplus_external_scanner_destroy(void *payload) { (void)payload; }
unsigned tree_sitter_rtplus_external_scanner_serialize(void *payload, char *buffer) {
  (void)payload;
  (void)buffer;
  return 0;
}
void tree_sitter_rtplus_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  (void)payload;
  (void)buffer;
  (void)length;
}

static bool is_space(int32_t c) { return c == ' ' || c == '\t' || c == '\r' || c == '\n'; }

// Fuera de ASCII basta con suponer que es una letra: aquí solo se mira si viene `campo:`.
static bool is_ident_start(int32_t c) {
  return c == '_' || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c >= 0x80;
}

static bool is_ident_continue(int32_t c) { return is_ident_start(c) || (c >= '0' && c <= '9'); }

// Texto de una cadena hasta `"`, `\`, `${` o el fin de la línea.
static bool scan_string_content(TSLexer *lexer) {
  bool found = false;
  lexer->result_symbol = STRING_CONTENT;
  while (!lexer->eof(lexer)) {
    int32_t c = lexer->lookahead;
    if (c == '"' || c == '\\' || c == '\n') break;
    lexer->mark_end(lexer);
    lexer->advance(lexer, false);
    if (c == '$' && lexer->lookahead == '{') return found;
    found = true;
  }
  lexer->mark_end(lexer);
  return found;
}

// Sigue tras `/*`. Los comentarios de bloque se pueden anidar.
static void skip_block_comment(TSLexer *lexer) {
  unsigned depth = 1;
  while (depth > 0 && !lexer->eof(lexer)) {
    int32_t c = lexer->lookahead;
    lexer->advance(lexer, false);
    if (c == '/' && lexer->lookahead == '*') {
      lexer->advance(lexer, false);
      depth++;
    } else if (c == '*' && lexer->lookahead == '/') {
      lexer->advance(lexer, false);
      depth--;
    }
  }
}

static void skip_blanks(TSLexer *lexer) {
  for (;;) {
    while (is_space(lexer->lookahead)) lexer->advance(lexer, false);
    if (lexer->lookahead != '/') return;
    lexer->advance(lexer, false);
    if (lexer->lookahead == '/') {
      while (!lexer->eof(lexer) && lexer->lookahead != '\n') lexer->advance(lexer, false);
    } else if (lexer->lookahead == '*') {
      lexer->advance(lexer, false);
      skip_block_comment(lexer);
    } else {
      return;
    }
  }
}

// Sigue tras `{`: ¿viene `campo:` o `..`, como en `Punto { x: 1 }` y `Punto { ..p }`?
static bool looks_like_fields(TSLexer *lexer) {
  skip_blanks(lexer);
  if (lexer->lookahead == '.') {
    lexer->advance(lexer, false);
    return lexer->lookahead == '.';
  }
  if (!is_ident_start(lexer->lookahead)) return false;
  while (is_ident_continue(lexer->lookahead)) lexer->advance(lexer, false);
  skip_blanks(lexer);
  if (lexer->lookahead != ':') return false;
  lexer->advance(lexer, false);
  return lexer->lookahead != ':';
}

static bool accept(TSLexer *lexer, enum TokenType type) {
  lexer->advance(lexer, false);
  lexer->mark_end(lexer);
  lexer->result_symbol = type;
  return true;
}

bool tree_sitter_rtplus_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid) {
  (void)payload;
  // Al recuperarse de un error, Tree-sitter da por válido todo.
  bool recovering = valid[ERROR_SENTINEL];

  if (valid[STRING_CONTENT] && !recovering) return scan_string_content(lexer);

  bool newline = false;
  while (is_space(lexer->lookahead)) {
    newline |= lexer->lookahead == '\n';
    lexer->advance(lexer, true);
  }
  if (lexer->eof(lexer)) return false;
  lexer->mark_end(lexer);

  if (lexer->lookahead == '/') {
    lexer->advance(lexer, false);
    if (lexer->lookahead != '*' || !valid[BLOCK_COMMENT]) return false;
    lexer->advance(lexer, false);
    skip_block_comment(lexer);
    lexer->mark_end(lexer);
    lexer->result_symbol = BLOCK_COMMENT;
    return true;
  }
  if (recovering) return false;

  if (valid[STRUCT_OPEN] && lexer->lookahead == '{') {
    accept(lexer, STRUCT_OPEN);
    return looks_like_fields(lexer);
  }
  if (newline) return false;

  switch (lexer->lookahead) {
    case '(':
      if (valid[CALL_OPEN]) return accept(lexer, CALL_OPEN);
      break;
    case '[':
      if (valid[INDEX_OPEN]) return accept(lexer, INDEX_OPEN);
      break;
    case '-':
      if (valid[INFIX_MINUS]) {
        accept(lexer, INFIX_MINUS);
        // Ni `->` ni `-=` son una resta.
        return lexer->lookahead != '>' && lexer->lookahead != '=';
      }
      break;
    case ';':
    case '}':
    case ')':
    case ',':
      return false;
  }
  if (valid[RETURN_VALUE]) {
    lexer->result_symbol = RETURN_VALUE;
    return true;
  }
  return false;
}
