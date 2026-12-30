//! The reader's tokens and the page's, held to one table (`IDE.1`'s fifth
//! slice; `docs/SPEC.md` section 7.8). The page's editor walks a text's
//! tokens by its own writing of the language's rule, `lexWalk` in
//! `web/index.template.html`: where a line begun by Enter stands, which
//! parenthesis a caret stands beside and whether a quote typed is written
//! with its pair all lean on it, and it is the reader's rule written a
//! second time, in another language. Until the module hands the page the
//! reader's own tokens at their places (`IDE.2`, over Frazaro's `PORT.15`),
//! the two are held to each other here: the page keeps a table, `LEXED`, a
//! row a text with its tokens written out, and requires its walk to write
//! each row (the loop oracle's `editor` case); this test reads the same
//! table from the page's own file and requires `vla-lang`'s reader to read
//! each row so. A token the language gains is a row there, and both sides
//! fail until both read it.
//!
//! A row's tokens are words parted by a space, each its kind, the line it
//! begins on, a colon and the index among the text's characters where it
//! begins, and for all but a parenthesis a dash and the index where it
//! ends: `(` and `)`, `w` a word, `n` a word the language reads as a number
//! and `t` one it calls a truth value (`IDE.2`'s first slice, by which the
//! page colors a constant), `s` a text, raw or not, `q` a text that never
//! closes, `u` a raw text that never closes, and `c` a comment, which the
//! reader tells no one. What is held: every character of the text is a
//! token's, a comment's or the space between them; each token begins on the
//! line the row says; [`tokenize`] gives the row's tokens in order, each on
//! its line, a word its characters and a text what stands between its
//! quotes; [`list_heads`] gives each parenthesis a word follows, at its
//! place; and each word is the kind the language itself says it is, asked of
//! its `define`, which refuses a number and a truth value by name. Compiled
//! for the tests alone; it reads the repository beside the crate at run time
//! and stands down by name where a package has none.

use crate::repository;
use vla_lang::expand::Expander;
use vla_lang::reader::{list_heads, read_forms, tokenize};

/// The line the page's table begins on, and the one it ends on.
const BEGINS: &str = "var LEXED = [";
const ENDS: &str = "];";

/// The rows the page held when this was written: the table may grow, and a
/// read that finds fewer has lost its place in the file.
const ROWS_AT_LEAST: usize = 44;

/// One token of a row: its kind, the line it begins on, and the indexes
/// among the text's characters where it begins and where it ends.
struct Said {
    kind: char,
    line: u32,
    from: usize,
    to: usize,
}

/// The double-quoted texts of one line of the table, each with the escapes
/// the table allows read: a quote, a backslash, a line feed, a carriage
/// return and a tab.
fn texts_of(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '"' {
            i += 1;
            continue;
        }
        let mut text = String::new();
        i += 1;
        loop {
            assert!(
                i < chars.len(),
                "a text of the table's does not close: {line}"
            );
            let c = chars[i];
            i += 1;
            if c == '"' {
                break;
            }
            if c != '\\' {
                text.push(c);
                continue;
            }
            assert!(
                i < chars.len(),
                "a row of the table's ends at a backslash: {line}"
            );
            text.push(match chars[i] {
                '"' => '"',
                '\\' => '\\',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => panic!("the table writes no escape of {other:?}: {line}"),
            });
            i += 1;
        }
        out.push(text);
    }
    out
}

/// The table's rows, each a text, its tokens as written and what it shows.
fn rows_of(page: &str) -> Vec<[String; 3]> {
    let mut lines = page.lines().skip_while(|line| line.trim() != BEGINS);
    assert!(lines.next().is_some(), "the page holds no line {BEGINS:?}");
    let mut rows = Vec::new();
    for line in lines {
        if line.trim() == ENDS {
            return rows;
        }
        let texts = texts_of(line);
        let row: [String; 3] = texts.try_into().unwrap_or_else(|texts: Vec<String>| {
            panic!(
                "a row of the table's is three texts, where this holds {}: {line}",
                texts.len()
            )
        });
        rows.push(row);
    }
    panic!("the page's table never ends on a line {ENDS:?}");
}

