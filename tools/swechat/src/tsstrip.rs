//! Decides whether TypeScript edits change only types, as the earlier `tools/ts-strip-types.mjs` (not kept in this
//! repository) did with the TypeScript
//! compiler: both sides of an edit are reduced to the JavaScript that `ts.transpileModule` (target and module
//! ESNext, JSX preserved, comments removed, isolated modules) would print, and compared with whitespace removed.
//!
//! The TypeScript printer keeps the source text of every token it does not change, so this works on the source:
//! it parses with oxc, deletes what the compiler removes (types, type-only declarations and imports, modifiers,
//! comments, trailing commas in argument lists, parentheses around type assertions) and inserts what the printer
//! adds (statement semicolons, parameter-property fields and assignments, the `export {}` that keeps an emptied
//! module a module). The result need not be valid JavaScript; it only has to differ exactly when the compiler's
//! output would.
//!
//! Edits are often fragments that do not parse. The compiler's parser recovers from that, so before giving up this
//! repairs the fragment the same way, one parse error at a time, rewriting the text into what oxc parses the way
//! the compiler's parser recovered. It closes what is still open at the end (JSX tags included), supplies a
//! missing operand, name or token, and follows the compiler's list recovery: a token that starts a list element
//! gets the comma that is missing before it, one that a list around could use ends the list, and any other is
//! skipped. It also reads what the compiler's scanner reads differently (a TSX `</` token, a regular expression or
//! string literal that a line break ends unterminated, a number run into a name, merge-conflict marker sections),
//! takes any left-hand-side expression as an assignment target, joins adjacent JSX elements with a comma, and drops
//! what the compiler drops or prints nothing for: decorators and modifiers with no declaration after them, and
//! object-literal methods without a body. On the 45,729 TypeScript edits of the SWE-chat run, 45,727 verdicts agree
//! with the compiler's. The other two are fragments whose recovery these repairs cannot reach through oxc: a TSX
//! generic arrow function (`<T extends X<Y>>(` followed by a broken body), which the compiler commits to while oxc
//! falls back to reading JSX and reports only the JSX errors, and an object-literal method whose parameter list the
//! compiler builds out of JSX attributes.

use std::collections::HashSet;

use oxc::allocator::Allocator;
use oxc::ast::AstKind;
use oxc::ast::ast::{
    AccessorPropertyType, BinaryOperator, BindingIdentifier, Class, ClassElement, Declaration,
    ExportDefaultDeclarationKind, Expression, FormalParameter, Function, ImportDeclaration, ImportDeclarationSpecifier,
    JSXExpression, LogicalOperator, MethodDefinitionKind, MethodDefinitionType, ModuleExportName, NewExpression,
    PropertyDefinitionType, Statement, TSModuleReference, TSNamespaceDeclarationBody,
};
use oxc::diagnostics::OxcDiagnostic;
use oxc::parser::{ParseOptions, Parser};
use oxc::semantic::{AstNode, Semantic, SemanticBuilder};
use oxc::span::{GetSpan, SourceType, Span};
use oxc::syntax::symbol::SymbolFlags;

/// Removes the characters JavaScript's `\s` matches.
pub fn remove_js_whitespace(s: &str) -> String {
    s.chars().filter(|&c| !is_js_whitespace(c)).collect()
}

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// True if every pair compiles to the same JavaScript but differs in more than whitespace.
pub fn type_only(pairs: &[(String, String)], tsx: bool) -> bool {
    pairs.iter().all(|(old, new)| {
        let a = strip(old, tsx);
        a.is_some() && a == strip(new, tsx) && remove_js_whitespace(old) != remove_js_whitespace(new)
    })
}

/// How many times a fragment that does not parse is completed and parsed again.
const MAX_REPAIRS: usize = 1000;

/// The JavaScript the TypeScript compiler would print for `code`, without whitespace.
pub fn strip(code: &str, tsx: bool) -> Option<String> {
    let source_type = SourceType::ts().with_jsx(tsx);
    let (src, decorator_names) = repaired_source(code, source_type)?;
    let alloc = Allocator::default();
    let ret = Parser::new(&alloc, &src, source_type)
        .with_options(parse_options())
        .parse();
    let program = ret.program;
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&program).semantic;
    let mut out = Emit::new(&src, &semantic, tsx, &decorator_names);
    for node in semantic.nodes().iter() {
        out.node(node);
    }
    for comment in program.comments.iter() {
        out.delete(comment.span);
    }
    for d in ret.diagnostics.iter() {
        if d.message.contains("Unterminated multiline comment") {
            out.delete(Span::new(diagnostic_offset(d), src.len() as u32));
        }
    }
    let is_module = program.body.iter().any(is_module_indicator);
    Some(remove_js_whitespace(&out.finish(is_module)))
}

fn parse_options() -> ParseOptions {
    ParseOptions {
        allow_return_outside_function: true,
        ..ParseOptions::default()
    }
}

/// The source, repaired until it parses, with the names used in the decorators the repairs dropped; `None` if
/// it cannot be repaired.
fn repaired_source(code: &str, source_type: SourceType) -> Option<(String, Vec<String>)> {
    let mut src = blank_conflict_markers(code);
    let mut decorator_names = Vec::new();
    let mut seen = HashSet::new();
    for _ in 0..MAX_REPAIRS {
        let alloc = Allocator::default();
        let ret = Parser::new(&alloc, &src, source_type)
            .with_options(parse_options())
            .parse();
        if let Some(next) = ret
            .diagnostics
            .iter()
            .filter(|d| d.message == "Unterminated string")
            .find_map(|d| close_string_at_line_end(&src, diagnostic_offset(d) as usize))
        {
            // the compiler's scanner ends a string literal at a line break; this parser's does not
            src = Some(next).filter(|next| seen.insert(next.clone()))?;
            continue;
        }
        if !ret.fatal_error {
            return Some((src, decorator_names));
        }
        let d = ret.diagnostics.last()?;
        // a repair that leads back to an earlier text would loop
        src = repair_step(&src, d, source_type.is_jsx(), &mut decorator_names)
            .filter(|next| seen.insert(next.clone()))?;
    }
    None
}

/// One repair of the error `d`: dangling decorators and bodiless object-literal methods are dropped here (the names
/// they use go to `names`), and everything else is left to `repair`.
fn repair_step(src: &str, d: &OxcDiagnostic, tsx: bool, names: &mut Vec<String>) -> Option<String> {
    if d.message == "Unexpected token" || d.message.starts_with("Expected a semicolon") {
        let end = (diagnostic_offset(d) as usize).min(src.trim_end().len());
        if let Some(start) = dangling_decorators_start(src, end) {
            // decorators and modifiers with no class or member after them: the compiler's parser makes
            // them a missing declaration, which prints nothing, though the imports they use are kept
            names.extend(identifiers(&src[start..end]));
            return Some(blank_range(src, start, end));
        }
        if d.message == "Unexpected token"
            && let Some(start) = decorators_and_modifiers_start(&blank_comments(src), end)
            && src[start..].starts_with('@')
        {
            // decorators where an expression goes, with no class after them: a missing expression
            names.extend(identifiers(&src[start..end]));
            let blanked = blank_range(src, start, end);
            return Some(format!("{}_{}", &blanked[..start], &blanked[start + 1..]));
        }
    }
    if d.message == "Expected function body"
        && let Some(method) = bodiless_method(src, diagnostic_offset(d) as usize)
    {
        // an object-literal method without a body: the compiler drops it, though the imports it uses are kept;
        // one whose body is missing (another token where its `{` should be) is printed with an empty body
        // unless it has TypeScript syntax, which makes the compiler's transformer visit it and drop it
        return Some(match method {
            BodilessMethod::Dropped(start, end) => {
                names.extend(identifiers(&src[start..end]));
                blank_range(src, start, end)
            }
            BodilessMethod::EmptyBody(at) => format!("{}{{}}{}", &src[..at], &src[at..]),
        });
    }
    let at = diagnostic_offset(d) as usize;
    let literal_at = src[at..].starts_with(['"', '\'']) || src[at..].starts_with(|c: char| c.is_ascii_digit());
    if (d.message == "Unexpected token" && literal_at || d.message.starts_with("Identifier expected"))
        && let Some((start, end)) = enclosing_dropped_method(src, at)
    {
        // an error in the parameters of an object-literal method that the compiler drops: whatever its
        // parser makes of them, nothing of the method is printed
        names.extend(identifiers(&src[start..end]));
        return Some(blank_range(src, start, end));
    }
    if d.message.starts_with("Expected `(`")
        && src[..at].trim_end().ends_with('>')
        && innermost_open_bracket(&src[..at]) == Some(b'{')
    {
        // an object-literal member with type parameters is a method; with no parameter list it has no body
        // either, and the compiler drops it
        let start = method_start(src, at);
        names.extend(identifiers(&src[start..at]));
        return Some(blank_range(src, start, at));
    }
    repair(src, d, tsx)
}

fn diagnostic_offset(d: &OxcDiagnostic) -> u32 {
    d.labels.first().map_or(0, |l| l.offset())
}

/// `src` with `start..end` replaced by spaces, one for each byte (line breaks kept), so that positions stay put.
fn blank_range(src: &str, start: usize, end: usize) -> String {
    let mut s = src[..start].to_string();
    s.extend(src[start..end].bytes().map(|c| if c == b'\n' { '\n' } else { ' ' }));
    s.push_str(&src[end..]);
    s
}

