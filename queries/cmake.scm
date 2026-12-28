; CMake grammar queries, without grammar-specific Lua predicates.
(normal_command (identifier) @function)
(quoted_argument) @string
(bracket_argument) @string
(line_comment) @comment
(bracket_comment) @comment
(variable) @variable
(variable_ref) @variable

[(if) (elseif) (else) (endif)] @keyword.conditional
[(foreach) (endforeach) (while) (endwhile)] @keyword.repeat
[(function) (endfunction) (macro) (endmacro)] @keyword.function