/// A row's tokens read from the words that write them.
fn said_of(words: &str, row: &str) -> Vec<Said> {
    let number = |digits: &str| -> usize {
        digits
            .parse()
            .unwrap_or_else(|_| panic!("{digits:?} is no number in the tokens of {row:?}"))
    };
    words
        .split_whitespace()
        .map(|word| {
            let kind = word.chars().next().unwrap_or(' ');
            assert!(
                "()wntsquc".contains(kind),
                "{word:?} names no kind of token in the tokens of {row:?}"
            );
            let (line, span) = word[1..]
                .split_once(':')
                .unwrap_or_else(|| panic!("{word:?} has no colon in the tokens of {row:?}"));
            let (from, to) = match span.split_once('-') {
                Some((from, to)) => (number(from), number(to)),
                None => (number(span), number(span) + 1),
            };
            assert_eq!(
                span.contains('-'),
                kind != '(' && kind != ')',
                "{word:?}: a parenthesis alone is written with no end, in the tokens of {row:?}"
            );
            Said {
                kind,
                line: number(line) as u32,
                from,
                to,
            }
        })
        .collect()
}

/// What the language says a word is: `n`, a number; `t`, a truth value; or
/// `w`, any other word. Asked of the language's own `define`, which refuses
/// a word it keeps for itself by saying what the word is, the one place the
/// pinned language says so in words; the rule itself is written nowhere
/// here, so that the page's writing of it is held to the language's.
fn word_kind(word: &str) -> char {
    let Ok(forms) = read_forms(&format!("(define {word} 1)")) else {
        return 'w';
    };
    let Some(form) = forms.first() else {
        return 'w';
    };
    let mut ex = Expander::new();
    let refusal = match ex.define(form) {
        Err(refusal) => Some(refusal),
        Ok(true) => None,
        Ok(false) => ex.expand(form, 0).err(),
    };
    match refusal {
        Some(r) if r.id == "vla-define-name-reserved" && r.text.contains("is a number,") => 'n',
        Some(r) if r.id == "vla-define-name-reserved" && r.text.contains("is a truth value,") => {
            't'
        }
        _ => 'w',
    }
}

/// A plain text's characters as the reader reads them: a quote or a
/// backslash after a backslash is that character, and any other backslash
/// a character of the text.
fn plain(written: &[char]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < written.len() {
        let next = written.get(i + 1).copied();
        if written[i] == '\\' && (next == Some('"') || next == Some('\\')) {
            out.push(written[i + 1]);
            i += 2;
        } else {
            out.push(written[i]);
            i += 1;
        }
    }
    out
}

/// The text of the token the reader makes of one of a row's, a comment
/// aside, with what the row must be for it to be one.
fn token_text(said: &Said, chars: &[char], row: &str) -> String {
    let n = chars.len();
    let written = &chars[said.from..said.to];
    let ends_a_word = |c: char| matches!(c, '(' | ')' | ' ' | '\t' | '\r' | '\n' | ';' | '"');
    match said.kind {
        '(' | ')' => {
            assert_eq!(
                written,
                [said.kind],
                "a parenthesis of {row:?} is not where the row says"
            );
            said.kind.to_string()
        }
        'w' | 'n' | 't' => {
            assert!(
                !written.iter().any(|&c| ends_a_word(c)),
                "a word of {row:?} holds what ends a word"
            );
            assert!(
                said.to == n || ends_a_word(chars[said.to]),
                "a word of {row:?} ends where nothing ends it"
            );
            written.iter().collect()
        }
        's' if written[0] == '"' => {
            assert!(
                written.len() >= 2 && written[written.len() - 1] == '"',
                "a text of {row:?} does not end at a quote"
            );
            format!("\"{}", plain(&written[1..written.len() - 1]))
        }
        's' => {
            let hashes = written.iter().take_while(|&&c| c == '#').count();
            assert!(
                hashes > 0 && written.len() >= 2 * hashes + 2,
                "a raw text of {row:?} is too short for its #s"
            );
            let inside: String = written[hashes + 1..written.len() - hashes - 1]
                .iter()
                .collect();
            format!("\"{}", inside.replace("\r\n", "\n"))
        }
        'q' => {
            assert!(
                written[0] == '"' && said.to == n,
                "a text that never closes runs to the end of {row:?}"
            );
            format!("\"{}", plain(&written[1..]))
        }
        'u' => {
            let hashes = written.iter().take_while(|&&c| c == '#').count();
            assert!(
                hashes > 0 && said.to == n,
                "a raw text that never closes runs to the end of {row:?}"
            );
            format!("{}\"", "#".repeat(hashes))
        }
        other => panic!("{other:?} is no token the reader makes, in {row:?}"),
    }
}