/// Repairs a fragment the way the compiler's parser recovers from the error `d`: at the end of the text it
/// closes what is open and supplies a missing operand; inside the text it inserts a missing token or skips one.
/// Returns `None` if the error is of another kind.
fn repair(src: &str, d: &OxcDiagnostic, tsx: bool) -> Option<String> {
    let at = diagnostic_offset(d) as usize;
    let len = d.labels.first().map_or(0, |l| l.len() as usize);
    let message: &str = d.message.as_ref();
    if message == "Unexpected token"
        && at < src.len()
        && !src[at..].contains(['<', '>', '{', '}'])
        && let Some(OpenJsx::Children(name)) = open_jsx_at_end(src, tsx)
    {
        // text that ends the fragment among the children of an element
        return Some(format!("{src}\n</{name}>"));
    }
    if at >= src.trim_end().len() {
        if let Some(rest) = message.strip_prefix("Expected `")
            && message.ends_with("but found `EOF`")
        {
            let expected = &rest[..rest.find('`')?];
            return Some(format!("{src}\n{expected}"));
        }
        if message == "Unexpected token" {
            // the end of an unfinished JSX tag: the compiler's parser makes an element whose attributes end there
            // self-closing, and closes one whose children end there (with a missing name, which prints as `</>`)
            match open_jsx_at_end(src, tsx) {
                Some(OpenJsx::Attributes) => return Some(format!("{src}\n/>")),
                Some(OpenJsx::Children(name)) => return Some(format!("{src}\n</{name}>")),
                None => {}
            }
            // a missing operand; after `from` it is a module name
            let operand = if src.trim_end().ends_with("from") { "\"\"" } else { "_" };
            return Some(format!("{src}\n{operand}"));
        }
        return None;
    }
    let blank = |src: &str| blank_range(src, at, (at + len).min(src.len()));
    let insert = |text: &str| format!("{}{text}{}", &src[..at], &src[at..]);
    if message == "Unexpected token" && tsx && src[..at].ends_with('<') && is_jsx_closing_start(src, at - 1) {
        // in a TSX file `</` is one token, which nothing outside JSX children accepts: the expression before it
        // ends there, and the list around it skips it
        return Some(match innermost_open_bracket(&src[..at - 1]) {
            None | Some(b'{') => end_statement_at(src, at - 1, at + 1),
            Some(_) => blank_range(src, at - 1, at + 1),
        });
    }
    if message == "Unexpected token" {
        // after an operator or a comma, the operand is missing; otherwise a token that cannot start a statement
        // is skipped, and a `catch` or `finally` without its `try` gets an empty one
        let before = src[..at].trim_end();
        let token = &src[at..(at + len).min(src.len())];
        let after_operator = ends_with_operator(before);
        let innermost = open_bracket_positions(&src[..at]).last().copied();
        let in_object = |p: usize| before.ends_with(',') || before.len() == p + 1 && brace_opens_object(src, p);
        if let Some((b'{', p)) = innermost
            && in_object(p)
            && token != "}"
            && token != "."
            && !starts_list_element("}", token)
        {
            // where an object-literal member goes, a token that something around could use ends the literal,
            // its `}` missing; any other token is skipped
            return Some(if in_some_list(src, at, token) {
                insert("}")
            } else {
                blank(src)
            });
        }
        if (matches!(token, "!" | "?" | "*") || token.starts_with(['"', '\'']))
            && before.ends_with(['(', ','])
            && in_method_parameters(src, at)
        {
            // in a parameter list a token that can start a type starts a parameter, whose name is missing; as
            // that takes no token, the list skips the token
            return Some(end_list_element_at(src, at, at + len));
        }
        if before.ends_with([',', '{']) && innermost_open_bracket(&src[..at]) == Some(b'{') && token == "." {
            // an object-literal member that starts with a dot: its name and colon are missing, and the dot
            // accesses a property of a missing expression
            return Some(insert("_: _"));
        }
        if token.starts_with('/') && !token.starts_with("//") && !token.starts_with("/*") {
            // where an operand is expected, the compiler's scanner reads a regular expression, which a line break
            // ends unterminated; it is printed as written
            let end = src[at..].find(['\n', '\r']).map_or(src.len(), |k| at + k);
            let literal: String = src[at..end]
                .chars()
                .flat_map(|c| match c {
                    '\\' | '"' => vec!['\\', c],
                    _ => vec![c],
                })
                .collect();
            return Some(format!("{}\"{literal}\"{}", &src[..at], &src[end..]));
        }
        // a missing operand goes right after the token before it, so that what follows is read as before
        let supply = || format!("{before} _{}", &src[before.len()..]);
        if is_binary_operator(token) && !matches!(token, "as" | "satisfies") {
            // the compiler's parser starts an expression at a binary operator, with its left operand missing
            return Some(supply());
        }
        let keyword = ["const", "var"].into_iter().find(|k| before.ends_with(k));
        if keyword.is_some_and(|k| {
            !before[..before.len() - k.len()]
                .ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$' || c == '.')
        }) && !starts_word(token)
            && !matches!(token, "{" | "[")
        {
            // a declaration list that has no declaration ends with the statement
            return Some(insert(" _;"));
        }
        if after_operator && !before.ends_with(',') && matches!(token, ";" | ":" | "," | "=" | "?" | "." | "=>") {
            // a missing operand before a token that cannot start one
            return Some(supply());
        }
        if after_operator && matches!(token, "}" | ")" | "]") {
            // a closer with nothing open ends the statement there; inside an argument or element list a comma
            // before it is a list separator and the closer is skipped; otherwise the closer closes its bracket
            match innermost_open_bracket(&src[..at]) {
                None => return Some(supply()),
                Some(b'(' | b'[') if before.ends_with(',') => {}
                Some(_) => return Some(insert(" _ ")),
            }
        }
        return match token {
            "catch" | "finally" => Some(insert("try {} ")),
            _ if is_start_of_statement(token) && token != ";" => None,
            // between statements: the statement before ended at the token
            _ if innermost_open_bracket(&src[..at]).is_none() && token != ";" => {
                Some(end_statement_at(src, at, (at + len).min(src.len())))
            }
            _ => Some(blank(src)),
        };
    }
    if message.starts_with("The left-hand side of an assignment expression")
        || message == "Cannot assign to this expression"
    {
        // the compiler's parser takes any left-hand-side expression as the target and leaves the check to the
        // checker, so the target is made one that parses the same way; after any other expression the assignment
        // operator ends the statement and is skipped
        let end = (at + len).min(src.len());
        let target = &src[at..end];
        let after = src[end..].trim_start();
        let operator_len = after.find(|c: char| !"=+-*/%&|^<>?".contains(c)).unwrap_or(after.len());
        let operator_at = src.len() - after.len();
        if operator_len == 0 {
            return None;
        }
        return Some(if is_left_hand_side_text(target) {
            format!("{}_[{target}]{}", &src[..at], &src[end..])
        } else {
            end_statement_at(src, operator_at, operator_at + operator_len)
        });
    }
    if message.starts_with("Identifier expected. '")
        && message.ends_with("is a reserved word that cannot be used here.")
    {
        // the compiler's parser supplies a missing name before the reserved word; prefixed, the word is a name
        return Some(insert("_"));
    }
    if message == "Invalid characters after number" {
        // the compiler's scanner ends the number where an identifier starts, and reads that on its own
        let rest = &src[at..];
        let digits = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
            .unwrap_or(rest.len());
        if digits == 0 && !src[..at].ends_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        return Some(format!("{} {}", &src[..at + digits], &src[at + digits..]));
    }
    if message.contains("Unterminated multiline comment") {
        // the compiler's scanner ends the comment at the end of the text
        return Some(format!("{src}*/"));
    }
    if message.starts_with("Adjacent JSX elements") {
        // the compiler's parser joins an element that follows another with a comma; a closing tag is not an
        // element but a `</` token the statement list skips
        return Some(if is_jsx_closing_start(src, at) {
            end_statement_at(src, at, at + 2)
        } else {
            insert(", ")
        });
    }
    if message.starts_with("Expected a semicolon") {
        // the token the statement stops at: a word, or else one character
        let token_at = src.len() - src[at..].trim_start().len();
        let rest = &src[token_at..];
        let token = match rest.chars().next() {
            Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                let end = rest
                    .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
                    .unwrap_or(rest.len());
                &rest[..end]
            }
            Some(c) => &rest[..c.len_utf8()],
            None => "",
        };
        if !token.is_empty()
            && in_variable_declaration(src, at)
            && !is_start_of_statement(token)
            && !open_brackets(&src[..at]).contains(&opener_of(token))
        {
            // the list of declarations skips a token that nothing around it can use
            return Some(blank_range(src, token_at, token_at + token.len()));
        }
        return Some(insert(";"));
    }
    if message == "Empty parenthesized expression" {
        return Some(format!("{}(_){}", &src[..at], &src[(at + len).min(src.len())..]));
    }
    if let Some(rest) = message.strip_prefix("Expected `") {
        let expected = &rest[..rest.find('`')?];
        let found = &src[at..(at + len).min(src.len())];
        let starts_operand = found
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || "_$\"'`([{".contains(c));
        let innermost_closer = match innermost_open_bracket(&src[..at]) {
            Some(b'(') => Some(")"),
            Some(b'[') => Some("]"),
            Some(b'{') => Some("}"),
            _ => None,
        };
        if let Some(closer) = message
            .strip_prefix("Expected `,` or `")
            .and_then(|r| r.split('`').next())
            .or(innermost_closer.filter(|_| message.starts_with("Expected `,` but")))
        {
            // a delimited list: before the next element a comma is missing; a token that something around the list
            // could use ends the list, its closer missing; any other token is skipped
            let before = src[..at].trim_end();
            let same_line = !src[before.len()..at].contains(['\n', '\r']);
            return Some(if starts_list_element(closer, found) {
                insert(",")
            } else if closer == "}" && found == ";" && same_line {
                // an object literal takes a semicolon on the same line for a comma
                blank(src)
            } else if in_some_list(src, at, found) {
                insert(closer)
            } else {
                // the skipped token separates the element before it from one after it, which is parsed on its own
                let end = (at + len).min(src.len());
                let next = src[end..].trim_start();
                let next = &next[..next.char_indices().nth(1).map_or(next.len(), |(k, _)| k)];
                if end > at && !next.is_empty() && starts_list_element(closer, next) && !starts_word(next) {
                    format!("{},{}", &src[..at], &blank_range(src, at, end)[at + 1..])
                } else {
                    blank(src)
                }
            });
        }
        if message.contains("` or `") {
            return Some(if starts_operand { insert(",") } else { blank(src) });
        }
        let mut words = src[..at].split_whitespace().rev();
        if expected == "=" && words.nth(1) == Some("type") {
            // `type Name` with no `=`: an alias of a missing type, ended there
            return Some(insert("= _;"));
        }
        if expected == "(" && after_function_name(src[..at].trim_end()) {
            // a function whose parameter list does not open has none; then a block is missing unless the
            // declaration ends there (a declaration without a body)
            let gap = &src[src[..at].trim_end().len()..at];
            let next = src[at..].trim_start();
            return Some(if next.starts_with('{') {
                insert("()")
            } else if gap.contains(['\n', '\r']) || next.is_empty() || next.starts_with([';', '}']) {
                insert("();")
            } else {
                insert("(){}")
            });
        }
        if expected == "?" {
            // a conditional type with its `?` missing has its branches missing too
            return Some(insert(" ? _ : _ "));
        }
        return Some(insert(expected));
    }
    None
}

/// Does `text` end with an operator that needs an operand after it? A `>` that closes a JSX tag or a type argument
/// list (a `<` before it on the same line) does not count.
fn ends_with_operator(text: &str) -> bool {
    if text.ends_with("=>") || text.ends_with("/>") {
        return false;
    }
    if text.ends_with('>') {
        let line = &text[text.rfind('\n').map_or(0, |i| i + 1)..text.len() - 1];
        return !line.contains('<');
    }
    let word_start = last_word_start(text);
    let word = &text[word_start..];
    let after_dot = text[..word_start].ends_with('.');
    text.ends_with([',', '=', '+', '-', '*', '/', '%', '&', '|', '^', '?', '<'])
        || !after_dot
            && matches!(
                word,
                "void" | "typeof" | "delete" | "await" | "new" | "in" | "instanceof"
            )
}

/// Does `text` parse as a left-hand-side expression (`isLeftHandSideExpression` in the compiler)?
fn is_left_hand_side_text(text: &str) -> bool {
    let alloc = Allocator::default();
    let Ok(e) = Parser::new(&alloc, text, SourceType::ts()).parse_expression() else {
        return true;
    };
    !matches!(
        e,
        Expression::BinaryExpression(_)
            | Expression::LogicalExpression(_)
            | Expression::ConditionalExpression(_)
            | Expression::AssignmentExpression(_)
            | Expression::SequenceExpression(_)
            | Expression::UnaryExpression(_)
            | Expression::UpdateExpression(_)
            | Expression::AwaitExpression(_)
            | Expression::YieldExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::TSAsExpression(_)
            | Expression::TSSatisfiesExpression(_)
            | Expression::TSTypeAssertion(_)
            | Expression::PrivateInExpression(_)
    )
}

/// Skips the token at `start..end`, where the statement before it ended: unless that statement already ended
/// with a semicolon or a brace, the token becomes a semicolon, so that nothing after it continues the statement.
fn end_statement_at(src: &str, start: usize, end: usize) -> String {
    let before = src[..start].trim_end();
    if before.is_empty() || before.ends_with([';', '{', '}']) {
        blank_range(src, start, end)
    } else {
        let blanked = blank_range(src, start, end);
        format!("{};{}", &src[..start], &blanked[start + 1..])
    }
}

