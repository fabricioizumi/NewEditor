; Common C++ tokens

(comment) @comment

[
  (string_literal)
  (raw_string_literal)
  (char_literal)
] @string

(number_literal) @number
(null) @constant.builtin
(true) @constant.builtin
(false) @constant.builtin

(identifier) @variable
(field_identifier) @property
(type_identifier) @type
(primitive_type) @type.builtin
(namespace_identifier) @module

(preproc_include path: (_) @string)

; Functions

(call_expression
  function: (qualified_identifier
    name: (identifier) @function))

(template_function
  name: (identifier) @function)

(template_method
  name: (field_identifier) @function)

(template_function
  name: (identifier) @function)

(function_declarator
  declarator: (qualified_identifier
    name: (identifier) @function))

(function_declarator
  declarator: (field_identifier) @function)

; Types

((namespace_identifier) @type
 (#match? @type "^[A-Z]"))

(auto) @type

; Constants

(this) @variable.builtin
; Keywords

[
 "alignas"
 "alignof"
 "and"
 "asm"
 "break"
 "case"
 "class"
 "compl"
 "const"
 "continue"
 "default"
 "do"
 "else"
 "enum"
 "explicit"
 "extern"
 "for"
 "goto"
 "if"
 "inline"
 "noexcept"
 "not"
 "or"
 "return"
 "sizeof"
 "static"
 "struct"
 "switch"
 "thread_local"
 "typedef"
 "volatile"
 "while"
 "catch"
 "co_await"
 "co_return"
 "co_yield"
 "constexpr"
 "constinit"
 "consteval"
 "delete"
 "final"
 "friend"
 "mutable"
 "new"
 "override"
 "private"
 "protected"
 "public"
 "template"
 "throw"
 "try"
 "typename"
 "using"
 "concept"
 "requires"
 "virtual"
] @keyword