/// One row held: the row to itself, then the reader to the row.
fn held(text: &str, words: &str, why: &str) {
    let row = format!("{text:?}, {why}");
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let said = said_of(words, &row);
    let between = |from: usize, to: usize| {
        chars[from..to]
            .iter()
            .all(|&c| matches!(c, ' ' | '\t' | '\r' | '\n'))
    };
    let mut at = 0;
    for token in &said {
        assert!(
            at <= token.from && token.from < token.to && token.to <= n,
            "the tokens of {row} are out of order or past its end"
        );
        assert!(
            between(at, token.from),
            "{row}: characters before {} are no token's and no space",
            token.from
        );
        let line = 1 + chars[..token.from].iter().filter(|&&c| c == '\n').count() as u32;
        assert_eq!(
            token.line, line,
            "{row}: the token at {} begins on another line",
            token.from
        );
        if token.kind == 'c' {
            let comment = &chars[token.from..token.to];
            assert!(
                comment[0] == ';' && !comment.iter().any(|&c| c == '\r' || c == '\n'),
                "{row}: the comment at {} is no comment",
                token.from
            );
            assert!(
                token.to == n || matches!(chars[token.to], '\r' | '\n'),
                "{row}: the comment at {} ends before its line does",
                token.from
            );
        }
        at = token.to;
    }
    assert!(
        between(at, n),
        "{row}: characters after the last token are no token's and no space"
    );

    let tokens: Vec<&Said> = said.iter().filter(|token| token.kind != 'c').collect();
    let read = tokenize(text);
    let read_as: Vec<(&str, u32)> = read
        .iter()
        .map(|token| (token.text.as_str(), token.line))
        .collect();
    let due: Vec<(String, u32)> = tokens
        .iter()
        .map(|token| (token_text(token, &chars, &row), token.line))
        .collect();
    let due_as: Vec<(&str, u32)> = due
        .iter()
        .map(|(text, line)| (text.as_str(), *line))
        .collect();
    assert_eq!(
        read_as, due_as,
        "{row}: the reader's tokens, each with its line, against the row's"
    );
    for (token, (text, _)) in tokens.iter().zip(&due) {
        if matches!(token.kind, 'w' | 'n' | 't') {
            assert_eq!(
                word_kind(text),
                token.kind,
                "{row}: what the language says the word {text:?} is, a number (n), a truth value (t) or a word (w), against the row's"
            );
        }
    }

    let heads: Vec<(String, Option<String>, u32, usize)> = list_heads(text)
        .into_iter()
        .map(|head| (head.head, head.string, head.line, head.at))
        .collect();
    let mut due_heads = Vec::new();
    for (k, token) in tokens.iter().enumerate() {
        if token.kind != '('
            || k + 1 >= tokens.len()
            || !matches!(tokens[k + 1].kind, 'w' | 'n' | 't')
        {
            continue;
        }
        let string = due
            .get(k + 2)
            .and_then(|(text, _)| text.strip_prefix('"'))
            .map(str::to_string);
        due_heads.push((due[k + 1].0.clone(), string, token.line, token.from));
    }
    assert_eq!(
        heads, due_heads,
        "{row}: the lists a word heads, each with the text after its head, its line and its place"
    );
}

#[test]
fn the_reader_reads_each_row_of_the_page_s_table() {
    let Some(cartridges) = repository::cartridges() else {
        return;
    };
    let path = cartridges.join("../web/index.template.html");
    let page = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let rows = rows_of(&page);
    assert!(
        rows.len() >= ROWS_AT_LEAST,
        "the page's table holds {} row(s), where {ROWS_AT_LEAST} stood when this was written",
        rows.len()
    );
    for [text, words, why] in &rows {
        held(text, words, why);
    }
}