/// Is `token` a binary operator (`isBinaryOperator` in the compiler's parser, which counts it as the start of an
/// expression whose left operand is missing)?
fn is_binary_operator(token: &str) -> bool {
    matches!(
        token,
        "??" | "||"
            | "&&"
            | "|"
            | "^"
            | "&"
            | "=="
            | "!="
            | "==="
            | "!=="
            | "<"
            | ">"
            | "<="
            | ">="
            | "instanceof"
            | "in"
            | "as"
            | "satisfies"
            | "<<"
            | ">>"
            | ">>>"
            | "+"
            | "-"
            | "*"
            | "/"
            | "%"
            | "**"
    )
}

/// Does the TSX scanner read a `</` token at `at` (rather than `<` followed by a comment)?
fn is_jsx_closing_start(src: &str, at: usize) -> bool {
    src[at..].starts_with("</") && !src[at + 2..].starts_with('*') && !src[at + 2..].starts_with('/')
}

/// Can `token` start an element of the delimited list that `closer` ends (`isListElement` in the compiler's parser)?
fn starts_list_element(closer: &str, token: &str) -> bool {
    match closer {
        // object literal members
        "}" => {
            starts_word(token)
                || token.starts_with(['"', '\'', '['])
                || token.starts_with(|c: char| c.is_ascii_digit())
                || matches!(token, "*" | "..." | ".")
        }
        // arguments and parameters
        ")" => token == "..." || token == "@" || is_start_of_expression(token),
        "]" => matches!(token, "," | "." | "...") || is_start_of_expression(token),
        // type parameters and arguments
        ">" => {
            starts_word(token)
                || token.starts_with(['"', '\'', '`', '{', '[', '(', '<'])
                || token.starts_with(|c: char| c.is_ascii_digit())
                || matches!(token, "|" | "&" | "*" | "?" | "!" | "..." | "-")
        }
        _ => is_start_of_expression(token),
    }
}

/// Does `token` begin an identifier or a keyword?
fn starts_word(token: &str) -> bool {
    token
        .chars()
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$' || c == '\\')
}

/// Reserved words that cannot start an expression (the compiler's `isIdentifier` rejects all reserved words; these
/// are the ones that do not start one some other way).
const NON_EXPRESSION_WORDS: [&str; 22] = [
    "break", "case", "catch", "const", "continue", "debugger", "default", "do", "else", "enum", "export", "extends",
    "finally", "for", "if", "return", "switch", "throw", "try", "var", "while", "with",
];

/// Can `token` start an expression (`isStartOfExpression` in the compiler's parser, which counts binary operators)?
fn is_start_of_expression(token: &str) -> bool {
    if starts_word(token) {
        return !NON_EXPRESSION_WORDS.contains(&token);
    }
    token.starts_with(['"', '\'', '`', '(', '[', '{', '#', '@'])
        || token.starts_with(|c: char| c.is_ascii_digit())
        || token.starts_with('.') && token[1..].starts_with(|c: char| c.is_ascii_digit())
        || matches!(token, "!" | "~" | "++" | "--" | "/=")
        || is_binary_operator(token)
}

/// Can `token` start a statement (`isStartOfStatement`)? Every statement list accepts it, so every list stops there.
fn is_start_of_statement(token: &str) -> bool {
    if starts_word(token) {
        return !matches!(token, "case" | "default" | "else" | "extends");
    }
    token == ";" || is_start_of_expression(token)
}

/// Could a list around the innermost bracket open at `at` use `token`, as an element or as its end
/// (`isInSomeParsingContext` in the compiler's parser)? The statement list always takes the start of a statement;
/// an object or array literal also takes a `.`, and a bracket around closes at its closer.
fn in_some_list(src: &str, at: usize, token: &str) -> bool {
    if is_start_of_statement(token) {
        return true;
    }
    let open = open_brackets(&src[..at]);
    let around = &open[..open.len().saturating_sub(1)];
    match token {
        "}" => around.contains(&b'{'),
        ")" => around.contains(&b'('),
        "]" => around.contains(&b'['),
        "." => around.contains(&b'{') || around.contains(&b'['),
        _ => false,
    }
}

/// `src` with the string literal that starts at `at` closed before the line break that ends it unterminated.
fn close_string_at_line_end(src: &str, at: usize) -> Option<String> {
    let b = src.as_bytes();
    let quote = *b.get(at).filter(|&&q| q == b'"' || q == b'\'')?;
    let mut i = at + 1;
    while i < b.len() && !matches!(b[i], b'\n' | b'\r') && b[i] != quote {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    let i = i.min(b.len());
    Some(format!("{}{}{}", &src[..i], quote as char, &src[i..]))
}

/// Where the identifier or keyword that `text` ends with starts (`text.len()` if it ends with none).
fn last_word_start(text: &str) -> usize {
    text.char_indices()
        .rev()
        .find(|&(_, c)| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .map_or(0, |(k, c)| k + c.len_utf8())
}

/// Does `before` end with `function` and the function's name, if any?
fn after_function_name(before: &str) -> bool {
    let name_start = last_word_start(before);
    let rest = before[..name_start].trim_end();
    let rest = rest.strip_suffix('*').map_or(rest, str::trim_end);
    let is_function = |text: &str| {
        text.strip_suffix("function")
            .is_some_and(|r| !r.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$' || c == '.'))
    };
    is_function(before) || is_function(rest)
}

/// The bracket that `closer` closes (0 for any other token).
fn opener_of(closer: &str) -> u8 {
    match closer {
        "}" => b'{',
        ")" => b'(',
        "]" => b'[',
        _ => 0,
    }
}

/// Is `at` in a `var`, `let` or `const` statement, outside any bracket of it?
fn in_variable_declaration(src: &str, at: usize) -> bool {
    let from = open_bracket_positions(&src[..at]).last().map_or(0, |&(_, p)| p + 1);
    // the statement starts after the last semicolon or closing brace outside brackets
    let b = src.as_bytes();
    let mut start = from;
    let mut depth = 0usize;
    let mut i = from;
    while i < at {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                i = src[i..at].find('\n').map_or(at, |k| i + k);
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i = src[i + 2..at].find("*/").map_or(at, |k| i + 2 + k + 2);
                continue;
            }
            quote @ (b'"' | b'\'' | b'`') => {
                i += 1;
                while i < at && b[i] != quote {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 && b[i] == b'}' {
                    start = i + 1;
                }
            }
            b';' if depth == 0 => start = i + 1,
            _ => {}
        }
        i += 1;
    }
    let statement = src[start.min(at)..at].trim_start();
    let statement = statement.strip_prefix("export").map_or(statement, str::trim_start);
    ["var", "let", "const"].iter().any(|k| {
        statement
            .strip_prefix(k)
            .is_some_and(|r| r.starts_with(|c: char| c.is_whitespace() || c == '[' || c == '{'))
    })
}

/// What becomes of an object-literal method that has no body.
enum BodilessMethod {
    /// The method, `start..end`, is dropped.
    Dropped(usize, usize),
    /// It gets an empty body here.
    EmptyBody(usize),
}

/// The object-literal method whose parameter list opens at `open`, if it has no body: the compiler's parser ends it
/// without one at a semicolon (which it takes), a `}`, the end or a line break; before any other token it supplies
/// a missing block.
fn bodiless_method(src: &str, open: usize) -> Option<BodilessMethod> {
    let b = src.as_bytes();
    if b.get(open) != Some(&b'(') {
        return None;
    }
    let close = matching_close(src, open)?;
    // the return type, up to a delimiter outside brackets
    let mut end = close + 1;
    let rest = &src[end..];
    if rest.trim_start().starts_with(':') {
        let mut i = end + (rest.len() - rest.trim_start().len()) + 1;
        let mut depth = 0usize;
        while i < b.len() {
            match b[i] {
                b'=' if b.get(i + 1) == Some(&b'>') => i += 1,
                b'(' | b'[' | b'{' | b'<' => depth += 1,
                b')' | b']' | b'}' | b'>' if depth > 0 => depth -= 1,
                b';' | b',' | b'}' | b')' | b'\n' | b'\r' if depth == 0 => break,
                _ => {}
            }
            i += 1;
        }
        end = src[..i].trim_end().len();
    }
    let start = method_start(src, open);
    let gap = &src[end..];
    let next = gap.trim_start();
    let next_at = src.len() - next.len();
    if next.starts_with(';') {
        return Some(BodilessMethod::Dropped(start, next_at + 1));
    }
    if next.is_empty() || next.starts_with('}') || gap[..next_at - end].contains(['\n', '\r']) {
        return Some(BodilessMethod::Dropped(start, end));
    }
    let signature = &src[start..end];
    Some(if signature.contains([':', '<', '?']) {
        BodilessMethod::Dropped(start, end)
    } else {
        BodilessMethod::EmptyBody(end)
    })
}

/// The object-literal method, `start..end`, whose parameter list holds `at`, if the compiler drops it (see
/// `bodiless_method`): a parameter list right after a member name, in braces, after the `{` or a comma.
fn enclosing_dropped_method(src: &str, at: usize) -> Option<(usize, usize)> {
    let open = open_bracket_positions(&src[..at]);
    // the error is in a binding pattern in the list, whose elements the compiler's parser takes any property name
    // for, so the list goes on to its `)`
    let paren = match open.as_slice() {
        [.., (b'{', _), (b'(', paren), (b'{', _)] => *paren,
        _ => return None,
    };
    let key_end = src[..paren].trim_end();
    if !key_end.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$') {
        return None;
    }
    let start = method_start(src, paren);
    if !src[..start].trim_end().ends_with(['{', ',']) {
        return None;
    }
    // the list reaches its `)` only if it holds nothing but names, literals, colons, commas and one level of
    // binding pattern (any other token ends the lists early)
    let close = matching_close(src, paren)?;
    let inner = blank_strings(&src[paren + 1..close]);
    let mut depth = 0usize;
    for c in inner.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.checked_sub(1)?,
            c if c.is_alphanumeric() || c.is_whitespace() || matches!(c, '_' | '$' | ',' | ':') => {}
            _ => return None,
        }
        if depth > 1 {
            return None;
        }
    }
    // and the compiler drops the method whatever is in it only where it has no body at all
    let next = src[close + 1..].trim_start();
    let line_break = src[close + 1..src.len() - next.len()].contains(['\n', '\r']);
    if !(next.is_empty() || next.starts_with([';', '}']) || line_break) {
        return None;
    }
    match bodiless_method(src, paren)? {
        BodilessMethod::Dropped(start, end) => Some((start, end)),
        BodilessMethod::EmptyBody(_) => None,
    }
}

/// `text` with the contents of its string literals replaced by letters (the quotes too), so that only their
/// presence shows.
fn blank_strings(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut quote = None;
    let mut escaped = false;
    for c in text.chars() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
                out.push('s');
            }
            None if matches!(c, '"' | '\'') => {
                quote = Some(c);
                out.push('s');
            }
            None => out.push(c),
        }
    }
    out
}

/// Is `at` directly in the parameter list of an object-literal method (a parenthesis after a member name, in
/// braces, after the `{` or a comma)?
fn in_method_parameters(src: &str, at: usize) -> bool {
    let open = open_bracket_positions(&src[..at]);
    let [.., (b'{', _), (b'(', paren)] = open.as_slice() else {
        return false;
    };
    let paren = *paren;
    if !src[..paren]
        .trim_end()
        .ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$')
    {
        return false;
    }
    src[..method_start(src, paren)].trim_end().ends_with(['{', ','])
}

