; Basic Rust highlights
(identifier) @variable
(field_identifier) @property
(function_item name: (identifier) @function)
(function_signature_item name: (identifier) @function)
(call_expression function: (identifier) @function)
(macro_invocation macro: (identifier) @function)
(parameter (identifier) @variable.parameter)
(type_identifier) @type
(primitive_type) @type
(string_literal) @string
(raw_string_literal) @string
(char_literal) @string
(line_comment) @comment
(block_comment) @comment
(integer_literal) @number
(float_literal) @number
(boolean_literal) @constant.builtin
["fn" "let" "mut" "pub" "struct" "enum" "impl" "trait" "mod" "use" "if" "else" "for" "while" "loop" "match" "return" "async" "await"] @keyword
["as" "break" "const" "continue" "dyn" "extern" "in" "move" "ref" "static" "type" "union" "unsafe" "where"] @keyword
["+" "-" "*" "/" "%" "=" "==" "!=" "<" ">" "<=" ">=" "&&" "||" "!" "&" "|" "^" "<<" ">>"] @operator
