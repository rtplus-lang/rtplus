("(" @open ")" @close)
("[" @open "]" @close)
("{" @open "}" @close)
("${" @open "}" @close)
(type_arguments "<" @open ">" @close)
(type_parameters "<" @open ">" @close)

((lambda_parameters "|" @open "|" @close)
  (#set! rainbow.exclude))

(("\"" @open "\"" @close)
  (#set! rainbow.exclude))