/// Does the `{` at `at` open an object literal (it stands where an expression goes) rather than a block?
fn brace_opens_object(src: &str, at: usize) -> bool {
    let before = src[..at].trim_end();
    let word_start = last_word_start(before);
    (before.ends_with([
        '=', '(', ',', ':', '?', '[', '!', '&', '|', '+', '-', '*', '/', '%', '<', '>', '~', '^',
    ]) && !before.ends_with("=>"))
        || matches!(
            &before[word_start..],
            "return" | "typeof" | "void" | "await" | "yield" | "case" | "in" | "of" | "new" | "delete" | "throw"
        )
}

/// The token at `start..end` replaced by a missing list element (`_`) and a comma.
fn end_list_element_at(src: &str, start: usize, end: usize) -> String {
    let blanked = blank_range(src, start, end);
    format!("{}_,{}", &src[..start], &blanked[start..])
}

/// The position of the bracket that closes the one at `open`, outside comments and string literals.
fn matching_close(src: &str, open: usize) -> Option<usize> {
    let b = src.as_bytes();
    let mut depth = 0usize;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                i = src[i..].find('\n').map_or(b.len(), |k| i + k);
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i = src[i + 2..].find("*/").map_or(b.len(), |k| i + 2 + k + 2);
                continue;
            }
            quote @ (b'"' | b'\'' | b'`') => {
                i += 1;
                while i < b.len() && b[i] != quote {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Where the method whose parameter list opens at `open` starts: its name, with any type parameters, `?`,
/// `*` and modifiers before it.
fn method_start(src: &str, open: usize) -> usize {
    let b = src.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'#') || c >= 0x80;
    let skip_space = |mut i: usize| {
        while i > 0 && b[i - 1].is_ascii_whitespace() {
            i -= 1;
        }
        i
    };
    // back over a bracketed group that ends just before `i`
    let skip_group = |i: usize, open: u8, close: u8| {
        let mut depth = 0usize;
        let mut j = i;
        while j > 0 {
            j -= 1;
            if b[j] == close {
                depth += 1;
            } else if b[j] == open {
                depth -= 1;
                if depth == 0 {
                    return j;
                }
            }
        }
        i
    };
    let mut i = skip_space(open);
    if i > 0 && b[i - 1] == b'>' {
        i = skip_space(skip_group(i, b'<', b'>'));
    }
    if i > 0 && matches!(b[i - 1], b'?' | b'!') {
        i = skip_space(i - 1);
    }
    if i > 0 && b[i - 1] == b']' {
        i = skip_group(i, b'[', b']');
    } else if i > 0 && matches!(b[i - 1], b'"' | b'\'') {
        let quote = b[i - 1];
        i = src[..i - 1].rfind(quote as char).unwrap_or(i - 1);
    } else {
        while i > 0 && ident(b[i - 1]) {
            i -= 1;
        }
    }
    loop {
        let j = skip_space(i);
        if j > 0 && b[j - 1] == b'*' {
            i = j - 1;
            continue;
        }
        let mut k = j;
        while k > 0 && ident(b[k - 1]) {
            k -= 1;
        }
        if matches!(
            &src[k..j],
            "async" | "get" | "set" | "static" | "public" | "private" | "protected" | "readonly" | "override"
        ) {
            i = k;
            continue;
        }
        return i;
    }
}

/// What JSX is unfinished at the end of a TSX text.
#[derive(Debug, PartialEq)]
enum OpenJsx {
    /// An opening tag, among its attributes.
    Attributes,
    /// An element, among its children (its name; empty for a fragment).
    Children(String),
}

/// Where a scan of TSX text is.
enum JsxScan {
    /// In code, with this many braces open (in a JSX expression container, the code ends at the next brace).
    Code(usize),
    /// In the opening tag of the named element.
    Tag(String),
    /// Among the children of the named element.
    Children(String),
}

/// The JSX left unfinished at the end of `src`, found by following tags, expression containers, comments and
/// string literals; `None` outside a TSX file or JSX.
fn open_jsx_at_end(src: &str, tsx: bool) -> Option<OpenJsx> {
    if !tsx {
        return None;
    }
    let b = src.as_bytes();
    let starts_name = |c: Option<&u8>| c.is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_' || c == b'$');
    let in_name = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.' | b'-' | b':') || c >= 0x80;
    let mut stack = vec![JsxScan::Code(0)];
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1);
        let top = stack.last_mut()?;
        match top {
            JsxScan::Code(depth) => match c {
                b'/' if next == Some(&b'/') => {
                    i = src[i..].find('\n').map_or(b.len(), |k| i + k);
                    continue;
                }
                b'/' if next == Some(&b'*') => {
                    i = src[i + 2..].find("*/").map_or(b.len(), |k| i + 2 + k + 2);
                    continue;
                }
                b'"' | b'\'' | b'`' => {
                    i += 1;
                    while i < b.len() && b[i] != c {
                        i += if b[i] == b'\\' { 2 } else { 1 };
                    }
                }
                b'{' => *depth += 1,
                b'}' if *depth > 0 => *depth -= 1,
                b'}' if stack.len() > 1 => {
                    stack.pop();
                }
                b'<' if jsx_can_start(&src[..i]) => {
                    if next == Some(&b'>') {
                        stack.push(JsxScan::Children(String::new()));
                        i += 2;
                        continue;
                    }
                    if starts_name(next) {
                        let mut j = i + 1;
                        while j < b.len() && in_name(b[j]) {
                            j += 1;
                        }
                        stack.push(JsxScan::Tag(src[i + 1..j].to_string()));
                        i = j;
                        continue;
                    }
                }
                _ => {}
            },
            JsxScan::Tag(name) => match c {
                b'"' | b'\'' => {
                    i = src[i + 1..].find(c as char).map_or(b.len(), |k| i + 1 + k);
                }
                b'{' => stack.push(JsxScan::Code(0)),
                b'/' if next == Some(&b'>') => {
                    stack.pop();
                    i += 2;
                    continue;
                }
                b'>' => *top = JsxScan::Children(std::mem::take(name)),
                _ => {}
            },
            JsxScan::Children(_) => match c {
                b'{' => stack.push(JsxScan::Code(0)),
                b'<' if next == Some(&b'/') => {
                    stack.pop();
                    i = src[i..].find('>').map_or(b.len(), |k| i + k + 1);
                    continue;
                }
                b'<' if next == Some(&b'>') => {
                    stack.push(JsxScan::Children(String::new()));
                    i += 2;
                    continue;
                }
                b'<' if starts_name(next) => {
                    let mut j = i + 1;
                    while j < b.len() && in_name(b[j]) {
                        j += 1;
                    }
                    stack.push(JsxScan::Tag(src[i + 1..j].to_string()));
                    i = j;
                    continue;
                }
                _ => {}
            },
        }
        i += 1;
    }
    match stack.pop()? {
        JsxScan::Tag(_) => Some(OpenJsx::Attributes),
        JsxScan::Children(name) => Some(OpenJsx::Children(name)),
        JsxScan::Code(_) => None,
    }
}

/// Can a `<` after `before` start a JSX element (rather than compare)?
fn jsx_can_start(before: &str) -> bool {
    let before = before.trim_end();
    let word_start = last_word_start(before);
    before.is_empty()
        || before.ends_with(['(', ',', '=', ':', '?', '{', '}', '[', ';', '!', '&', '|', '>'])
        || matches!(
            &before[word_start..],
            "return" | "yield" | "await" | "default" | "case" | "in" | "of" | "else" | "do"
        )
}

/// The innermost bracket still open at the end of `text` (outside comments and string literals).
fn innermost_open_bracket(text: &str) -> Option<u8> {
    open_brackets(text).pop()
}

/// The brackets still open at the end of `text` (outside comments and string literals), innermost last.
fn open_brackets(text: &str) -> Vec<u8> {
    open_bracket_positions(text).into_iter().map(|(b, _)| b).collect()
}

/// The brackets still open at the end of `text`, with their positions.
fn open_bracket_positions(text: &str) -> Vec<(u8, usize)> {
    let bytes = text.as_bytes();
    let mut open = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i = text[i + 2..].find("*/").map_or(bytes.len(), |k| i + 2 + k + 1);
            }
            quote @ (b'"' | b'\'' | b'`') => {
                i += 1;
                while i < bytes.len() && bytes[i] != quote {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            b @ (b'(' | b'[' | b'{') => open.push((b, i)),
            b')' | b']' | b'}' => {
                open.pop();
            }
            _ => {}
        }
        i += 1;
    }
    open
}

/// The identifiers in `text` outside string literals, except property names after a dot.
fn identifiers(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let mut names = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if matches!(b, b'"' | b'\'' | b'`') {
            i += 1;
            while i < bytes.len() && bytes[i] != b {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else if ident(b) && !b.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && ident(bytes[i]) {
                i += 1;
            }
            if start == 0 || bytes[start - 1] != b'.' {
                names.push(text[start..i].to_string());
            }
        } else {
            i += 1;
        }
    }
    names
}

/// Where a run of decorators and modifiers that ends at `end` starts, if there is one and it starts a statement.
fn dangling_decorators_start(src: &str, end: usize) -> Option<usize> {
    // comments between the decorators are trivia
    let src = &blank_comments(src);
    let start = decorators_and_modifiers_start(src, end)?;
    let before = src[..start].trim_end_matches([' ', '\t']);
    (before.is_empty() || before.ends_with(['\n', '\r', ';', '{', '}'])).then_some(start)
}