/// The test's own readers, held on rows written here: a row misread would
/// hold the reader to nothing.
#[test]
fn a_row_of_the_table_is_read_as_it_is_written() {
    let page = "  x\n    var LEXED = [\n      [\"(a \\\"b\\\\\\\" c\\n)\", \"(1:0 w1:1-2 q1:3-11\", \"a row\"],\n      [\"\\t\\r\", \"\", \"another\"]\n    ];\n  y\n";
    let rows = rows_of(page);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        [
            "(a \"b\\\" c\n)".to_string(),
            "(1:0 w1:1-2 q1:3-11".to_string(),
            "a row".to_string()
        ]
    );
    assert_eq!(rows[1][0], "\t\r");
    let said = said_of(&rows[0][1], "a row");
    let spans: Vec<(char, u32, usize, usize)> = said
        .iter()
        .map(|token| (token.kind, token.line, token.from, token.to))
        .collect();
    assert_eq!(spans, [('(', 1, 0, 1), ('w', 1, 1, 2), ('q', 1, 3, 11)]);
    assert_eq!(plain(&['a', '\\', '"', '\\', '\\', '\\', 'n']), "a\"\\\\n");
}

/// The test's own asking of the language, held on words written here: an
/// asking that answered a word for everything would hold the page to nothing.
#[test]
fn a_word_is_what_the_language_s_define_says_it_is() {
    for (word, kind) in [
        ("5", 'n'),
        ("-0.5", 'n'),
        ("1e5", 'n'),
        ("&HFF", 'n'),
        ("true", 't'),
        ("FALSE", 't'),
        ("rate", 'w'),
        ("e5", 'w'),
        ("-", 'w'),
        ("if", 'w'),
        ("#a", 'w'),
    ] {
        assert_eq!(word_kind(word), kind, "{word}");
    }
}

/// A row that says what the reader does not read fails: by what the row
/// says of itself, and by the reader where the row is whole.
#[test]
fn a_row_the_reader_reads_otherwise_fails() {
    let fails = |text: &'static str, words: &'static str| {
        std::panic::catch_unwind(|| held(text, words, "a row made wrong")).is_err()
    };
    assert!(
        !fails("(a b)", "(1:0 w1:1-2 w1:3-4 )1:4"),
        "a row the reader reads so"
    );
    assert!(fails("(a b)", "(1:0 w1:1-2 )1:4"), "a word left out");
    assert!(
        fails("(a\n b)", "(1:0 w1:1-2 w1:4-5 )2:5"),
        "a word on the line before its own"
    );
    assert!(
        fails("; a\rb", "c1:0-5"),
        "a comment run through a carriage return"
    );
    assert!(
        fails("a#\"b\" c", "w1:0-1 s1:1-5 w1:6-7"),
        "a raw text begun inside a word"
    );
    assert!(
        fails("(a \"b", "(1:0 w1:1-2 s1:3-5"),
        "a text that never closes said to close"
    );
    assert!(
        fails("(a \"b\\\"c\" d)", "(1:0 w1:1-2 s1:3-7 w1:7-8 q1:8-12"),
        "a quote after a backslash said to close its text"
    );
    assert!(
        fails("(a b)", "(1:0 w1:1-2 w1:3-4 )2:4"),
        "a parenthesis on a line the text has not"
    );
    assert!(
        !fails("(5 true)", "(1:0 n1:1-2 t1:3-7 )1:7"),
        "a number and a truth value said so"
    );
    assert!(
        fails("(a 5)", "(1:0 w1:1-2 w1:3-4 )1:4"),
        "a number said to be a word"
    );
    assert!(
        fails("(a b)", "(1:0 w1:1-2 n1:3-4 )1:4"),
        "a word said to be a number"
    );
    assert!(
        fails("(a true)", "(1:0 w1:1-2 w1:3-7 )1:7"),
        "a truth value said to be a word"
    );
}