/// `src` with its comments (outside string literals) replaced by spaces, line breaks kept.
fn blank_comments(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = src.to_string();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                let end = src[i..].find('\n').map_or(b.len(), |k| i + k);
                out = blank_range(&out, i, end);
                i = end;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let end = src[i + 2..].find("*/").map_or(b.len(), |k| i + 2 + k + 2);
                out = blank_range(&out, i, end);
                i = end;
            }
            quote @ (b'"' | b'\'' | b'`') => {
                i += 1;
                while i < b.len() && b[i] != quote {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

/// Where a run of decorators and modifiers that ends at `end` starts, if there is one.
fn decorators_and_modifiers_start(src: &str, end: usize) -> Option<usize> {
    const MODIFIERS: [&str; 10] = [
        "async",
        "public",
        "private",
        "protected",
        "static",
        "readonly",
        "abstract",
        "override",
        "declare",
        "accessor",
    ];
    let bytes = src.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let mut i = end;
    let mut start = None;
    loop {
        while i > 0 && bytes[i - 1].is_ascii_whitespace() {
            i -= 1;
        }
        let word_end = i;
        while i > 0 && ident(bytes[i - 1]) {
            i -= 1;
        }
        if i < word_end && MODIFIERS.contains(&&src[i..word_end]) {
            start = Some(i);
            continue;
        }
        i = word_end;
        // a decorator: `@name`, `@a.b`, or either with a balanced argument list
        let mut j = i;
        if j > 0 && bytes[j - 1] == b')' {
            let mut depth = 0;
            loop {
                if j == 0 {
                    return start;
                }
                j -= 1;
                match bytes[j] {
                    b')' => depth += 1,
                    b'(' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            while j > 0 && bytes[j - 1].is_ascii_whitespace() {
                j -= 1;
            }
        }
        let name_end = j;
        while j > 0 && (ident(bytes[j - 1]) || bytes[j - 1] == b'.') {
            j -= 1;
        }
        if j < name_end && j > 0 && bytes[j - 1] == b'@' {
            i = j - 1;
            start = Some(i);
        } else {
            return start;
        }
    }
}

/// Blanks merge-conflict markers as the compiler's scanner skips them: a `<<<<<<<` or `>>>>>>>` line, and everything
/// from a `=======` (or `|||||||`) line to the next `>>>>>>>` (or `=======`) line. Markers count only at the start
/// of a line, outside comments, strings and template literals.
fn blank_conflict_markers(code: &str) -> String {
    let bytes = code.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    // brace depth at each open `${`
    let mut template_braces: Vec<usize> = Vec::new();
    let mut braces = 0usize;
    let mut in_template = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_template {
            match b {
                b'\\' => i += 1,
                b'`' => in_template = false,
                b'$' if bytes.get(i + 1) == Some(&b'{') => {
                    template_braces.push(braces);
                    braces += 1;
                    in_template = false;
                    i += 1;
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        let line_start = i == 0 || matches!(bytes[i - 1], b'\n' | b'\r');
        if line_start && is_conflict_marker(bytes, i) {
            let end = conflict_marker_end(bytes, i);
            for c in &mut out[i..end] {
                if !matches!(*c, b'\n' | b'\r') {
                    *c = b' ';
                }
            }
            i = end;
            continue;
        }
        match b {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i = code[i + 2..].find("*/").map_or(bytes.len(), |k| i + 2 + k + 2);
                continue;
            }
            b'"' | b'\'' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b && bytes[i] != b'\n' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'`' => in_template = true,
            b'{' => braces += 1,
            b'}' => {
                braces = braces.saturating_sub(1);
                if template_braces.last() == Some(&braces) {
                    template_braces.pop();
                    in_template = true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    String::from_utf8(out).expect("only ASCII bytes were replaced")
}

const CONFLICT_MARKER_LENGTH: usize = 7;

fn is_conflict_marker(bytes: &[u8], pos: usize) -> bool {
    let ch = bytes[pos];
    if !matches!(ch, b'<' | b'=' | b'>' | b'|') || pos + CONFLICT_MARKER_LENGTH >= bytes.len() {
        return false;
    }
    bytes[pos..pos + CONFLICT_MARKER_LENGTH].iter().all(|&c| c == ch)
        && (ch == b'=' || bytes[pos + CONFLICT_MARKER_LENGTH] == b' ')
}

fn conflict_marker_end(bytes: &[u8], mut pos: usize) -> usize {
    let ch = bytes[pos];
    if ch == b'<' || ch == b'>' {
        while pos < bytes.len() && !matches!(bytes[pos], b'\n' | b'\r') {
            pos += 1;
        }
        return pos;
    }
    while pos < bytes.len() {
        let c = bytes[pos];
        let line_start = pos == 0 || matches!(bytes[pos - 1], b'\n' | b'\r');
        if (c == b'=' || c == b'>') && c != ch && line_start && is_conflict_marker(bytes, pos) {
            break;
        }
        pos += 1;
    }
    pos
}

fn is_module_indicator(s: &Statement) -> bool {
    matches!(
        s,
        Statement::ImportDeclaration(_)
            | Statement::ExportAllDeclaration(_)
            | Statement::ExportDefaultDeclaration(_)
            | Statement::ExportDeclaration(_)
            | Statement::ExportFromDeclaration(_)
            | Statement::ExportNamedDeclaration(_)
            | Statement::TSExportAssignment(_)
            | Statement::TSNamespaceExportDeclaration(_)
    ) || matches!(s, Statement::TSImportEqualsDeclaration(d)
            if matches!(d.module_reference, TSModuleReference::ExternalModuleReference(_)))
}

/// TypeScript's operator precedence (`OperatorPrecedence` in the compiler).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Prec {
    Comma,
    Yield,
    Assignment,
    Conditional,
    LogicalOr,
    LogicalAnd,
    BitwiseOr,
    BitwiseXor,
    BitwiseAnd,
    Equality,
    Relational,
    Shift,
    Additive,
    Multiplicative,
    Exponentiation,
    Unary,
    Update,
    LeftHandSide,
    Member,
    Primary,
}

/// The edits that turn the source into the compiler's output.
struct Emit<'s, 'a> {
    src: &'s str,
    semantic: &'s Semantic<'a>,
    tsx: bool,
    /// Names used in decorators the repairs dropped, which keep their imports.
    decorator_names: &'s [String],
    deletions: Vec<(u32, u32)>,
    /// (position, priority at that position, span of the node the text belongs to, text)
    insertions: Vec<(u32, u8, Option<Span>, String)>,
    /// Import and export statements that survive.
    module_statements: usize,
}

impl<'s, 'a> Emit<'s, 'a> {
    fn new(src: &'s str, semantic: &'s Semantic<'a>, tsx: bool, decorator_names: &'s [String]) -> Self {
        Emit {
            src,
            semantic,
            tsx,
            decorator_names,
            deletions: Vec::new(),
            insertions: Vec::new(),
            module_statements: 0,
        }
    }

    fn delete(&mut self, span: Span) {
        if span.start < span.end {
            self.deletions.push((span.start, span.end));
        }
    }

    fn insert(&mut self, at: u32, owner: Span, text: &str) {
        self.insertions.push((at, 1, Some(owner), text.to_string()));
    }

    /// Ends a statement the printer terminates with a semicolon.
    fn terminate(&mut self, span: Span) {
        if !self.src[..span.end as usize].ends_with(';') {
            self.insertions.push((span.end, 0, Some(span), ";".to_string()));
        }
    }

    /// Deletes a trailing comma between `last` and `end`, which the printer drops from argument and parameter lists.
    fn delete_trailing_comma(&mut self, last: u32, end: u32) {
        self.delete_char(last, end, b',');
    }

    /// The source with the deletions and insertions applied.
    fn finish(mut self, is_module: bool) -> String {
        self.deletions.sort_unstable();
        let mut merged: Vec<(u32, u32)> = Vec::new();
        for (s, e) in self.deletions {
            match merged.last_mut() {
                Some(last) if s <= last.1 => last.1 = last.1.max(e),
                _ => merged.push((s, e)),
            }
        }
        let deleted = |span: Span| merged.iter().any(|&(s, e)| s <= span.start && span.end <= e);
        self.insertions.sort_by_key(|(at, priority, _, _)| (*at, *priority));
        let inserts: Vec<(u32, String)> = self
            .insertions
            .into_iter()
            .filter(|(_, _, owner, _)| !owner.is_some_and(deleted))
            .map(|(at, _, _, t)| (at, t))
            .collect();
        let mut out = String::with_capacity(self.src.len());
        let mut pos = 0u32;
        let mut next_insert = 0;
        let copy_until = |out: &mut String, pos: &mut u32, until: u32, next_insert: &mut usize| {
            while *next_insert < inserts.len() && inserts[*next_insert].0 <= until {
                let (at, text) = &inserts[*next_insert];
                if *at > *pos {
                    out.push_str(&self.src[*pos as usize..*at as usize]);
                    *pos = *at;
                }
                out.push_str(text);
                *next_insert += 1;
            }
            if until > *pos {
                out.push_str(&self.src[*pos as usize..until as usize]);
                *pos = until;
            }
        };
        for (s, e) in merged {
            copy_until(&mut out, &mut pos, s, &mut next_insert);
            // insertions inside a deleted range belong to nodes that are kept around it (rare); keep them in order
            while next_insert < inserts.len() && inserts[next_insert].0 < e {
                out.push_str(&inserts[next_insert].1);
                next_insert += 1;
            }
            pos = pos.max(e);
        }
        copy_until(&mut out, &mut pos, self.src.len() as u32, &mut next_insert);
        if is_module && self.module_statements == 0 {
            out.push_str("export {};");
        }
        out
    }

    fn text(&self, span: Span) -> &'s str {
        &self.src[span.start as usize..span.end as usize]
    }

    /// Position of the first `ch` in `start..end` outside comments.
    fn find_char(&self, start: u32, end: u32, ch: u8) -> Option<u32> {
        let bytes = self.src.as_bytes();
        let mut i = start as usize;
        while i < end as usize {
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
                while i < end as usize && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                i = self.src[i + 2..].find("*/").map_or(end as usize, |k| i + 2 + k + 2);
                continue;
            }
            if bytes[i] == ch {
                return Some(i as u32);
            }
            i += 1;
        }
        None
    }

    /// Deletes the given keywords where they stand as words in `start..end`, outside comments.
    fn delete_words(&mut self, start: u32, end: u32, words: &[&str]) {
        let bytes = self.src.as_bytes();
        let mut i = start as usize;
        let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80;
        while i < end as usize {
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
                while i < end as usize && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                i = self.src[i + 2..].find("*/").map_or(end as usize, |k| i + 2 + k + 2);
                continue;
            }
            if ident(bytes[i]) {
                let w = i;
                while i < end as usize && ident(bytes[i]) {
                    i += 1;
                }
                if words.contains(&&self.src[w..i]) {
                    self.delete(Span::new(w as u32, i as u32));
                }
                continue;
            }
            i += 1;
        }
    }

    /// Deletes the first `ch` in `start..end` outside comments.
    fn delete_char(&mut self, start: u32, end: u32, ch: u8) {
        if let Some(at) = self.find_char(start, end, ch) {
            self.delete(Span::new(at, at + 1));
        }
    }

    /// Deletes a whole statement, or the export statement around it.
    fn delete_declaration(&mut self, node: &AstNode<'a>, span: Span) {
        let parent = self.semantic.nodes().parent_kind(node.id());
        match parent {
            AstKind::ExportDeclaration(e) => self.delete(e.span),
            AstKind::ExportDefaultDeclaration(e) => self.delete(e.span),
            _ => self.delete(span),
        }
    }

    /// The deletions and insertions for one node.
    fn node(&mut self, node: &AstNode<'a>) {
        let nodes = self.semantic.nodes();
        match node.kind() {
            AstKind::TSTypeAnnotation(t) => self.delete(t.span),
            AstKind::TSTypeParameterDeclaration(t) => self.delete(t.span),
            AstKind::TSTypeParameterInstantiation(t) => self.delete(t.span),
            AstKind::TSAsExpression(e) => self.delete(Span::new(e.expression.span().end, e.span.end)),
            AstKind::TSSatisfiesExpression(e) => self.delete(Span::new(e.expression.span().end, e.span.end)),
            AstKind::TSTypeAssertion(e) => self.delete(Span::new(e.span.start, e.expression.span().start)),
            AstKind::TSNonNullExpression(e) => self.delete(Span::new(e.expression.span().end, e.span.end)),
            AstKind::TSInstantiationExpression(e) => {
                self.insert(e.span.start, e.span, "(");
                self.insert(e.expression.span().end, e.span, ")");
            }
            AstKind::ParenthesizedExpression(p) => {
                if !matches!(nodes.parent_kind(node.id()), AstKind::ParenthesizedExpression(_))
                    && is_assertion(skip_parens(&p.expression))
                {
                    self.unwrap_assertion_parens(node, &p.expression, p.span);
                }
            }
            AstKind::TSInterfaceDeclaration(d) => self.delete_declaration(node, d.span),
            AstKind::TSTypeAliasDeclaration(d) => self.delete_declaration(node, d.span),
            AstKind::TSNamespaceExportDeclaration(d) => self.delete(d.span),
            AstKind::TSExportAssignment(d) => self.delete(d.span),
            AstKind::TSImportEqualsDeclaration(d) => self.delete_declaration(node, d.span),
            AstKind::TSGlobalDeclaration(d) => self.delete_declaration(node, d.span),
            AstKind::TSExternalModuleDeclaration(d) => self.delete_declaration(node, d.span),
            AstKind::TSNamespaceDeclaration(d) => {
                if d.declare || !namespace_has_values(&d.body) {
                    self.delete_declaration(node, d.span);
                }
            }
            AstKind::TSEnumDeclaration(d) => {
                if d.declare {
                    self.delete_declaration(node, d.span);
                } else if d.r#const {
                    self.delete_words(d.span.start, d.id.span.start, &["const"]);
                }
            }
            AstKind::Function(f) => self.function(node, f),
            AstKind::CallExpression(c) => {
                if let Some(last) = c.arguments.last() {
                    self.delete_trailing_comma(last.span().end, c.span.end);
                }
            }
            AstKind::NewExpression(n) => {
                if let Some(last) = n.arguments.last() {
                    self.delete_trailing_comma(last.span().end, n.span.end);
                }
            }
            AstKind::FormalParameters(p) => {
                let last = p
                    .rest
                    .as_ref()
                    .map(|r| r.span.end)
                    .or(p.items.last().map(|i| i.span.end));
                if let Some(last) = last {
                    self.delete_trailing_comma(last, p.span.end);
                }
            }
            AstKind::JSXExpressionContainer(c) => {
                if matches!(c.expression, JSXExpression::EmptyExpression(_))
                    && !matches!(nodes.parent_kind(node.id()), AstKind::JSXAttribute(_))
                {
                    self.delete(c.span);
                }
            }
            AstKind::TSThisParameter(t) => {
                let parent = nodes.parent_node(node.id());
                let params_end = match parent.kind() {
                    AstKind::Function(f) => f.params.span.end,
                    _ => t.span.end,
                };
                let end = self
                    .find_char(t.span.end, params_end, b',')
                    .map_or(t.span.end, |c| c + 1);
                self.delete(Span::new(t.span.start, end));
            }
            AstKind::Class(c) => self.class(node, c),
            AstKind::MethodDefinition(m) => {
                if m.r#type == MethodDefinitionType::TSAbstractMethodDefinition || m.value.body.is_none() {
                    self.delete(m.span);
                } else {
                    let start = m.decorators.last().map_or(m.span.start, |d| d.span.end);
                    self.delete_words(
                        start,
                        m.key.span().start,
                        &["public", "private", "protected", "override"],
                    );
                    if m.optional {
                        self.delete_char(m.key.span().end, m.value.params.span.start, b'?');
                    }
                }
            }
            AstKind::PropertyDefinition(p) => {
                if p.declare || p.r#type == PropertyDefinitionType::TSAbstractPropertyDefinition {
                    self.delete(p.span);
                } else {
                    let start = p.decorators.last().map_or(p.span.start, |d| d.span.end);
                    self.delete_words(
                        start,
                        p.key.span().start,
                        &["public", "private", "protected", "override", "readonly"],
                    );
                    let end = p
                        .type_annotation
                        .as_ref()
                        .map(|t| t.span.start)
                        .or(p.value.as_ref().map(|v| v.span().start))
                        .unwrap_or(p.span.end);
                    if p.optional {
                        self.delete_char(p.key.span().end, end, b'?');
                    }
                    if p.definite {
                        self.delete_char(p.key.span().end, end, b'!');
                    }
                    self.terminate(p.span);
                }
            }
            AstKind::AccessorProperty(p) => {
                if p.r#type == AccessorPropertyType::TSAbstractAccessorProperty {
                    self.delete(p.span);
                } else {
                    let start = p.decorators.last().map_or(p.span.start, |d| d.span.end);
                    self.delete_words(
                        start,
                        p.key.span().start,
                        &["public", "private", "protected", "override"],
                    );
                    self.terminate(p.span);
                }
            }
            AstKind::TSIndexSignature(s) => {
                if matches!(nodes.parent_kind(node.id()), AstKind::ClassBody(_)) {
                    self.delete(s.span);
                }
            }
            AstKind::FormalParameter(p) => self.parameter(p),
            AstKind::VariableDeclarator(d) => {
                if d.definite {
                    let end = d.type_annotation.as_ref().map_or(d.span.end, |t| t.span.start);
                    self.delete_char(d.id.span().end, end, b'!');
                }
            }
            AstKind::VariableDeclaration(d) => {
                if d.declare {
                    self.delete_declaration(node, d.span);
                } else if !matches!(
                    nodes.parent_kind(node.id()),
                    AstKind::ForStatement(_) | AstKind::ForInStatement(_) | AstKind::ForOfStatement(_)
                ) {
                    self.terminate(d.span);
                }
            }
            AstKind::ExpressionStatement(s) => self.terminate(s.span),
            AstKind::ReturnStatement(s) => self.terminate(s.span),
            AstKind::ThrowStatement(s) => self.terminate(s.span),
            AstKind::BreakStatement(s) => self.terminate(s.span),
            AstKind::ContinueStatement(s) => self.terminate(s.span),
            AstKind::DebuggerStatement(s) => self.terminate(s.span),
            AstKind::DoWhileStatement(s) => self.terminate(s.span),
            AstKind::ImportDeclaration(d) => self.import(d),
            AstKind::ExportNamedDeclaration(d) => {
                let kept = d.export_kind.is_value()
                    && self.export_specifiers(
                        d.specifiers
                            .iter()
                            .map(|s| (s.span, s.export_kind.is_value(), Some(&s.local))),
                    );
                if kept {
                    self.module_statements += 1;
                    self.terminate(d.span);
                } else {
                    self.delete(d.span);
                }
            }
            AstKind::ExportFromDeclaration(d) => {
                let kept = d.export_kind.is_value()
                    && self.export_specifiers(d.specifiers.iter().map(|s| (s.span, s.export_kind.is_value(), None)));
                if kept {
                    self.module_statements += 1;
                    self.terminate(d.span);
                } else {
                    self.delete(d.span);
                }
            }
            AstKind::ExportAllDeclaration(d) => {
                if d.export_kind.is_value() {
                    self.module_statements += 1;
                    self.terminate(d.span);
                } else {
                    self.delete(d.span);
                }
            }
            AstKind::ExportDeclaration(d) => {
                if declaration_has_value(&d.declaration) {
                    self.module_statements += 1;
                }
            }
            AstKind::ExportDefaultDeclaration(d) => match &d.declaration {
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                    if f.body.is_some() && !f.declare {
                        self.module_statements += 1;
                    }
                }
                ExportDefaultDeclarationKind::ClassDeclaration(c) => {
                    if !c.declare {
                        self.module_statements += 1;
                    }
                }
                _ => {
                    if self.default_export_is_value(d.declaration.to_expression()) {
                        self.module_statements += 1;
                        self.terminate(d.span);
                    } else {
                        self.delete(d.span);
                    }
                }
            },
            _ => {}
        }
    }

    /// An overload or an ambient function goes.
    fn function(&mut self, node: &AstNode<'a>, f: &Function<'a>) {
        if f.declare || f.body.is_none() {
            let parent = self.semantic.nodes().parent_kind(node.id());
            match parent {
                AstKind::MethodDefinition(_) => {}
                _ => self.delete_declaration(node, f.span),
            }
        }
    }

    /// An ambient class goes; `abstract` and `implements ...` go from the others.
    fn class(&mut self, node: &AstNode<'a>, c: &Class<'a>) {
        if c.declare {
            self.delete_declaration(node, c.span);
            return;
        }
        if c.r#abstract {
            let start = c.decorators.last().map_or(c.span.start, |d| d.span.end);
            let end = c.id.as_ref().map_or(c.body.span.start, |id| id.span.start);
            self.delete_words(start, end, &["abstract"]);
        }
        if let (Some(first), Some(last)) = (c.implements.first(), c.implements.last()) {
            let from = c
                .heritage
                .as_ref()
                .map(|h| h.span().end)
                .or(c.type_parameters.as_ref().map(|t| t.span.end))
                .or(c.id.as_ref().map(|id| id.span.end))
                .unwrap_or(c.span.start);
            if let Some(k) = self.src[from as usize..first.span.start as usize].rfind("implements") {
                self.delete(Span::new(from + k as u32, last.span.end));
            }
        }
        self.parameter_properties(c);
    }

    /// `constructor(private x)`: the compiler declares the field at the top of the class and assigns it in the
    /// constructor, after the `super(...)` call if there is one.
    fn parameter_properties(&mut self, c: &Class<'a>) {
        let Some(ctor) = c.body.body.iter().find_map(|e| match e {
            ClassElement::MethodDefinition(m) if m.kind == MethodDefinitionKind::Constructor => Some(m),
            _ => None,
        }) else {
            return;
        };
        let Some(body) = &ctor.value.body else { return };
        let names: Vec<&str> = ctor
            .value
            .params
            .items
            .iter()
            .filter(|p| p.accessibility.is_some() || p.readonly || p.r#override)
            .map(|p| self.text(p.pattern.span()))
            .collect();
        if names.is_empty() {
            return;
        }
        let fields: String = names.iter().map(|n| format!("{n};")).collect();
        self.insert(c.body.span.start + 1, c.body.span, &fields);
        let super_call = body.statements.iter().find(|s| {
            matches!(s, Statement::ExpressionStatement(e)
                if matches!(&e.expression, Expression::CallExpression(call) if matches!(call.callee, Expression::Super(_))))
        });
        let at = match super_call {
            Some(s) => s.span().end,
            None => body.directives.last().map_or(body.span.start + 1, |d| d.span.end),
        };
        let assignments: String = names.iter().map(|n| format!("this.{n}={n};")).collect();
        self.insert(at, body.span, &assignments);
    }

    /// Parameter-property modifiers and the `?` of an optional parameter go.
    fn parameter(&mut self, p: &FormalParameter<'a>) {
        let start = p.decorators.last().map_or(p.span.start, |d| d.span.end);
        if p.accessibility.is_some() || p.readonly || p.r#override {
            self.delete_words(
                start,
                p.pattern.span().start,
                &["public", "private", "protected", "readonly", "override"],
            );
        }
        if p.optional {
            let end = p
                .type_annotation
                .as_ref()
                .map(|t| t.span.start)
                .or(p.initializer.as_ref().map(|i| i.span().start))
                .unwrap_or(p.span.end);
            self.delete_char(p.pattern.span().end, end, b'?');
        }
    }

    /// Is this import binding referenced as a value anywhere in the file?
    /// (In a TSX file with JSX, `React` counts as used: the compiler's JSX factory refers to it.)
    fn used_as_value(&self, local: &BindingIdentifier<'a>) -> bool {
        let scoping = self.semantic.scoping();
        let Some(symbol) = local.symbol_id.get() else {
            return true;
        };
        if self.decorator_names.iter().any(|n| n == local.name.as_str()) {
            return true;
        }
        if self.tsx && local.name == "React" && self.has_jsx() {
            return true;
        }
        scoping.get_resolved_references(symbol).any(|r| {
            let flags = r.flags();
            (flags.is_read() || flags.is_write()) && !flags.is_value_as_type()
        })
    }

    fn has_jsx(&self) -> bool {
        self.semantic
            .nodes()
            .iter()
            .any(|n| matches!(n.kind(), AstKind::JSXElement(_) | AstKind::JSXFragment(_)))
    }

    /// The compiler drops type-only imports and unused bindings, and the whole import if none is left.
    fn import(&mut self, d: &ImportDeclaration<'a>) {
        if d.import_kind.is_type() {
            self.delete(d.span);
            return;
        }
        let Some(specifiers) = &d.specifiers else {
            self.module_statements += 1;
            self.terminate(d.span);
            return;
        };
        let mut default = None;
        let mut namespace = None;
        let mut named = Vec::new();
        for s in specifiers {
            match s {
                ImportDeclarationSpecifier::ImportDefaultSpecifier(x) => {
                    if self.used_as_value(&x.local) {
                        default = Some(self.text(x.span));
                    }
                }
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(x) => {
                    if self.used_as_value(&x.local) {
                        namespace = Some(self.text(x.span));
                    }
                }
                ImportDeclarationSpecifier::ImportSpecifier(x) => {
                    if x.import_kind.is_value() && self.used_as_value(&x.local) {
                        named.push(self.text(x.span));
                    }
                }
            }
        }
        if default.is_none() && namespace.is_none() && named.is_empty() {
            self.delete(d.span);
            return;
        }
        let mut clause: Vec<String> = default.into_iter().chain(namespace).map(str::to_string).collect();
        if !named.is_empty() {
            let last_named = specifiers.iter().rev().find_map(|s| match s {
                ImportDeclarationSpecifier::ImportSpecifier(x) => Some(x.span.end),
                _ => None,
            });
            let close = last_named.and_then(|e| self.find_char(e, d.source.span.start, b'}'));
            let trailing = match (last_named, close) {
                (Some(e), Some(c)) => self.find_char(e, c, b',').is_some(),
                _ => false,
            };
            let list = named.join(",");
            clause.push(if trailing {
                format!("{{{list},}}")
            } else {
                format!("{{{list}}}")
            });
        }
        let rest = self
            .text(Span::new(d.source.span.start, d.span.end))
            .trim_end_matches(';');
        let text = format!("import {} from {rest};", clause.join(","));
        self.delete(d.span);
        // replaces the declaration, so it is not dropped with it
        self.insertions.push((d.span.start, 1, None, text));
        self.module_statements += 1;
    }

    /// Elides the specifiers TypeScript removes; returns whether any are left.
    fn export_specifiers<'n>(
        &mut self,
        specifiers: impl Iterator<Item = (Span, bool, Option<&'n ModuleExportName<'a>>)>,
    ) -> bool
    where
        'a: 'n,
    {
        let mut kept = 0;
        let mut removed = Vec::new();
        for (span, value_kind, local) in specifiers {
            let is_type = !value_kind || local.is_some_and(|l| self.refers_to_type(l));
            if is_type {
                removed.push(span);
            } else {
                kept += 1;
            }
        }
        for span in removed {
            let end = self
                .find_char(span.end, self.src.len() as u32, b',')
                .filter(|&c| self.src[span.end as usize..c as usize].trim().is_empty());
            self.delete(Span::new(span.start, end.map_or(span.end, |c| c + 1)));
        }
        kept > 0
    }

    /// Does an exported name refer to a type declared in this file (interface or type alias)?
    fn refers_to_type(&self, name: &ModuleExportName<'a>) -> bool {
        let ModuleExportName::IdentifierReference(id) = name else {
            return false;
        };
        let scoping = self.semantic.scoping();
        let Some(reference) = id.reference_id.get() else {
            return false;
        };
        let Some(symbol) = scoping.get_reference(reference).symbol_id() else {
            return false;
        };
        let flags = scoping.symbol_flags(symbol);
        flags.intersects(SymbolFlags::Type) && !flags.intersects(SymbolFlags::Value)
    }

    /// `export default Name` of a local type is dropped.
    fn default_export_is_value(&self, e: &Expression<'a>) -> bool {
        match e {
            Expression::Identifier(id) => {
                let scoping = self.semantic.scoping();
                let symbol = id.reference_id.get().and_then(|r| scoping.get_reference(r).symbol_id());
                symbol.is_none_or(|s| {
                    let flags = scoping.symbol_flags(s);
                    !(flags.intersects(SymbolFlags::Type) && !flags.intersects(SymbolFlags::Value))
                })
            }
            _ => true,
        }
    }

    /// Parentheses around a type assertion: the compiler drops them, then adds them back where the operator
    /// precedence of the surrounding expression needs them.
    fn unwrap_assertion_parens(&mut self, node: &AstNode<'a>, inner: &Expression<'a>, span: Span) {
        let parent = self.semantic.nodes().parent_kind(node.id());
        // every pair of parentheses in the chain goes; the outermost comes back if needed
        if !needs_parens(parent, span, strip_assertions(inner)) {
            self.delete_parens(span);
        }
        let mut e = inner;
        while let Expression::ParenthesizedExpression(p) = e {
            self.delete_parens(p.span);
            e = &p.expression;
        }
    }

    fn delete_parens(&mut self, span: Span) {
        self.delete(Span::new(span.start, span.start + 1));
        self.delete(Span::new(span.end - 1, span.end));
    }
}

fn namespace_has_values(body: &TSNamespaceDeclarationBody) -> bool {
    match body {
        TSNamespaceDeclarationBody::TSModuleBlock(b) => b.body.iter().any(statement_has_value),
        TSNamespaceDeclarationBody::TSNamespaceDeclaration(n) => !n.declare && namespace_has_values(&n.body),
    }
}

fn statement_has_value(s: &Statement) -> bool {
    match s {
        Statement::TSInterfaceDeclaration(_) | Statement::TSTypeAliasDeclaration(_) => false,
        Statement::TSNamespaceDeclaration(n) => !n.declare && namespace_has_values(&n.body),
        Statement::TSImportEqualsDeclaration(_) => true,
        Statement::ExportDeclaration(e) => declaration_has_value(&e.declaration),
        _ => true,
    }
}

fn declaration_has_value(d: &Declaration) -> bool {
    match d {
        Declaration::VariableDeclaration(v) => !v.declare,
        Declaration::FunctionDeclaration(f) => !f.declare && f.body.is_some(),
        Declaration::ClassDeclaration(c) => !c.declare,
        Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_) => false,
        Declaration::TSEnumDeclaration(e) => !e.declare,
        Declaration::TSNamespaceDeclaration(n) => !n.declare && namespace_has_values(&n.body),
        Declaration::TSGlobalDeclaration(_) | Declaration::TSExternalModuleDeclaration(_) => false,
        Declaration::TSImportEqualsDeclaration(_) => false,
    }
}

fn skip_parens<'b, 'a>(mut e: &'b Expression<'a>) -> &'b Expression<'a> {
    while let Expression::ParenthesizedExpression(p) = e {
        e = &p.expression;
    }
    e
}

fn is_assertion(e: &Expression) -> bool {
    matches!(
        e,
        Expression::TSAsExpression(_) | Expression::TSSatisfiesExpression(_) | Expression::TSTypeAssertion(_)
    )
}

/// The expression left once the parentheses and assertions the compiler removes are gone.
fn strip_assertions<'b, 'a>(mut e: &'b Expression<'a>) -> &'b Expression<'a> {
    loop {
        e = match e {
            Expression::ParenthesizedExpression(p) if is_assertion(skip_parens(&p.expression)) => &p.expression,
            Expression::TSAsExpression(x) => &x.expression,
            Expression::TSSatisfiesExpression(x) => &x.expression,
            Expression::TSTypeAssertion(x) => &x.expression,
            Expression::TSNonNullExpression(x) => &x.expression,
            _ => return e,
        }
    }
}

fn precedence(e: &Expression) -> Prec {
    match e {
        Expression::SequenceExpression(_) => Prec::Comma,
        Expression::YieldExpression(_) => Prec::Yield,
        Expression::AssignmentExpression(_) => Prec::Assignment,
        Expression::ConditionalExpression(_) => Prec::Conditional,
        Expression::LogicalExpression(l) => match l.operator {
            LogicalOperator::Coalesce => Prec::Conditional,
            LogicalOperator::Or => Prec::LogicalOr,
            LogicalOperator::And => Prec::LogicalAnd,
        },
        Expression::BinaryExpression(b) => binary_precedence(b.operator),
        Expression::PrivateInExpression(_) => Prec::Relational,
        Expression::UnaryExpression(_) | Expression::AwaitExpression(_) | Expression::TSTypeAssertion(_) => Prec::Unary,
        Expression::UpdateExpression(u) => {
            if u.prefix {
                Prec::Unary
            } else {
                Prec::Update
            }
        }
        Expression::CallExpression(_) => Prec::LeftHandSide,
        Expression::NewExpression(n) => {
            if n.arguments.is_empty() && !has_parens_after_callee(n) {
                Prec::LeftHandSide
            } else {
                Prec::Member
            }
        }
        Expression::TaggedTemplateExpression(_)
        | Expression::StaticMemberExpression(_)
        | Expression::ComputedMemberExpression(_)
        | Expression::PrivateFieldExpression(_)
        | Expression::ChainExpression(_) => Prec::Member,
        Expression::TSAsExpression(_) | Expression::TSSatisfiesExpression(_) => Prec::Relational,
        Expression::TSNonNullExpression(x) => precedence(&x.expression),
        _ => Prec::Primary,
    }
}

/// `new X()` rather than `new X`.
fn has_parens_after_callee(n: &NewExpression) -> bool {
    n.span.end > n.callee.span().end && n.type_arguments.as_ref().is_none_or(|t| n.span.end > t.span.end)
}

fn binary_precedence(op: BinaryOperator) -> Prec {
    use BinaryOperator::*;
    match op {
        BitwiseOR => Prec::BitwiseOr,
        BitwiseXOR => Prec::BitwiseXor,
        BitwiseAnd => Prec::BitwiseAnd,
        Equality | Inequality | StrictEquality | StrictInequality => Prec::Equality,
        LessThan | GreaterThan | LessEqualThan | GreaterEqualThan | Instanceof | In => Prec::Relational,
        ShiftLeft | ShiftRight | ShiftRightZeroFill => Prec::Shift,
        Addition | Subtraction => Prec::Additive,
        Multiplication | Division | Remainder => Prec::Multiplicative,
        Exponential => Prec::Exponentiation,
    }
}

fn is_left_hand_side(e: &Expression) -> bool {
    precedence(e) >= Prec::LeftHandSide
}

/// Would TypeScript's parenthesizer put parentheses back around `inner` at the position of `span` in `parent`?
fn needs_parens(parent: AstKind, span: Span, inner: &Expression) -> bool {
    let prec = precedence(inner);
    let is_chain = matches!(inner, Expression::ChainExpression(_));
    match parent {
        AstKind::StaticMemberExpression(m) if m.object.span() == span => {
            !is_left_hand_side(inner) || is_chain || is_new_without_args(inner)
        }
        AstKind::ComputedMemberExpression(m) if m.object.span() == span => {
            !is_left_hand_side(inner) || is_chain || is_new_without_args(inner)
        }
        AstKind::PrivateFieldExpression(m) if m.object.span() == span => {
            !is_left_hand_side(inner) || is_chain || is_new_without_args(inner)
        }
        AstKind::CallExpression(c) if c.callee.span() == span => {
            !is_left_hand_side(inner) || is_chain || is_new_without_args(inner)
        }
        AstKind::TaggedTemplateExpression(t) if t.tag.span() == span => {
            !is_left_hand_side(inner) || is_chain || is_new_without_args(inner)
        }
        AstKind::NewExpression(n) if n.callee.span() == span => {
            matches!(leftmost(inner), Expression::CallExpression(_)) || !is_left_hand_side(inner) || is_chain
        }
        AstKind::UnaryExpression(_) | AstKind::AwaitExpression(_) => prec < Prec::Unary,
        AstKind::UpdateExpression(_) => !is_left_hand_side(inner),
        AstKind::BinaryExpression(b) => binary_operand_needs_parens(
            binary_precedence(b.operator),
            b.operator == BinaryOperator::Exponential,
            b.left.span() == span,
            inner,
            Some(b.operator),
        ),
        AstKind::LogicalExpression(l) => {
            let p = match l.operator {
                LogicalOperator::Coalesce => Prec::Conditional,
                LogicalOperator::Or => Prec::LogicalOr,
                LogicalOperator::And => Prec::LogicalAnd,
            };
            binary_operand_needs_parens(p, false, l.left.span() == span, inner, None)
        }
        AstKind::AssignmentExpression(a) => {
            if a.right.span() == span {
                prec < Prec::Assignment && !matches!(inner, Expression::YieldExpression(_))
            } else {
                !is_left_hand_side(inner)
            }
        }
        AstKind::ConditionalExpression(c) => {
            if c.test.span() == span {
                prec <= Prec::Conditional
            } else {
                prec == Prec::Comma
            }
        }
        AstKind::ArrowFunctionExpression(_) => {
            prec == Prec::Comma || matches!(leftmost(inner), Expression::ObjectExpression(_))
        }
        AstKind::ExpressionStatement(_) => {
            matches!(
                leftmost(inner),
                Expression::ObjectExpression(_) | Expression::FunctionExpression(_) | Expression::ClassExpression(_)
            )
        }
        AstKind::ComputedMemberExpression(_) | AstKind::JSXExpressionContainer(_) => false,
        _ => prec == Prec::Comma,
    }
}

fn is_new_without_args(e: &Expression) -> bool {
    matches!(e, Expression::NewExpression(n) if n.arguments.is_empty() && !has_parens_after_callee(n))
}

/// The expression a printed expression starts with.
fn leftmost<'b, 'a>(mut e: &'b Expression<'a>) -> &'b Expression<'a> {
    loop {
        e = match e {
            Expression::CallExpression(c) => &c.callee,
            Expression::StaticMemberExpression(m) => &m.object,
            Expression::ComputedMemberExpression(m) => &m.object,
            Expression::PrivateFieldExpression(m) => &m.object,
            Expression::TaggedTemplateExpression(t) => &t.tag,
            Expression::BinaryExpression(b) => &b.left,
            Expression::LogicalExpression(l) => &l.left,
            Expression::ConditionalExpression(c) => &c.test,
            Expression::SequenceExpression(s) => match s.expressions.first() {
                Some(x) => x,
                None => return e,
            },
            Expression::UpdateExpression(u) if !u.prefix => return e,
            Expression::TSAsExpression(x) => &x.expression,
            Expression::TSSatisfiesExpression(x) => &x.expression,
            Expression::TSNonNullExpression(x) => &x.expression,
            _ => return e,
        }
    }
}

/// TypeScript's `binaryOperandNeedsParentheses`.
fn binary_operand_needs_parens(
    op_prec: Prec,
    right_assoc: bool,
    is_left: bool,
    inner: &Expression,
    op: Option<BinaryOperator>,
) -> bool {
    if !is_left && matches!(inner, Expression::ArrowFunctionExpression(_)) && op_prec > Prec::Assignment {
        return true;
    }
    let prec = precedence(inner);
    match prec.cmp(&op_prec) {
        std::cmp::Ordering::Less => !(!is_left && right_assoc && matches!(inner, Expression::YieldExpression(_))),
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Equal => {
            if is_left {
                return right_assoc;
            }
            // x*(a*b) and the like need none: the operator is associative
            if let (Expression::BinaryExpression(b), Some(op)) = (inner, op)
                && b.operator == op
                && matches!(
                    op,
                    BinaryOperator::Multiplication
                        | BinaryOperator::BitwiseOR
                        | BinaryOperator::BitwiseAnd
                        | BinaryOperator::BitwiseXOR
                )
            {
                return false;
            }
            // a right-associative operand needs none (x/(a**b) -> x/a**b), a left-associative one does
            let inner_right_assoc = matches!(inner, Expression::BinaryExpression(b) if b.operator == BinaryOperator::Exponential)
                || matches!(
                    inner,
                    Expression::AssignmentExpression(_)
                        | Expression::ConditionalExpression(_)
                        | Expression::YieldExpression(_)
                        | Expression::UnaryExpression(_)
                        | Expression::AwaitExpression(_)
                );
            !inner_right_assoc
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_jsx() {
        assert_eq!(open_jsx_at_end("<A b={c}", true), Some(OpenJsx::Attributes));
        assert_eq!(
            open_jsx_at_end("<A b=\"x>\">\n  <B />\n  {d < e}", true),
            Some(OpenJsx::Children("A".into()))
        );
        assert_eq!(
            open_jsx_at_end("<>\n  <B>text</B>", true),
            Some(OpenJsx::Children(String::new()))
        );
        assert_eq!(open_jsx_at_end("<A></A>", true), None);
        assert_eq!(open_jsx_at_end("a < b", true), None);
        assert_eq!(open_jsx_at_end("<A b={c}", false), None);
    }

    /// Checks `type_only` on one pair against the compiler's verdict (from `tools/ts-strip-types.mjs`).
    fn check(tsx: bool, old: &str, new: &str, compiler: bool) {
        let pairs = [(old.to_string(), new.to_string())];
        assert_eq!(type_only(&pairs, tsx), compiler, "old: {old:?}, new: {new:?}");
    }

    #[test]
    fn closing_tags() {
        check(
            true,
            "  {label}\n  </span>\n</Button>",
            "  {label as string}\n  </span>\n</Button>",
            true,
        );
    }

    #[test]
    fn closing_tags_value() {
        check(
            true,
            "  {label}\n  </span>\n</Button>",
            "  {title}\n  </span>\n</Button>",
            false,
        );
    }

    #[test]
    fn closing_tag_paren() {
        check(true, "    </div>\n  )}\n</section>", "    </div>\n</section>", true);
    }

    #[test]
    fn self_closing_regex() {
        check(true, "      />\n    )}\n  </div>", "      />\n  </div>", true);
    }

    #[test]
    fn jsx_attrs_at_end() {
        check(
            true,
            "<Panel\n  title={title}\n  onClose={() => close(id as string)}",
            "<Panel\n  title={title}\n  onClose={() => close(id)}",
            true,
        );
    }

    #[test]
    fn jsx_attrs_at_end_value() {
        check(
            true,
            "<Panel\n  title={title}\n  onClose={() => close(id)}",
            "<Panel\n  title={name}\n  onClose={() => close(id)}",
            false,
        );
    }

    #[test]
    fn jsx_children_at_end() {
        check(
            true,
            "<div className=\"a\">\n  {items.map((i: Item) => i.name)}",
            "<div className=\"a\">\n  {items.map((i) => i.name)}",
            true,
        );
    }

    #[test]
    fn jsx_text_at_end() {
        check(
            true,
            "<li>\n  <a href=\"/x\">\n    <i className=\"icon\"></i> Overview",
            "<li>\n  <a href=\"/x\">\n    <i className=\"icon\"></i> Summary",
            false,
        );
    }

    #[test]
    fn adjacent_jsx() {
        check(
            true,
            "<p>A</p>\n<ul>{xs.map((x: string) => <li>{x}</li>)}</ul>",
            "<p>A</p>\n<ul>{xs.map((x) => <li>{x}</li>)}</ul>",
            true,
        );
    }

    #[test]
    fn field_instantiation() {
        check(
            false,
            "  private queue: Array<() => Promise<any>> = [];",
            "  private queue: Array<() => Promise<unknown>> = [];",
            true,
        );
    }

    #[test]
    fn field_instantiation_value() {
        check(
            false,
            "  private queue: Array<() => Promise<any>> = [];",
            "  private queue: Array<() => Promise<any>> = [1];",
            false,
        );
    }

    #[test]
    fn object_type_members() {
        check(
            false,
            "  options?: {\n    retries?: number;\n    delay: number;\n  };\n}",
            "  options?: {\n    retries?: number;\n    delay?: number;\n  };\n}",
            true,
        );
    }

    #[test]
    fn method_fragment() {
        check(
            false,
            "  async load(id: string): Promise<Item> {\n    const res = await fetch(url);\n    if (!res.ok) return null;\n    return res.json();\n  }",
            "  async load(id: string): Promise<Item | null> {\n    const res = await fetch(url);\n    if (!res.ok) return null;\n    return res.json();\n  }",
            false,
        );
    }

    #[test]
    fn method_fragment_value() {
        check(
            false,
            "  async load(id: string): Promise<Item> {\n    const res = await fetch(url);\n    if (!res.ok) return null;\n    return res.json();\n  }",
            "  async load(id: string): Promise<Item> {\n    const res = await fetch(url);\n    if (!res.ok) return undefined;\n    return res.json();\n  }",
            false,
        );
    }

    #[test]
    fn parameter_fragment() {
        check(
            false,
            "  debug(event: string, meta?: Record<string, unknown>): void {\n    log(event, meta);\n  },",
            "  debug(event: string, meta?: Record<string, Value>): void {\n    log(event, meta);\n  },",
            true,
        );
    }

    #[test]
    fn bodiless_method_binding() {
        check(
            false,
            "    reset(): void {\n      setState(store, {\n        id: null,\n        title: \"\",\n      });\n    },",
            "    reset(): void {\n      setState(store, {\n        id: null,\n        title: \"\",\n        saved: false,\n      });\n    },",
            true,
        );
    }

    #[test]
    fn decorators_with_comment() {
        check(
            false,
            "  @Get(':id')\n  @UseGuards(AuthGuard) // signed-in users only\n  @ApiOperation({ summary: 'Get one' })",
            "  @Get(':id')\n  @ApiOperation({ summary: 'Get one' })",
            true,
        );
    }

    #[test]
    fn decorator_in_arguments() {
        check(
            false,
            "  async get(@Param('id') id: string): Promise<{ ok: boolean }> {",
            "  async get(@Param('id', ParseIdPipe) id: string): Promise<{ ok: boolean }> {",
            true,
        );
    }

    #[test]
    fn unterminated_comment() {
        check(
            false,
            "type A = {\n  /** The id. */\n  id: string;\n  /**",
            "type A = {\n  /**",
            true,
        );
    }

    #[test]
    fn css_numbers() {
        check(
            false,
            "  .btn {\n    /* old note */\n    width: 32px;\n  }",
            "  .btn {\n    /* new note */\n    width: 32px;\n  }",
            true,
        );
    }

    #[test]
    fn css_numbers_value() {
        check(
            false,
            "  .btn {\n    width: 32px;\n  }",
            "  .btn {\n    width: 16px;\n  }",
            false,
        );
    }

    #[test]
    fn unterminated_string() {
        check(
            false,
            "a = b;\nit's done\nc = d as T;",
            "a = b;\nit's done\nc = d;",
            true,
        );
    }

    #[test]
    fn unterminated_string_value() {
        check(false, "a = b;\nit's done\nc = d;", "a = b;\nit's done\nc = e;", false);
    }

    #[test]
    fn function_without_parameters() {
        check(
            false,
            " * Callers share this function so an\n * update(x as T)",
            " * Callers share this function so an\n * update(x)",
            true,
        );
    }

    #[test]
    fn const_without_declaration() {
        check(
            false,
            "    [a, b as B]\n  ] as const)(",
            "    [a, b]\n  ] as const)(",
            true,
        );
    }

    #[test]
    fn conditional_type_missing() {
        check(
            false,
            "export const f = <T extends Record<string, any>>(",
            "export const f = <T extends Record<string, unknown>>(",
            true,
        );
    }

    #[test]
    fn extra_paren_in_declaration() {
        check(
            false,
            "  const [a] = await page.find(\"input\"));",
            "  const [a] = await page.find(\"input\");",
            true,
        );
    }

    #[test]
    fn default_label() {
        check(
            false,
            "    default:\n      return steps[0];\n  }\n}",
            "    default:\n      return steps[0] as Step;\n  }\n}",
            true,
        );
    }

    #[test]
    fn binary_operator_start() {
        check(
            false,
            " 6. Review is opt-in for `plan` alone.",
            " * 6. Review is opt-in for `plan` alone.",
            false,
        );
    }
}
