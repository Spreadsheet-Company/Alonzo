//! The pass (`SPEC.3`, 2026-10-10; `docs/SPEC.md` section 7.8): a cartridge's
//! source expanded into the rows a load takes. It is an act of its own
//! between the source and the load: it reads no file and loads nothing, so
//! the command line (`examples/expand.rs`) and the page run the same
//! function over the texts their doors hand it, and its output, the
//! cartridge, is the artifact a person reads, saves and diffs.
//!
//! **What it does, in order.** The source's top-level `(include "path")`
//! forms are spliced as the reference splices them (`VLA.bas`, P.L7): each
//! stands alone on its line, its path is resolved against the source's own
//! folder as the reference resolves against the workbook's, and includes
//! nest at most 16 deep, each included form standing on its include's line
//! for a refusal. Every `defmacro` is defined by the language's expander
//! before anything expands, as its first pass defines them. The manifest,
//! the first other form, is copied as written and never expanded. Every
//! form after it is expanded to its fixpoint by the language's expander,
//! template macros alone, no gensym and no eval, and each `begin` is
//! flattened. Then the cartridge is written: the source's license line, a
//! banner naming the source, the manifest one directive a line, and the
//! rows one a line, CRLF, as every `.vla` stands in the working tree.
//!
//! **What it does not do.** It knows no macro by name: every macro is an
//! author's, in the source or in a library it includes, and the
//! repository's library, `cartridges/common.vla`, is a file like any
//! other. It judges no row: a form the load would refuse is written, and
//! the load, an act of its own, refuses it with its line in the cartridge.
//! And it splices only the texts it is handed, keyed by the paths [`resolve`]
//! makes, so a door decides what a source may read.

use vla_lang::expand::Expander;
use vla_lang::form::{Form, List};
use vla_lang::machine::LineRefusal;
use vla_lang::messages::{raise, Refusal};
use vla_lang::printer::write_datum;
use vla_lang::reader::read_forms;

use crate::cartridge;

/// How deep includes nest, the reference's own cap.
pub const INCLUDE_DEPTH: u32 = 16;

/// What the pass wrote: the cartridge's text, CRLF, and its rows after the
/// manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expansion {
    pub text: String,
    pub rows: usize,
}

/// The reference's `IsIncludeLine`: `(include "name")` alone on its line,
/// leading and trailing spaces allowed, the name between its quotes raw
/// text with no quote in it.
pub fn include_name(line: &str) -> Option<String> {
    let t = line.trim();
    let head = t.get(..9)?;
    if !head.eq_ignore_ascii_case("(include ") || !t.ends_with(')') {
        return None;
    }
    let inner = t[9..t.len() - 1].trim();
    if inner.len() < 2 || !inner.starts_with('"') || !inner.ends_with('"') {
        return None;
    }
    let name = &inner[1..inner.len() - 1];
    if name.is_empty() || name.contains('"') {
        return None;
    }
    Some(name.to_string())
}

/// A path joined to a folder with `/`, `.` and `..` folded away, `\` read
/// as `/`: the key under which a door hands the pass an included text. A
/// path from the root keeps its root, the name's own or, for a name relative
/// to it, the folder's (since 2026-10-14: a folder such as
/// `/home/runner/work/...` lost its root, and the floors' runner, which
/// hands the pass an absolute path, could not build the size ladder on
/// Linux, where CI's first run of it found the defect).
pub fn resolve(folder: &str, name: &str) -> String {
    let name = name.replace('\\', "/");
    let folder = folder.replace('\\', "/");
    let rooted = name.starts_with('/') || folder.starts_with('/');
    let mut parts: Vec<String> = Vec::new();
    if !name.starts_with('/') {
        for p in folder.split('/') {
            if !p.is_empty() {
                parts.push(p.to_string());
            }
        }
    }
    for p in name.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(p.to_string()),
        }
    }
    let joined = parts.join("/");
    if rooted {
        format!("/{joined}")
    } else {
        joined
    }
}

/// The folder of a path, everything before its last `/` or `\`.
pub fn folder_of(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[..i],
        None => "",
    }
}

/// The file name of a path, everything after its last `/` or `\`.
pub fn file_name(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// The cartridge a source writes: `<name>.vla` beside `<name>.source.vla`.
pub fn cartridge_path(source: &str) -> Option<String> {
    source
        .strip_suffix(".source.vla")
        .filter(|stem| !file_name(stem).is_empty())
        .map(|stem| format!("{stem}.vla"))
}

/// The paths a text includes, each resolved against `folder`, in order: a
/// door reads these and hands them to [`expand`].
pub fn includes(text: &str, folder: &str) -> Vec<String> {
    text.lines()
        .filter_map(include_name)
        .map(|name| resolve(folder, &name))
        .collect()
}

/// The banner on a cartridge's second line, naming the source it was
/// expanded from. No digest: a comment edited in the source never moves the
/// cartridge's bytes.
pub fn banner(source_file: &str) -> String {
    format!("; Expanded by the pass from {source_file}: edit that file, then expand it again.")
}

fn refused(line: u32, refusal: Refusal) -> LineRefusal {
    LineRefusal { line, refusal }
}

fn raised(line: u32, id: &str, slots: &[(&str, &str)]) -> LineRefusal {
    refused(line, raise(id, slots))
}

/// A list form's line, or 0.
fn line_of(f: &Form) -> u32 {
    f.as_list().map(|l| l.line).unwrap_or(0)
}

/// The line a reader's refusal names, or 0. The language's refusal carries no
/// line of its own: its reader says where in its words alone, "missing ')'
/// for the list opened at vla line 12", "unexpected ')' at vla line 3". The
/// pass reads the number back, so that a parenthesis lost in a source is
/// refused at a line as every other refusal of the pass is (`IDE.1`).
fn line_in_words(text: &str) -> u32 {
    text.rsplit_once("vla line ")
        .map(|(_, after)| {
            after
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0)
}

/// The source's forms with every include spliced in, each with the source
/// line it stands on: its own, or its include's.
struct Spliced {
    forms: Vec<(Form, u32)>,
}

impl Spliced {
    /// The forms of `text`, its includes spliced, `anchor` the source line
    /// every form of an included text stands on (0 for the source itself).
    fn walk(
        &mut self,
        text: &str,
        folder: &str,
        files: &[(String, String)],
        depth: u32,
        label: &str,
        anchor: u32,
    ) -> Result<(), LineRefusal> {
        if depth > INCLUDE_DEPTH {
            return Err(raised(anchor, "vla-include-too-deep", &[("label", label)]));
        }
        let lines: Vec<&str> = text.split('\n').collect();
        // What the reader refuses stands on the line its words name, in the
        // source itself; in an include, on the include's line as its forms do.
        let forms = read_forms(text).map_err(|r| {
            let at = if anchor == 0 {
                line_in_words(&r.text)
            } else {
                anchor
            };
            refused(at, r)
        })?;
        for f in forms {
            let own = line_of(&f);
            let at = if anchor == 0 { own } else { anchor };
            if f.head_is("include") {
                let whole_line = lines
                    .get(own.saturating_sub(1) as usize)
                    .and_then(|l| include_name(l.trim_end_matches('\r')));
                let Some(name) = whole_line else {
                    return Err(raised(at, "vla-include-must-stand-alone", &[]));
                };
                let path = resolve(folder, &name);
                let Some((_, body)) = files.iter().find(|(p, _)| *p == path) else {
                    return Err(raised(
                        at,
                        "vla-include-cannot-read",
                        &[("name", &name), ("path", &path)],
                    ));
                };
                self.walk(body, folder, files, depth + 1, &name, at)?;
            } else {
                nested_include(&f, at)?;
                self.forms.push((f, at));
            }
        }
        Ok(())
    }
}

/// An include anywhere inside a form stands nowhere alone.
fn nested_include(f: &Form, at: u32) -> Result<(), LineRefusal> {
    if let Form::List(l) = f {
        for item in &l.items {
            if item.head_is("include") {
                return Err(raised(at, "vla-include-must-stand-alone", &[]));
            }
            nested_include(item, at)?;
        }
    }
    Ok(())
}

fn flatten(f: Form, out: &mut Vec<Form>) {
    match f {
        Form::List(l) if l.head_is("begin") => {
            for item in l.items.into_iter().skip(1) {
                flatten(item, out);
            }
        }
        other => out.push(other),
    }
}

/// The manifest one directive a line: the head and the name on the first,
/// each directive indented two spaces below, the closing parenthesis on the
/// last.
fn manifest_text(m: &List) -> String {
    let mut out = String::from("(");
    let mut items = m.items.iter();
    if let Some(head) = items.next() {
        out.push_str(&write_datum(head));
    }
    if let Some(name) = items.next() {
        out.push(' ');
        out.push_str(&write_datum(name));
    }
    for d in items {
        out.push_str("\r\n  ");
        out.push_str(&write_datum(d));
    }
    out.push(')');
    out
}

/// The pass: `source`, at `path`, expanded into its cartridge, with every
/// text it may include handed in as `(path, text)` under the keys
/// [`resolve`] makes against the source's folder. Refused with the line of
/// the source form that raised the refusal, an included form standing on
/// its include's line.
pub fn expand(
    source: &str,
    path: &str,
    files: &[(String, String)],
) -> Result<Expansion, LineRefusal> {
    expand_given(source, path, files, "")
}

/// The pass with a door's values (`ENGINE.9`; `docs/SPEC.md` section 7.8;
/// since `ENGINE.30`'s pin to `vla-lang` 0.15.0, the language's `parameter`,
/// Frazaro's `VLA.11`): `door` is `(parameter word value)` forms, apart from
/// the source, each value given to the source's parameter of its word before
/// the first form expands, of the kind the source's own value is; a word no
/// parameter of the source declares is refused once it has expanded, and a
/// form of another shape at once, each on the line past the source's last.
/// A source states what a door may change as a parameter, and a door builds
/// it at another value: the size ladder builds Life and the gun on larger
/// boards by their `board-width` and `board-height` so. A door writes no row
/// and replaces no macro, since a word names one thing (a macro's second
/// definition is `vla-defmacro-twice`). The page gives the same values by the
/// module's `alonzo_expand_given`, and the empty door is the pass itself.
pub fn expand_given(
    source: &str,
    path: &str,
    files: &[(String, String)],
    door: &str,
) -> Result<Expansion, LineRefusal> {
    let mut spliced = Spliced { forms: Vec::new() };
    spliced.walk(source, folder_of(path), files, 0, path, 0)?;

    let past = source.lines().count() as u32 + 1;
    let mut ex = Expander::new();
    ex.set_parameters(door).map_err(|r| refused(past, r))?;
    let mut body: Vec<(Form, u32)> = Vec::new();
    for (f, at) in spliced.forms {
        // Every definition the language takes, by its own entry point: a
        // macro, and since vla-lang 0.15.0 a function (Frazaro's VLA.8), so
        // that a definition the language adds later asks nothing of the pass.
        if !ex.define(&f).map_err(|r| refused(at, r))? {
            body.push((f, at));
        }
    }

    let mut body = body.into_iter();
    let manifest = match body.next() {
        Some((Form::List(l), _)) if l.head_is("cartridge") => l,
        other => {
            let at = other.map(|(_, at)| at).unwrap_or(0);
            return Err(LineRefusal {
                line: at,
                refusal: cartridge::raise(
                    "cart-manifest-invalid",
                    &[(
                        "what",
                        "is not the source's first form beside its includes and its macros",
                    )],
                ),
            });
        }
    };

    let mut out = String::new();
    let first = source
        .split('\n')
        .next()
        .unwrap_or("")
        .trim_end_matches('\r');
    if first.starts_with(';') && first.contains("SPDX-License-Identifier:") {
        out.push_str(first);
        out.push_str("\r\n");
    }
    out.push_str(&banner(file_name(path)));
    out.push_str("\r\n");
    out.push_str(&manifest_text(&manifest));
    out.push_str("\r\n");

    let mut rows = 0;
    for (f, at) in body {
        let expanded = ex.expand(&f, 0).map_err(|r| refused(at, r))?;
        let mut flat = Vec::new();
        flatten(expanded, &mut flat);
        for row in flat {
            out.push_str(&write_datum(&row));
            out.push_str("\r\n");
            rows += 1;
        }
    }
    ex.finish_parameters().map_err(|r| refused(past, r))?;
    Ok(Expansion { text: out, rows })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cartridge::Cartridge;

    fn files(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect()
    }

    const MANIFEST: &str = "(cartridge \"tiny\"\n  (spec 3)\n  (title \"Tiny\")\n  (rate 30)\n  (screen plane 4 4)\n  (seed 1))\n";

    fn lf(s: &str) -> String {
        s.replace("\r\n", "\n")
    }

    #[test]
    fn an_include_line_is_the_reference_s() {
        assert_eq!(
            include_name("(include \"lib.vla\")").as_deref(),
            Some("lib.vla")
        );
        assert_eq!(
            include_name("  (include \"a b.vla\")  ").as_deref(),
            Some("a b.vla")
        );
        assert_eq!(
            include_name("(INCLUDE \"../common.vla\")").as_deref(),
            Some("../common.vla")
        );
        assert_eq!(include_name("(include \"a\") x"), None);
        assert_eq!(include_name("(include-all \"a\")"), None);
        assert_eq!(include_name("(include \"\")"), None);
        assert_eq!(include_name("(include a)"), None);
        assert_eq!(include_name("(include \"a\" \"b\")"), None);
    }

    #[test]
    fn a_path_resolves_against_the_source_s_folder() {
        assert_eq!(
            resolve("cartridges/life", "../common.vla"),
            "cartridges/common.vla"
        );
        assert_eq!(
            resolve("cartridges/life", "./lib.vla"),
            "cartridges/life/lib.vla"
        );
        assert_eq!(
            resolve("cartridges/life", "lib\\x.vla"),
            "cartridges/life/lib/x.vla"
        );
        assert_eq!(resolve("", "common.vla"), "common.vla");
        assert_eq!(
            resolve("C:/r/cartridges/gun", "../common.vla"),
            "C:/r/cartridges/common.vla"
        );
        assert_eq!(resolve("cartridges/life", "/abs/x.vla"), "/abs/x.vla");
        // A folder from the root keeps its root (2026-10-14, found by CI on
        // Linux, where the floors' runner hands the pass an absolute path).
        assert_eq!(
            resolve(
                "/home/runner/work/Alonzo/Alonzo/cartridges/life",
                "../common.vla"
            ),
            "/home/runner/work/Alonzo/Alonzo/cartridges/common.vla"
        );
        assert_eq!(resolve("/", "x.vla"), "/x.vla");
        assert_eq!(resolve("/r", "../../x.vla"), "/x.vla");
        assert_eq!(
            includes("(include \"../common.vla\")\n", "/r/cartridges/gun"),
            vec!["/r/cartridges/common.vla".to_string()]
        );
        assert_eq!(
            cartridge_path("cartridges/life/life.source.vla").as_deref(),
            Some("cartridges/life/life.vla")
        );
        assert_eq!(cartridge_path("cartridges/life/life.vla"), None);
        assert_eq!(
            includes(
                "; a\n(include \"../common.vla\")\r\n(x)\n",
                "cartridges/gun"
            ),
            vec!["cartridges/common.vla".to_string()]
        );
    }

    #[test]
    fn the_pass_writes_the_license_the_banner_the_manifest_and_the_rows() {
        let source = format!(
            "; SPDX-License-Identifier: 0BSD\r\n; a comment the cartridge does not carry\r\n{MANIFEST}(defmacro (two sheet a b) (cell sheet a 1) (cell sheet b 2))\n(sheet \"Screen\" visible)\n(two \"Screen\" \"A1\" \"B1\")\n(formula \"Screen\" \"C1\" \"=A1+B1\")\n"
        );
        let e = expand(&source, "cartridges/tiny/tiny.source.vla", &[]).expect("expands");
        assert_eq!(
            lf(&e.text),
            "; SPDX-License-Identifier: 0BSD\n; Expanded by the pass from tiny.source.vla: edit that file, then expand it again.\n(cartridge \"tiny\"\n  (spec 3)\n  (title \"Tiny\")\n  (rate 30)\n  (screen plane 4 4)\n  (seed 1))\n(sheet \"Screen\" visible)\n(cell \"Screen\" \"A1\" 1)\n(cell \"Screen\" \"B1\" 2)\n(formula \"Screen\" \"C1\" \"=A1+B1\")\n"
        );
        assert_eq!(e.rows, 4);
        assert!(e.text.contains("\r\n") && !e.text.replace("\r\n", "").contains('\n'));
        // No license line, no line for it; the banner is then the first.
        let bare = expand(MANIFEST, "tiny.source.vla", &[]).expect("expands");
        assert!(bare
            .text
            .starts_with("; Expanded by the pass from tiny.source.vla"));
        assert_eq!(bare.rows, 0);
    }

    #[test]
    fn the_pass_knows_no_macro_by_name() {
        // A source's own macro expands; a call to a macro nobody defined is
        // written as it stands, and the load, an act of its own, refuses it.
        let source = format!("{MANIFEST}(palette (\"#000000\" \"black\"))\n");
        let e = expand(&source, "t.source.vla", &[]).expect("the pass judges no row");
        assert!(lf(&e.text).ends_with("(palette (\"#000000\" \"black\"))\n"));
        let r = Cartridge::load(&e.text, "t.vla", e.text.len()).expect_err("the load refuses it");
        assert_eq!(r.refusal.id, "grid-row-unknown");
        // The manifest is copied as written, never expanded, whatever the
        // source defines.
        let source = format!("(defmacro (title x) (cell \"S\" \"A1\" x))\n{MANIFEST}");
        let e = expand(&source, "t.source.vla", &[]).expect("expands");
        assert!(e.text.contains("  (title \"Tiny\")\r\n"));
    }

    #[test]
    fn an_include_is_spliced_from_the_texts_the_door_hands_in() {
        let lib =
            "; SPDX-License-Identifier: 0BSD\n(defmacro (one sheet addr) (cell sheet addr 1))\n";
        let source = format!("(include \"../lib.vla\")\n{MANIFEST}(one \"Screen\" \"A1\")\n");
        let fs = files(&[("carts/lib.vla", lib)]);
        let e = expand(&source, "carts/t/t.source.vla", &fs).expect("expands");
        assert!(lf(&e.text).ends_with("(cell \"Screen\" \"A1\" 1)\n"));
        // A text the door did not hand in, named with the path it would be.
        let r = expand(&source, "carts/t/t.source.vla", &[]).expect_err("cannot read");
        assert_eq!(r.refusal.id, "vla-include-cannot-read");
        assert!(
            r.refusal.text.contains("carts/lib.vla"),
            "{}",
            r.refusal.text
        );
        assert_eq!(r.line, 1);
        // An include beside another form, or inside one, stands nowhere alone.
        let beside = format!("(include \"../lib.vla\") (x)\n{MANIFEST}");
        let r = expand(&beside, "carts/t/t.source.vla", &fs).expect_err("beside");
        assert_eq!(r.refusal.id, "vla-include-must-stand-alone");
        let inside = format!("{MANIFEST}(begin\n  (include \"../lib.vla\"))\n");
        let r = expand(&inside, "carts/t/t.source.vla", &fs).expect_err("inside");
        assert_eq!(r.refusal.id, "vla-include-must-stand-alone");
        // A library that includes itself is caught at the reference's cap.
        let me = files(&[("carts/me.vla", "(include \"../me.vla\")\n")]);
        let source = format!("(include \"../me.vla\")\n{MANIFEST}");
        let r = expand(&source, "carts/t/t.source.vla", &me).expect_err("too deep");
        assert_eq!(r.refusal.id, "vla-include-too-deep");
    }

    #[test]
    fn a_refusal_stands_on_the_source_line_of_its_form() {
        let lib = "(defmacro (two a b) (cell \"S\" a b))\n";
        let fs = files(&[("lib.vla", lib)]);
        // A macro called with the wrong arity on the source's line 9: the
        // include on line 1, the manifest on 2 to 7, a blank line on 8.
        let source = format!("(include \"lib.vla\")\n{MANIFEST}\n(two \"A1\")\n");
        let r = expand(&source, "t.source.vla", &fs).expect_err("arity");
        assert_eq!(r.refusal.id, "vla-macro-arity");
        assert_eq!(r.line, 9);
        // A row an included library writes before the manifest stands on
        // the include's line, and the manifest is then not the first form.
        let rows = files(&[("lib.vla", "(cell \"S\" \"Z9\" 1)\n")]);
        let early = format!("(include \"lib.vla\")\n{MANIFEST}");
        let r = expand(&early, "t.source.vla", &rows).expect_err("not first");
        assert_eq!(r.refusal.id, "cart-manifest-invalid");
        assert_eq!(r.line, 1);
        // No manifest at all.
        let r = expand("(sheet \"S\" visible)\n", "t.source.vla", &[]).expect_err("none");
        assert_eq!(r.refusal.id, "cart-manifest-invalid");
        // What the reader refuses stands on the line its words name
        // (`IDE.1`): a parenthesis lost, on the line its list opened, the
        // manifest on 1 to 6 and the row on 8 and 9; one too many, on its own.
        let lost = format!("{MANIFEST}\n(cell \"S\" \"A1\"\n  1\n(cell \"S\" \"A2\" 2)\n");
        let r = expand(&lost, "t.source.vla", &[]).expect_err("a parenthesis lost");
        assert_eq!(r.refusal.id, "vla-unbalanced-parens");
        assert_eq!(r.line, 8, "{}", r.refusal.text);
        let extra = format!("{MANIFEST}\n(cell \"S\" \"A1\" 1)\n(cell \"S\" \"A2\" 2))\n");
        let r = expand(&extra, "t.source.vla", &[]).expect_err("a parenthesis too many");
        assert_eq!(r.refusal.id, "vla-unexpected-close-paren");
        assert_eq!(r.line, 9, "{}", r.refusal.text);
        // In an included library it stands on the include's line, as the
        // library's forms do, though its words name the library's own.
        let torn = files(&[(
            "lib.vla",
            "; a library\n(defmacro (two a b)\n  (cell \"S\" a b)\n",
        )]);
        let source = format!("(include \"lib.vla\")\n{MANIFEST}");
        let r = expand(&source, "t.source.vla", &torn).expect_err("a library torn");
        assert_eq!(r.refusal.id, "vla-unbalanced-parens");
        assert_eq!(r.line, 1, "{}", r.refusal.text);
        assert_eq!(line_in_words(&r.refusal.text), 2);
        assert_eq!(line_in_words("no line named"), 0);
    }

    /// A door's values (`ENGINE.9`, decision 2; since `ENGINE.30`'s pin to
    /// `vla-lang` 0.15.0, the language's `parameter`): a value given to the
    /// source's parameter stands wherever the source reads it; the empty door
    /// is the pass itself; a source with no line end after its last line
    /// takes the same values; a door writes no row, a form of another shape
    /// refused, and a word the source declares no parameter for refused, each
    /// on the line past the source's last; and a source's own function
    /// (Frazaro's `VLA.8`) is a definition, as a macro is.
    #[test]
    fn a_door_s_value_gives_a_source_s_parameter_another_value() {
        let source = format!(
            "{MANIFEST}(parameter size-width 2)\n(parameter size-height 3)\n(defmacro (size then & args) (quasiquote ((unquote then) size-width size-height (unquote-splicing args))))\n(defmacro (corner width height sheet) (quasiquote (cell (unquote sheet) (unquote (address-expand height width)) 1)))\n(size corner \"S\")\n"
        );
        let own = expand_given(&source, "t.source.vla", &[], "").expect("expands");
        assert_eq!(own, expand(&source, "t.source.vla", &[]).expect("expands"));
        assert!(
            lf(&own.text).ends_with("(cell \"S\" \"B3\" 1)\n"),
            "{}",
            own.text
        );
        let wider = "(parameter size-width 4)\n(parameter size-height 5)\n";
        let e = expand_given(&source, "t.source.vla", &[], wider).expect("expands");
        assert!(
            lf(&e.text).ends_with("(cell \"S\" \"D5\" 1)\n"),
            "{}",
            e.text
        );
        assert_eq!(e.rows, 1);
        let unended = source.trim_end();
        assert_eq!(
            expand_given(unended, "t.source.vla", &[], wider).expect("expands"),
            e
        );
        // A door writes no row: a form of another shape is refused, and so is
        // a word no parameter of the source declares, each on the line past
        // the source's last; a value of another kind than the source's own is
        // refused on the parameter's own line, the manifest's six before it.
        let lines = source.lines().count() as u32;
        let refused = format!("{wider}(corner 1)\n");
        let r = expand_given(&source, "t.source.vla", &[], &refused).expect_err("a row");
        assert_eq!(r.refusal.id, "vla-define-shape");
        assert_eq!(r.line, lines + 1);
        let r = expand_given(&source, "t.source.vla", &[], "(parameter size-depth 1)\n")
            .expect_err("undeclared");
        assert_eq!(r.refusal.id, "vla-parameter-undeclared");
        assert_eq!(r.line, lines + 1);
        let r = expand_given(
            &source,
            "t.source.vla",
            &[],
            "(parameter size-width \"4\")\n",
        )
        .expect_err("a text for a number");
        assert_eq!(r.refusal.id, "vla-parameter-kind");
        assert_eq!(r.line, 7);
        // A source's own function is a definition, as a macro is.
        let function = format!(
            "{MANIFEST}(defexpand (twice n) (*expand n 2))\n(cell \"S\" \"A1\" (twice 3))\n"
        );
        let f = expand(&function, "t.source.vla", &[]).expect("expands");
        assert!(
            lf(&f.text).ends_with("(cell \"S\" \"A1\" 6)\n"),
            "{}",
            f.text
        );
    }

    /// The golden (decision 28): every cartridge of the repository that has
    /// a source is the pass's expansion of it, byte for byte over LF, and
    /// loads. Read off the folder at run time, so a cartridge added with
    /// its source is held without a line here; a package without the
    /// repository's folder holds nothing to compare.
    #[test]
    fn every_cartridge_with_a_source_is_its_expansion_and_loads() {
        let Some(dir) = crate::repository::cartridges() else {
            return;
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut texts: Vec<(String, String)> = Vec::new();
        let mut stack = vec![dir];
        while let Some(d) = stack.pop() {
            for entry in std::fs::read_dir(&d).expect("the folder reads") {
                let p = entry.expect("an entry").path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "vla") {
                    let rel = p
                        .strip_prefix(&root)
                        .expect("under the root")
                        .to_string_lossy()
                        .replace('\\', "/");
                    let text = std::fs::read_to_string(&p).expect("the file reads");
                    texts.push((rel, text));
                }
            }
        }
        texts.sort();
        let mut held = 0;
        for (path, text) in &texts {
            let Some(target) = cartridge_path(path) else {
                continue;
            };
            let built = texts
                .iter()
                .find(|(p, _)| *p == target)
                .unwrap_or_else(|| panic!("{path} has no cartridge {target} beside it"));
            let e = expand(text, path, &texts).unwrap_or_else(|r| {
                panic!(
                    "{path}: line {}: {} {}",
                    r.line, r.refusal.id, r.refusal.text
                )
            });
            assert_eq!(
                lf(&e.text),
                lf(&built.1),
                "{target} is not the pass's expansion of {path}"
            );
            Cartridge::load(&built.1, file_name(&target), built.1.len()).unwrap_or_else(|r| {
                panic!(
                    "{target}: line {}: {} {}",
                    r.line, r.refusal.id, r.refusal.text
                )
            });
            held += 1;
        }
        assert!(held >= 6, "{held} cartridges held to their sources");
    }

    /// The size ladder (`ENGINE.9`, decisions 1 to 3): Life's and the gun's
    /// sources state their board as `board-size`, and at their own value
    /// they expand to the committed cartridges, with no Camera; handed the
    /// ladder's definition after their own, the same rule covers a larger
    /// Screen's interior under a still Camera, four rows more, and the board
    /// of four times the window's area loads with a formula a cell of its
    /// interior. The board of sixteen is loaded by the native runner of the
    /// floors, in release, wherever it runs its check; here its rows alone
    /// are read. Read off the folder at run time, as the golden above is.
    #[test]
    fn the_ladder_builds_life_and_the_gun_on_larger_boards() {
        use crate::ladder;
        let Some(library) = crate::repository::read("common.vla") else {
            return;
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let fs = files(&[("cartridges/common.vla", library.as_str())]);
        let camera = "(cell \"Camera\" \"A1\" \"row\")\n(cell \"Camera\" \"B1\" 1)\n(cell \"Camera\" \"A2\" \"column\")\n(cell \"Camera\" \"B2\" 1)\n";
        for name in ["life", "gun"] {
            let read = |file: &str| {
                std::fs::read_to_string(root.join("cartridges").join(name).join(file))
                    .expect("the file reads")
            };
            let path = format!("cartridges/{name}/{name}.source.vla");
            let source = read(&format!("{name}.source.vla"));
            assert!(
                ladder::climbs(&source),
                "{path} states no board's two parameters"
            );
            let own = expand(&source, &path, &fs).expect("expands");
            assert_eq!(lf(&own.text), lf(&read(&format!("{name}.vla"))));
            assert!(!own.text.contains("\"Camera\""), "{name} has a Camera");
            for (times, w, h) in ladder::RUNGS {
                let e =
                    expand_given(&source, &path, &fs, &ladder::door(w, h)).unwrap_or_else(|r| {
                        panic!("{name} x{times}: line {}: {}", r.line, r.refusal.text)
                    });
                let text = lf(&e.text);
                let interior = format!(
                    "(formula \"Screen\" \"B2:{}{}\" ",
                    ladder::letters(w - 1),
                    h - 1
                );
                assert!(text.contains(&interior), "{name} x{times}: no {interior}");
                assert!(text.contains(camera), "{name} x{times}: no still Camera");
                let (ww, wh) = ladder::WINDOW;
                let window = format!("  (screen plane {ww} {wh})\n");
                assert!(text.contains(&window), "{name} x{times}: the window moved");
                assert_eq!(e.rows, own.rows + 4, "{name} x{times}");
                if times == 4 {
                    let c = Cartridge::load(&e.text, "x4.vla", e.text.len()).unwrap_or_else(|r| {
                        panic!("{name} x4: line {}: {}", r.line, r.refusal.text)
                    });
                    assert_eq!(c.machine().formulas().0, (w - 2) * (h - 2), "{name} x4");
                }
            }
        }
        assert_eq!(ladder::letters(639), "XO");
        assert_eq!(ladder::letters(1279), "AWE");
    }

    /// The kit's verbs (`KIT.1`, decision 9 of its scoping in `docs/REARVIEW.md`):
    /// a source over the repository's own library calls each macro the kit
    /// added, at its edges, and each call is held to the rows its docstring
    /// names, exactly. A cartridge holds only the paths it uses; this holds
    /// the rest, and names the call that moved. Read off the folder at run
    /// time, as the golden above is: a package without the repository's
    /// `cartridges/` holds nothing to compare. Since `KIT.2` (decision 10)
    /// it holds the picture too: every hex digit, a legend's every path, a
    /// character no legend holds written as a row the load refuses, a legend
    /// that is no list refused by the pass, and the Screen's extent. The gun
    /// draws only `1`s and dots, so the rest of the picture is held here
    /// alone. Since `CART.4` (decision 10 of its second scoping) it holds the
    /// five verbs the stacking game brought: `every` over a count and over
    /// the Clock, `since` over a cell and a range, `put` alone and inside
    /// `on`, `looks` and a still `camera`. Since `ENGINE.9`, `interior`,
    /// the verb the size ladder builds Life and the gun over. Since
    /// `KIT.6`, `within` and `priority`, the expressions a piece may hold:
    /// a priority's else, a test that is a bare reference, no else
    /// answering `#N/A` as Excel's `IFS` does, an else alone, and both
    /// inside a verb's piece. Since `KIT.6`'s second slice, the lists are
    /// loops: `put` over its named pieces in either order, each piece left
    /// out or unknown refused by name, a legend's number key holding no
    /// character, and a run of cells and a picture's rows past the length a
    /// walk's chain held. Since its third slice, a cell has a name: `names`
    /// over a word and a pair, at the block's column, a word's twin and its
    /// anchored reading; `at`, a verb's row at a word, over `rule`, `count`
    /// and `pressed`; `devices`, a word asked for each cell, the two labels
    /// that are other words, and a word no device has written as a row the
    /// load refuses; `its-last`; and a twin by the formula syntax's `last`,
    /// where the kit's character walks wrote it. Since `ENGINE.55`, `follow`,
    /// the cell a page keeps in view, its row and its column each an
    /// expression. Since `CART.5`'s lifts, the expressions four cartridges
    /// wrote alike by hand, `the-start`, `held-within`, `number-typed`,
    /// `whole-typed` and `next-die`; and version 12's two sheets, `graph`,
    /// a node, its settings by their words and a cable. Since the pin to
    /// vla-lang 0.16.0, a word alone handed to a writer of those sheets or of
    /// version 14's is a formula, as a list is, a truth value a value, and a
    /// word that names nothing refused by the pass at its line.
    #[test]
    fn the_kit_s_verbs_write_the_rows_they_name() {
        let Some(library) = crate::repository::read("common.vla") else {
            return;
        };
        let fs = files(&[("cartridges/common.vla", library.as_str())]);
        // A call's rows: the source's lines after the include and the
        // manifest, as the pass writes them.
        let rows_of = |call: &str| -> Result<Vec<String>, LineRefusal> {
            let source = format!("(include \"../common.vla\")\n{MANIFEST}{call}\n");
            let e = expand(&source, "cartridges/kit/kit.source.vla", &fs)?;
            let text = lf(&e.text);
            let lines: Vec<&str> = text.lines().collect();
            Ok(lines[lines.len() - e.rows..]
                .iter()
                .map(|l| l.to_string())
                .collect())
        };
        let cases: &[(&str, &[&str])] = &[
            // The sheets, and their words.
            (
                r#"(sheets "Screen" "Palette")"#,
                &[
                    r#"(sheet "Screen" visible)"#,
                    r#"(sheet "Palette" visible)"#,
                ],
            ),
            (
                r#"(labels "Tally" "A11" "pointer column" "pointer row")"#,
                &[
                    r#"(cell "Tally" "A11" "pointer column")"#,
                    r#"(cell "Tally" "A12" "pointer row")"#,
                ],
            ),
            (
                r#"(headers "Write" "A1" "sheet" "address" "value")"#,
                &[
                    r#"(cell "Write" "A1" "sheet")"#,
                    r#"(cell "Write" "B1" "address")"#,
                    r#"(cell "Write" "C1" "value")"#,
                ],
            ),
            // Along row 9 from ZZ into AAA.
            (
                r#"(headers "S" "ZZ9" "a" "b")"#,
                &[r#"(cell "S" "ZZ9" "a")"#, r#"(cell "S" "AAA9" "b")"#],
            ),
            // The library's own audio over headers and labels, numbers as labels.
            (
                r#"(audio)"#,
                &[
                    r#"(cell "Audio" "A1" "voice")"#,
                    r#"(cell "Audio" "B1" "wave")"#,
                    r#"(cell "Audio" "C1" "note")"#,
                    r#"(cell "Audio" "D1" "volume")"#,
                    r#"(cell "Audio" "A2" 1)"#,
                    r#"(cell "Audio" "A3" 2)"#,
                    r#"(cell "Audio" "A4" 3)"#,
                    r#"(cell "Audio" "A5" 4)"#,
                ],
            ),
            (
                r#"(default-keys)"#,
                &[
                    r#"(cell "Keys" "A1" "up")"#,
                    r#"(cell "Keys" "A2" "down")"#,
                    r#"(cell "Keys" "A3" "left")"#,
                    r#"(cell "Keys" "A4" "right")"#,
                    r#"(cell "Keys" "A5" "a")"#,
                    r#"(cell "Keys" "A6" "b")"#,
                    r#"(cell "Keys" "A7" "x")"#,
                    r#"(cell "Keys" "A8" "y")"#,
                    r#"(cell "Keys" "A9" "start")"#,
                    r#"(cell "Keys" "A10" "select")"#,
                    r#"(cell "Keys" "B1" "ArrowUp")"#,
                    r#"(cell "Keys" "B2" "ArrowDown")"#,
                    r#"(cell "Keys" "B3" "ArrowLeft")"#,
                    r#"(cell "Keys" "B4" "ArrowRight")"#,
                    r#"(cell "Keys" "B5" "KeyZ")"#,
                    r#"(cell "Keys" "B6" "KeyX")"#,
                    r#"(cell "Keys" "B7" "KeyA")"#,
                    r#"(cell "Keys" "B8" "KeyS")"#,
                    r#"(cell "Keys" "B9" "Enter")"#,
                    r#"(cell "Keys" "B10" "Space")"#,
                ],
            ),
            // The verbs (KIT.5): each piece an expression, a reference bare, a
            // test or a sum a form, which the formula syntax writes.
            (
                r#"(first-frame "Screen" "B2:LG199" Seed!B2 0)"#,
                &[r#"(formula "Screen" "B2:LG199" "=IF(Clock!$B$1=1,Seed!B2,0)")"#],
            ),
            (
                r#"(first-frame "Screen" "C2" (+ 1 2) Screen.last!C2)"#,
                &[r#"(formula "Screen" "C2" "=IF(Clock!$B$1=1,1+2,Screen.last!C2)")"#],
            ),
            // ENGINE.9's verb: first-frame over a board's interior, its range
            // computed from the board's size: the window's, the smallest
            // board with an interior, and the size ladder's top rung.
            (
                r#"(interior 320 200 "Screen" Seed!B2 0)"#,
                &[r#"(formula "Screen" "B2:LG199" "=IF(Clock!$B$1=1,Seed!B2,0)")"#],
            ),
            (
                r#"(interior 3 3 "Screen" 1 Screen.last!B2)"#,
                &[r#"(formula "Screen" "B2:B2" "=IF(Clock!$B$1=1,1,Screen.last!B2)")"#],
            ),
            (
                r#"(interior 1280 800 "Screen" 0 1)"#,
                &[r#"(formula "Screen" "B2:AWE799" "=IF(Clock!$B$1=1,0,1)")"#],
            ),
            (
                r#"(pressed "Score" "C1:C10" Input!B1)"#,
                &[r#"(formula "Score" "C1:C10" "=IF(AND(Input!B1=1,Input.last!B1=0),1,0)")"#],
            ),
            // A $ reference's twin.
            (
                r#"(pressed "Score" "C11" Input!$B$13)"#,
                &[r#"(formula "Score" "C11" "=IF(AND(Input!$B$13=1,Input.last!$B$13=0),1,0)")"#],
            ),
            (
                r#"(count "Tally" "B1:E10" Input!B1)"#,
                &[r#"(formula "Tally" "B1:E10" "=Tally.last!B1+Input!B1")"#],
            ),
            // The rising edge as a test, an expression macro inside a verb's
            // piece: the input card's count of presses (KIT.5).
            (
                r#"(count "Tally" "B1:E10" (if (edge Input!B1) 1 0))"#,
                &[
                    r#"(formula "Tally" "B1:E10" "=Tally.last!B1+IF(AND(Input!B1=1,Input.last!B1=0),1,0)")"#,
                ],
            ),
            // A reference's twin as an expression, the formula syntax's last
            // (KIT.6's third slice, where twin-of walked the characters), and a
            // sheet whose name needs quotes, its twin quoted as Excel quotes it.
            (
                r#"(rule "S" "A1" (last Input!$B$5))"#,
                &[r#"(formula "S" "A1" "=Input.last!$B$5")"#],
            ),
            (
                r#"(rule "S" "A1" (+ (its-last "Tally" "B1:E10") (its-last "I NON" "A3")))"#,
                &[r#"(formula "S" "A1" "=Tally.last!B1+'I NON.last'!A3")"#],
            ),
            (
                r#"(hold "I NON" "A3" (= Input!B1 1) 0)"#,
                &[r#"(formula "I NON" "A3" "=IF(Input!B1=1,0,'I NON.last'!A3)")"#],
            ),
            // The plain formula row from an expression, alone and over one
            // sheet; a text stays a text.
            (
                r#"(rule "S" "A1" (mod Clock!$B$1 16))"#,
                &[r#"(formula "S" "A1" "=MOD(Clock!$B$1,16)")"#],
            ),
            // cells and formulas over the same entries, an address or a range
            // and its value or its formula's text, each part named in the
            // loop (vla-lang 0.14.0, Frazaro's VLA.16).
            (
                r#"(cells "S" ("A1" 1) ("B1:B2" "x"))"#,
                &[r#"(cell "S" "A1" 1)"#, r#"(cell "S" "B1:B2" "x")"#],
            ),
            (
                r#"(formulas "S" ("A1" "=1+2") ("B1:B2" (formula-expand (mod Clock!$B$1 16))))"#,
                &[
                    r#"(formula "S" "A1" "=1+2")"#,
                    r#"(formula "S" "B1:B2" "=MOD(Clock!$B$1,16)")"#,
                ],
            ),
            (
                r#"(rules "S" ("A1" (+ 1 2)) ("B1:B2" "x"))"#,
                &[
                    r#"(formula "S" "A1" "=1+2")"#,
                    r#"(formula "S" "B1:B2" "=\"x\"")"#,
                ],
            ),
            // A range in two-letter columns, and the grid's last cell alone.
            (
                r#"(count "Screen" "LG1:LH200" 1)"#,
                &[r#"(formula "Screen" "LG1:LH200" "=Screen.last!LG1+1")"#],
            ),
            (
                r#"(count "Screen" "XFD1048576" 1)"#,
                &[r#"(formula "Screen" "XFD1048576" "=Screen.last!XFD1048576+1")"#],
            ),
            (
                r#"(hold "Tally" "B11:B12" (> Input!B11 0) Input!B11)"#,
                &[r#"(formula "Tally" "B11:B12" "=IF(Input!B11>0,Input!B11,Tally.last!B11)")"#],
            ),
            (
                r#"(dice "Tally" "B19")"#,
                &[
                    r#"(formula "Tally" "B19" "=IF(Clock!B1=1,Clock!B3,MOD(Tally.last!B19*16807,2147483647))")"#,
                ],
            ),
            // CART.4's verbs: every over a count, the page's clock divider
            // over the frame with a number for n, and since over a range.
            (
                r#"(every "State" "B7" State!B2 State!B18)"#,
                &[r#"(formula "State" "B7" "=IF(MOD(State!B2,State!B18)=0,1,0)")"#],
            ),
            (
                r#"(every "Patch" "B2" Clock!B1 15)"#,
                &[r#"(formula "Patch" "B2" "=IF(MOD(Clock!B1,15)=0,1,0)")"#],
            ),
            (
                r#"(since "State" "B2" (<> State!B1 State.last!B1))"#,
                &[r#"(formula "State" "B2" "=IF(State!B1<>State.last!B1,0,State.last!B2+1)")"#],
            ),
            // KIT.6's expressions a piece may hold: within, a test of two
            // bounds, and priority, the nested IFs of a choice by the first
            // test that holds.
            (
                r#"(rule "S" "A1" (within Input!B11 2 5))"#,
                &[r#"(formula "S" "A1" "=AND(Input!B11>=2,Input!B11<=5)")"#],
            ),
            (
                r#"(rule "S" "A1" (priority ((= Input!B11 1) "one") ((= Input!B11 2) "two") (else "many")))"#,
                &[
                    r#"(formula "S" "A1" "=IF(Input!B11=1,\"one\",IF(Input!B11=2,\"two\",\"many\"))")"#,
                ],
            ),
            // A test that is a bare reference is a test, never the else.
            (
                r#"(rule "S" "A1" (priority (Input!B5 1) (else 0)))"#,
                &[r#"(formula "S" "A1" "=IF(Input!B5,1,0)")"#],
            ),
            // No else answers #N/A, as IFS does when no test holds; an else
            // alone is its value.
            (
                r#"(rule "S" "A1" (priority ((> Input!B11 0) 1)))"#,
                &[r#"(formula "S" "A1" "=IF(Input!B11>0,1,#N/A)")"#],
            ),
            (
                r#"(rule "S" "A1" (priority (else 7)))"#,
                &[r#"(formula "S" "A1" "=7")"#],
            ),
            // Both inside a verb's piece, beside edge.
            (
                r#"(hold "S" "B2" (edge Input!B5) (priority ((within Input!B11 1 3) 1) (else 2)))"#,
                &[
                    r#"(formula "S" "B2" "=IF(AND(Input!B5=1,Input.last!B5=0),IF(AND(Input!B11>=1,Input!B11<=3),1,2),S.last!B2)")"#,
                ],
            ),
            // A defined name in a piece, read as the name it is.
            (
                r#"(since "Patch" "B8:C8" (= (ref "beat") 1))"#,
                &[r#"(formula "Patch" "B8:C8" "=IF(beat=1,0,Patch.last!B8+1)")"#],
            ),
            // The Write sheet's row: its target, its address while a test
            // holds, its value, each a piece named in the call (KIT.6's
            // second slice, over the language's named pieces) and in any
            // order; an address a text, or a range's.
            (
                r#"(put "Write" "A2" (sheet "Tally") (when (edge Input!B13)) (address "B20") (value Clock!B1))"#,
                &[
                    r#"(cell "Write" "A2" "Tally")"#,
                    r#"(formula "Write" "B2" "=IF(AND(Input!B13=1,Input.last!B13=0),\"B20\",\"\")")"#,
                    r#"(formula "Write" "C2" "=Clock!B1")"#,
                ],
            ),
            (
                r#"(on "Write" (put "A3" (value 0) (address "A1:O7") (when (= State!B1 4)) (sheet "Tower")))"#,
                &[
                    r#"(cell "Write" "A3" "Tower")"#,
                    r#"(formula "Write" "B3" "=IF(State!B1=4,\"A1:O7\",\"\")")"#,
                    r#"(formula "Write" "C3" "=0")"#,
                ],
            ),
            // KIT.6's third slice: a block's names, a word that is its own label
            // and a label with its word, each naming the cell beside its label;
            // a word read bare, by its twin and anchored, in the forms after.
            (
                r#"(names "State" "A1" phase ("stopped at" stopped-at)) (rule "T" "A1" (if (= phase 1) stopped-at (last phase)))"#,
                &[
                    r#"(cell "State" "A1" "phase")"#,
                    r#"(cell "State" "A2" "stopped at")"#,
                    r#"(formula "T" "A1" "=IF(State!B1=1,State!B2,State.last!B1)")"#,
                ],
            ),
            (
                r#"(names "S" "C3" speed) (rule "T" "A1:B2" (* 2 (absolute speed)))"#,
                &[
                    r#"(cell "S" "C3" "speed")"#,
                    r#"(formula "T" "A1:B2" "=2*S!$D$3")"#,
                ],
            ),
            // A verb's row at a word: rule, count and pressed, each written
            // where the word's cell is.
            (
                r#"(names "State" "A1" phase stop) (at stop (rule (if (= (last phase) 1) 1 0)))"#,
                &[
                    r#"(cell "State" "A1" "phase")"#,
                    r#"(cell "State" "A2" "stop")"#,
                    r#"(formula "State" "B2" "=IF(State.last!B1=1,1,0)")"#,
                ],
            ),
            (
                r#"(names "Tally" "A1" games held press) (at games (count Input!B9)) (at press (pressed held))"#,
                &[
                    r#"(cell "Tally" "A1" "games")"#,
                    r#"(cell "Tally" "A2" "held")"#,
                    r#"(cell "Tally" "A3" "press")"#,
                    r#"(formula "Tally" "B1" "=Tally.last!B1+Input!B9")"#,
                    r#"(formula "Tally" "B3" "=IF(AND(Tally!B2=1,Tally.last!B2=0),1,0)")"#,
                ],
            ),
            // The devices a cartridge reads, each word asked for: the Input's,
            // the Clock's, the two labels that are other words, and a word no
            // device has, a row the load refuses.
            (
                r#"(devices a mouse-left frame) (rule "S" "A1" (if (= frame 1) 0 (max a mouse-left)))"#,
                &[r#"(formula "S" "A1" "=IF(Clock!B1=1,0,MAX(Input!B5,Input!B13))")"#],
            ),
            (
                r#"(devices select-button sheet-shown seed) (rule "S" "A1" (& select-button sheet-shown seed))"#,
                &[r#"(formula "S" "A1" "=Input!B10&Input!B19&Clock!B3")"#],
            ),
            (r#"(devices z)"#, &[r#"(not-a-device z)"#]),
            // The Palette, a row a color and its name, its index its place
            // from 0.
            (
                r##"(palette ("#000000" "black") ("#0000AA" "blue"))"##,
                &[
                    r#"(cell "Palette" "A1" 0)"#,
                    r##"(cell "Palette" "B1" "#000000")"##,
                    r#"(cell "Palette" "C1" "black")"#,
                    r#"(cell "Palette" "A2" 1)"#,
                    r##"(cell "Palette" "B2" "#0000AA")"##,
                    r#"(cell "Palette" "C2" "blue")"#,
                ],
            ),
            // The look map, a format and a look a fill from 0; a still Camera.
            (
                r#"(looks "S" "112233" "AABBCC")"#,
                &[
                    r#"(format 1 "112233" general nowrap)"#,
                    r#"(look "S" 0 1)"#,
                    r#"(format 2 "AABBCC" general nowrap)"#,
                    r#"(look "S" 1 2)"#,
                ],
            ),
            (
                r#"(camera 3 5)"#,
                &[
                    r#"(cell "Camera" "A1" "row")"#,
                    r#"(cell "Camera" "B1" 3)"#,
                    r#"(cell "Camera" "A2" "column")"#,
                    r#"(cell "Camera" "B2" 5)"#,
                ],
            ),
            // The cell a page keeps in view (ENGINE.55), each piece an expression.
            (
                r#"(follow State!B46 (+ State!B47 1))"#,
                &[
                    r#"(cell "Camera" "A4" "follow-row")"#,
                    r#"(formula "Camera" "B4" "=State!B46")"#,
                    r#"(cell "Camera" "A5" "follow-column")"#,
                    r#"(formula "Camera" "B5" "=State!B47+1")"#,
                ],
            ),
            // The frame a change of the program waits for (IDE.1): its
            // expression in the Clock's fourth row, the label the engine's.
            (
                r#"(beat (= (mod Clock!B1 16) 15))"#,
                &[r#"(formula "Clock" "B4" "=MOD(Clock!B1,16)=15")"#],
            ),
            // CART.5's lifts: the expressions four cartridges wrote alike by
            // hand. The start, anchored, so that it stands in a fill; a value
            // held within two bounds; a number typed, held, or its whole part,
            // or another value where the cell holds none; and the next die.
            (
                r#"(rule "S" "A1:B2" (if (the-start) 0 (held-within (+ S.last!A1 1) 0 9)))"#,
                &[r#"(formula "S" "A1:B2" "=IF(Clock!$B$1=1,0,MAX(0,MIN(9,S.last!A1+1)))")"#],
            ),
            (
                r#"(rule "S" "A1" (number-typed Pace!B2 1 60 30))"#,
                &[r#"(formula "S" "A1" "=IF(ISNUMBER(Pace!B2),MAX(1,MIN(60,Pace!B2)),30)")"#],
            ),
            (
                r#"(rule "S" "A1" (whole-typed Pace!B2 1 60 30))"#,
                &[r#"(formula "S" "A1" "=IF(ISNUMBER(Pace!B2),MAX(1,MIN(60,INT(Pace!B2))),30)")"#],
            ),
            (
                r#"(rule "S" "A2:A9" (next-die A1))"#,
                &[r#"(formula "S" "A2:A9" "=MOD(A1*16807,2147483647)")"#],
            ),
            // Version 12's two sheets: their headers; a node and its settings
            // by their words, a number a cell and a list a formula; a setting
            // the Nodes sheet has no column for, a row the load refuses; and a
            // cable, with a level and without.
            (
                r#"(graph)"#,
                &[
                    r#"(cell "Nodes" "A1" "node")"#,
                    r#"(cell "Nodes" "B1" "kind")"#,
                    r#"(cell "Nodes" "C1" "frequency")"#,
                    r#"(cell "Nodes" "D1" "q")"#,
                    r#"(cell "Nodes" "E1" "boost")"#,
                    r#"(cell "Nodes" "F1" "time")"#,
                    r#"(cell "Nodes" "G1" "level")"#,
                    r#"(cell "Nodes" "H1" "pan")"#,
                    r#"(cell "Cables" "A1" "from")"#,
                    r#"(cell "Cables" "B1" "to")"#,
                    r#"(cell "Cables" "C1" "level")"#,
                ],
            ),
            (
                r#"(graph-node 2 "warmth" "lowpass") (graph-setting 2 "frequency" (+ Patch!$B$4 12)) (graph-setting 2 "q" -6) (graph-setting 2 "boost" 3) (graph-setting 2 "time" 0.25) (graph-setting 2 "level" (* 0.5 Patch!$B$5)) (graph-setting 2 "pan" 0.5)"#,
                &[
                    r#"(cell "Nodes" "A2" "warmth")"#,
                    r#"(cell "Nodes" "B2" "lowpass")"#,
                    r#"(formula "Nodes" "C2" "=Patch!$B$4+12")"#,
                    r#"(cell "Nodes" "D2" -6)"#,
                    r#"(cell "Nodes" "E2" 3)"#,
                    r#"(cell "Nodes" "F2" 0.25)"#,
                    r#"(formula "Nodes" "G2" "=0.5*Patch!$B$5")"#,
                    r#"(cell "Nodes" "H2" 0.5)"#,
                ],
            ),
            // A node's kind a formula, as the rack's filters write their mode.
            (
                r#"(graph-node 3 "filter 1" (if (= Patch!$B$180 "notch") "notch" "lowpass"))"#,
                &[
                    r#"(cell "Nodes" "A3" "filter 1")"#,
                    r#"(formula "Nodes" "B3" "=IF(Patch!$B$180=\"notch\",\"notch\",\"lowpass\")")"#,
                ],
            ),
            (
                r#"(graph-setting 2 "volume" 1)"#,
                &[r#"(not-a-node-setting "volume")"#],
            ),
            (
                r#"(graph-cable 2 1 "warmth") (graph-cable-at 3 "warmth" "out" (* 0.5 Patch!$B$5)) (graph-cable-at 4 "warmth" "echo" 0.25)"#,
                &[
                    r#"(cell "Cables" "A2" 1)"#,
                    r#"(cell "Cables" "B2" "warmth")"#,
                    r#"(cell "Cables" "A3" "warmth")"#,
                    r#"(cell "Cables" "B3" "out")"#,
                    r#"(formula "Cables" "C3" "=0.5*Patch!$B$5")"#,
                    r#"(cell "Cables" "A4" "warmth")"#,
                    r#"(cell "Cables" "B4" "echo")"#,
                    r#"(cell "Cables" "C4" 0.25)"#,
                ],
            ),
            // Version 14's two sheets: their headers; a lane the port hears,
            // a piece left empty writing no cell, a number a cell and a list
            // a formula; and a lane it sends, its value a formula.
            (
                r#"(midi-in-heads) (midi-out-heads)"#,
                &[
                    r#"(cell "MidiIn" "A1" "kind")"#,
                    r#"(cell "MidiIn" "B1" "channel")"#,
                    r#"(cell "MidiIn" "C1" "number")"#,
                    r#"(cell "MidiIn" "D1" "value")"#,
                    r#"(cell "MidiOut" "A1" "kind")"#,
                    r#"(cell "MidiOut" "B1" "channel")"#,
                    r#"(cell "MidiOut" "C1" "number")"#,
                    r#"(cell "MidiOut" "D1" "value")"#,
                ],
            ),
            (
                r#"(midi-in 2 "key" "" "") (midi-in 3 "control" 1 74) (midi-in 4 "note" (if (= Patch!$B$4 0) "" Patch!$B$4) (+ Patch!$B$5 12))"#,
                &[
                    r#"(cell "MidiIn" "A2" "key")"#,
                    r#"(cell "MidiIn" "A3" "control")"#,
                    r#"(cell "MidiIn" "B3" 1)"#,
                    r#"(cell "MidiIn" "C3" 74)"#,
                    r#"(cell "MidiIn" "A4" "note")"#,
                    r#"(formula "MidiIn" "B4" "=IF(Patch!$B$4=0,\"\",Patch!$B$4)")"#,
                    r#"(formula "MidiIn" "C4" "=Patch!$B$5+12")"#,
                ],
            ),
            (
                r#"(midi-out 2 "note" 1 60 100) (midi-out 3 "bend" "" "" (* 8191 Patch!$B$6))"#,
                &[
                    r#"(cell "MidiOut" "A2" "note")"#,
                    r#"(cell "MidiOut" "B2" 1)"#,
                    r#"(cell "MidiOut" "C2" 60)"#,
                    r#"(cell "MidiOut" "D2" 100)"#,
                    r#"(cell "MidiOut" "A3" "bend")"#,
                    r#"(formula "MidiOut" "D3" "=8191*Patch!$B$6")"#,
                ],
            ),
            // A word alone is a formula too, read where it is written (the pin
            // to vla-lang 0.16.0, over the language's `word?`): a jack's word
            // in a node's setting, a cable's level and a lane's pieces. True
            // and false are values, written as they stand.
            (
                r#"(define cut (ref "cut")) (graph-setting 5 "frequency" cut) (graph-setting 5 "boost" true) (graph-setting 5 "time" false) (graph-cable-at 5 "warmth" "out" cut) (midi-in 5 "note" cut 60) (midi-out 5 "note" 1 cut cut)"#,
                &[
                    r#"(formula "Nodes" "C5" "=cut")"#,
                    r#"(cell "Nodes" "E5" true)"#,
                    r#"(cell "Nodes" "F5" false)"#,
                    r#"(cell "Cables" "A5" "warmth")"#,
                    r#"(cell "Cables" "B5" "out")"#,
                    r#"(formula "Cables" "C5" "=cut")"#,
                    r#"(cell "MidiIn" "A5" "note")"#,
                    r#"(formula "MidiIn" "B5" "=cut")"#,
                    r#"(cell "MidiIn" "C5" 60)"#,
                    r#"(cell "MidiOut" "A5" "note")"#,
                    r#"(cell "MidiOut" "B5" 1)"#,
                    r#"(formula "MidiOut" "C5" "=cut")"#,
                    r#"(formula "MidiOut" "D5" "=cut")"#,
                ],
            ),
            // Verbs inside on, the sheet named once.
            (
                r#"(on "Score" (pressed "C11" Input!B13) (count "D1:D2" 1))"#,
                &[
                    r#"(formula "Score" "C11" "=IF(AND(Input!B13=1,Input.last!B13=0),1,0)")"#,
                    r#"(formula "Score" "D1:D2" "=Score.last!D1+1")"#,
                ],
            ),
            // The picture (KIT.2): every hex digit along a row, each the
            // Palette's index it names.
            (
                r#"(picture "S" "B2" hex "0123456789abcdef")"#,
                &[
                    r#"(cell "S" "B2" 0)"#,
                    r#"(cell "S" "C2" 1)"#,
                    r#"(cell "S" "D2" 2)"#,
                    r#"(cell "S" "E2" 3)"#,
                    r#"(cell "S" "F2" 4)"#,
                    r#"(cell "S" "G2" 5)"#,
                    r#"(cell "S" "H2" 6)"#,
                    r#"(cell "S" "I2" 7)"#,
                    r#"(cell "S" "J2" 8)"#,
                    r#"(cell "S" "K2" 9)"#,
                    r#"(cell "S" "L2" 10)"#,
                    r#"(cell "S" "M2" 11)"#,
                    r#"(cell "S" "N2" 12)"#,
                    r#"(cell "S" "O2" 13)"#,
                    r#"(cell "S" "P2" 14)"#,
                    r#"(cell "S" "Q2" 15)"#,
                ],
            ),
            // A dot writes no cell; a short row, and an empty one.
            (
                r#"(picture "S" "B2" hex "1.2" "" ".3")"#,
                &[
                    r#"(cell "S" "B2" 1)"#,
                    r#"(cell "S" "D2" 2)"#,
                    r#"(cell "S" "C4" 3)"#,
                ],
            ),
            // A legend's every path: a dot's entry never read, a later entry,
            // a digit's key, a text and a truth value, the first of two
            // entries for one character. A key is a character, a text: the
            // entry is found by its head as written (assoc-expand), so a
            // number key, (7 true), holds no character.
            (
                r#"(picture "S" "A1" (("." 5) ("W" "wall") ("7" true) ("x" 1) ("x" 2)) ".W7x")"#,
                &[
                    r#"(cell "S" "B1" "wall")"#,
                    r#"(cell "S" "C1" true)"#,
                    r#"(cell "S" "D1" 1)"#,
                ],
            ),
            // A character no legend holds, an upper-case digit, a space or a
            // letter, is a row the load refuses, where its cell would be.
            (
                r#"(picture "S" "A1" hex "1F x")"#,
                &[
                    r#"(cell "S" "A1" 1)"#,
                    r#"(not-in-the-legend "S" "B1" "F")"#,
                    r#"(not-in-the-legend "S" "C1" " ")"#,
                    r#"(not-in-the-legend "S" "D1" "x")"#,
                ],
            ),
            (
                r#"(picture "S" "A1" (("O" 1)) "Oo")"#,
                &[
                    r#"(cell "S" "A1" 1)"#,
                    r#"(not-in-the-legend "S" "B1" "o")"#,
                ],
            ),
            (
                r#"(picture "S" "A1" ((7 true)) "7")"#,
                &[r#"(not-in-the-legend "S" "A1" "7")"#],
            ),
            // A picture inside on, a $ top-left, and the grid's last cells.
            (
                r#"(on "S" (picture "$B$2" hex "1"))"#,
                &[r#"(cell "S" "B2" 1)"#],
            ),
            (
                r#"(picture "S" "XFC1048575" hex "1." ".f")"#,
                &[
                    r#"(cell "S" "XFC1048575" 1)"#,
                    r#"(cell "S" "XFD1048576" 15)"#,
                ],
            ),
        ];
        for (call, want) in cases {
            let got = rows_of(call)
                .unwrap_or_else(|r| panic!("{call}: {} {}", r.refusal.id, r.refusal.text));
            assert_eq!(got, *want, "{call}");
        }
        // A verb's call is no piece of another's: each verb's row is a
        // formula-expand of its own, so one inside another is refused by
        // name (KIT.5), at the caller's line, the include on 1 and the
        // manifest on 2 to 7; a predicate two verbs share is an expression
        // macro, edge above, and stands in either.
        let r = rows_of("(count \"Tally\" \"B1\"\n  (pressed \"Tally\" \"B2\" Input!B1))")
            .expect_err("a verb nested in another");
        assert_eq!(r.refusal.id, "vla-formula-expand-nested");
        assert_eq!(r.line, 8);

        // put's pieces are the language's (VLA.9): one left out, and one put
        // does not declare, are each refused by name at the caller's line.
        let r = rows_of(r#"(put "Write" "A2" (sheet "Tally") (when 1) (address "B20"))"#)
            .expect_err("a piece left out");
        assert_eq!(r.refusal.id, "vla-macro-piece-missing");
        assert_eq!(r.line, 8);
        let r = rows_of(
            r#"(put "Write" "A2" (sheet "Tally") (when 1) (address "B20") (value 1) (what 1))"#,
        )
        .expect_err("a piece put does not declare");
        assert_eq!(r.refusal.id, "vla-macro-piece-unknown");
        assert_eq!(r.line, 8);

        // An entry's parts are named in its loop (vla-lang 0.14.0,
        // Frazaro's VLA.16): an entry of another size is refused by name at
        // the caller's line, the entry shown, where a read by position took
        // a longer entry's first two parts and refused a shorter one only by
        // car of an empty list.
        for (call, entry) in [
            (r#"(cells "S" ("A1" 1 2))"#, r#"("A1" 1 2)"#),
            (r##"(palette ("#000000"))"##, r##"("#000000")"##),
        ] {
            let r = rows_of(call).expect_err(call);
            assert_eq!(r.refusal.id, "vla-each-entry-shape", "{call}");
            assert_eq!(r.line, 8, "{call}");
            assert!(r.refusal.text.contains(entry), "{call}: {}", r.refusal.text);
        }

        // A list is a loop, one application and no chain (KIT.6's second
        // slice): a run of cells and a picture's rows each go past the 2,499
        // entries a walk's chain of 5,000 links held.
        let entries: String = (1..=5_000).map(|r| format!(" (\"A{r}\" {r})")).collect();
        let got = rows_of(&format!("(cells \"S\"{entries})"))
            .unwrap_or_else(|r| panic!("5,000 cells: {} {}", r.refusal.id, r.refusal.text));
        assert_eq!(got.len(), 5_000);
        assert_eq!(got[4_999], r#"(cell "S" "A5000" 5000)"#);
        let rows: String = (0..2_500).map(|_| " \"1\"").collect();
        let got = rows_of(&format!("(picture \"S\" \"A1\" hex{rows})"))
            .unwrap_or_else(|r| panic!("2,500 rows: {} {}", r.refusal.id, r.refusal.text));
        assert_eq!(got.len(), 2_500);
        assert_eq!(got[2_499], r#"(cell "S" "A2500" 1)"#);

        // A character no legend holds: the pass judges no row, and the load
        // refuses the first such row at its own line of the cartridge, the
        // banner on 1, the manifest on 2 to 7 and the picture's 1 on 8.
        let source =
            format!("(include \"../common.vla\")\n{MANIFEST}(picture \"S\" \"A1\" hex \"1x\")\n");
        let e = expand(&source, "cartridges/kit/kit.source.vla", &fs).expect("no row judged");
        let r = Cartridge::load(&e.text, "kit.vla", e.text.len()).expect_err("the load refuses");
        assert_eq!(r.refusal.id, "grid-row-unknown");
        assert_eq!(r.line, 9);
        assert!(
            r.refusal.text.contains("(not-in-the-legend ...)"),
            "{}",
            r.refusal.text
        );
        assert_eq!(
            lf(&e.text).lines().nth(8),
            Some(r#"(not-in-the-legend "S" "B1" "x")"#)
        );

        // A word alone that names nothing, a node's kind written without its
        // quotes, is the pass's to refuse, at the call's line and in the
        // formula syntax's own words: before the writers took a word alone it
        // was a cell's row holding a word, which the load refused.
        let r =
            rows_of(r#"(graph-node 2 "warmth" lowpass)"#).expect_err("a word that names nothing");
        assert_eq!(r.refusal.id, "vla-formula-word-free");
        assert_eq!(r.line, 8);
        assert!(r.refusal.text.contains("'lowpass'"), "{}", r.refusal.text);

        // A legend that is no list of entries is the pass's to refuse, at the
        // call's line: the text "hex" is not the name hex, and assoc-expand
        // takes a list of entries.
        let r = rows_of(r#"(picture "S" "A1" "hex" "1")"#).expect_err("a text for a legend");
        assert_eq!(r.refusal.id, "vla-expand-expected-list");
        assert_eq!(r.line, 8);

        // The Screen's extent: a row as wide as the plane's 320 columns and a
        // column as tall as its 200 rows, each cell a row of its own.
        fn letters(mut column: u32) -> String {
            let mut out = Vec::new();
            while column > 0 {
                column -= 1;
                out.push(b'A' + (column % 26) as u8);
                column /= 26;
            }
            out.reverse();
            String::from_utf8(out).expect("letters")
        }
        let mut call = format!(
            "(picture \"Screen\" \"A1\" hex\n  \"{}\"\n",
            "1".repeat(320)
        );
        for _ in 2..=200 {
            call.push_str("  \"1\"\n");
        }
        call.push(')');
        let want: Vec<String> = (1..=320)
            .map(|c| format!("(cell \"Screen\" \"{}1\" 1)", letters(c)))
            .chain((2..=200).map(|r| format!("(cell \"Screen\" \"A{r}\" 1)")))
            .collect();
        let got = rows_of(&call)
            .unwrap_or_else(|r| panic!("the Screen's extent: {} {}", r.refusal.id, r.refusal.text));
        assert_eq!(got[319], r#"(cell "Screen" "LH1" 1)"#);
        assert_eq!(got[got.len() - 1], r#"(cell "Screen" "A200" 1)"#);
        assert_eq!(got, want);
    }

    /// The rack's modules take their pieces by name (`CART.5`'s lifts, over
    /// the language's named pieces, Frazaro's `VLA.9`): a knob left out takes
    /// the module's own default, the value its circuit falls back to, and a
    /// trigger left out 0, so that a patch of the places, the jacks and the
    /// tables alone writes the rows a patch with every default written out
    /// writes; the pieces stand in any order; and a place left out is refused
    /// by name at the call's line.
    #[test]
    fn the_rack_s_knobs_left_out_take_their_defaults() {
        let (Some(kit), Some(rack)) = (
            crate::repository::read("common.vla"),
            crate::repository::read("modular.vla"),
        ) else {
            return;
        };
        let fs = files(&[
            ("cartridges/common.vla", kit.as_str()),
            ("cartridges/modular.vla", rack.as_str()),
        ]);
        let head = format!(
            "(include \"../common.vla\")\n(include \"../modular.vla\")\n{MANIFEST}(parameter rack-zoom 1)\n"
        );
        let patch_of = |calls: &str| -> Result<String, LineRefusal> {
            let source = format!("{head}{calls}\n");
            expand(&source, "cartridges/patch/patch.source.vla", &fs).map(|e| lf(&e.text))
        };
        // Each module that has a knob: its places, its jacks and its tables
        // alone, then the same call with every knob's default written out.
        let cases: &[(&str, &str, &str)] = &[
            (
                "the clock",
                r#"(clock (tab "T") (block 3) (pulse-jack p) (step-jack s) (steps-jack ss) (downbeat-jack d) (bars-jack bb) (bar-end-jack be)"#,
                r#" (frames-a-step 9) (steps-a-bar 16)"#,
            ),
            (
                "the tracker",
                r#"(steps-grid (tab "T") (block 3) (jacks (g_1 g_2 g_3 g_4)) (lines (("a" (1 2)) ("b" (3 4)) ("c" (5 6)) ("d" (7 8))))"#,
                r#" (density 1) (clock-in 0) (column-in 1)"#,
            ),
            (
                "the random module",
                r#"(random (tab "T") (block 3) (loop-jack l) (moved-jack m) (held-1-jack h_1) (held-2-jack h_2) (noise-jack n)"#,
                r#" (loop-length 8) (chance-of-a-change 0.1) (clocks-a-move 2) (clock-in 0) (hold-1-on 0) (hold-2-on 0)"#,
            ),
            (
                "the weather",
                r#"(chaos (tab "T") (block 3) (x-jack cx) (y-jack cy) (z-jack cz)"#,
                r#" (speed 0.0015) (sigma 10) (rho 28) (beta 2.6667)"#,
            ),
            (
                "the chords",
                r#"(harmony (tab "T") (block 3) (chord-jack ch) (tone-jacks (t_1 t_2 t_3 t_4 t_5 t_6 t_7 t_8)) (note-jacks (n_a n_b n_c)) (chords (("one" (57 60 64 69 72 76 81 84))))"#,
                r#" (bars-a-chord 4) (chords-in-use 4) (transpose 0) (bar-in 0) (voltages-in (0 0 0))"#,
            ),
            (
                "the voices",
                r#"(voices (tab "T") (block 3) (jacks (p_1 p_2 p_3 p_4)) (channels ((sine 60 1 0) (sine 60 1 0) (sine 60 1 0) (sine 60 1 0)))"#,
                r#" (master 0.8)"#,
            ),
            (
                "the form",
                r#"(scenes (tab "T") (block 3) (scene-jack sc) (macro-jacks (m_1 m_2 m_3 m_4)) (macro-heads ("a" "b" "c" "d")) (sections (("one" 8 0.5 0.5 0.5 0.5)))"#,
                r#" (bar-in 0) (sections-in-use 1) (glide-seconds 20)"#,
            ),
            (
                "the echo",
                r#"(echo (tab "T") (block 3) (nodes-from 2) (cables-from 2) (node "echo")"#,
                r#" (time 0.45) (feedback 0.45) (tone 88) (level 0.5) (width 0.7)"#,
            ),
            (
                "the space",
                r#"(space (tab "T") (block 3) (nodes-from 2) (cables-from 2) (node "space")"#,
                r#" (size 1.5) (decay 0.9) (damping 100) (level 0.5) (width 0.8)"#,
            ),
            (
                "the keyboard",
                r#"(keyboard (tab "T") (block 3) (lanes-from 2) (key-jack k_n) (offset-jack k_o) (velocity-jack k_v) (gate-jack k_g) (trigger-jack k_t) (bend-jack k_b) (knob-1-jack kn_1) (knob-2-jack kn_2) (knob-3-jack kn_3) (knob-4-jack kn_4)"#,
                r#" (channel 0) (middle-key 60) (bend-range 2) (controller-1 1) (controller-2 74) (controller-3 71) (controller-4 7)"#,
            ),
        ];
        for (what, places, knobs) in cases {
            let bare = patch_of(&format!("{places})"))
                .unwrap_or_else(|r| panic!("{what}, bare: {} {}", r.refusal.id, r.refusal.text));
            let written = patch_of(&format!("{places}{knobs})"))
                .unwrap_or_else(|r| panic!("{what}, written: {} {}", r.refusal.id, r.refusal.text));
            assert_eq!(bare, written, "{what}");
            // A knob's piece before a place's: the same rows.
            let open = places.find(' ').expect("a call's name and its pieces");
            let turned = format!("{}{knobs}{})", &places[..open], &places[open..]);
            let turned = patch_of(&turned)
                .unwrap_or_else(|r| panic!("{what}, turned: {} {}", r.refusal.id, r.refusal.text));
            assert_eq!(turned, written, "{what}, its pieces in another order");
        }
        // The echo's knobs as its tab shows them: each default in its cell.
        let echo =
            patch_of(r#"(echo (tab "T") (block 3) (nodes-from 2) (cables-from 2) (node "echo"))"#)
                .expect("the echo");
        for row in [
            r#"(cell "T" "B4" 0.45)"#,
            r#"(cell "T" "B5" 0.45)"#,
            r#"(cell "T" "B6" 88)"#,
            r#"(cell "T" "B7" 0.5)"#,
            r#"(cell "T" "B8" 0.7)"#,
        ] {
            assert!(echo.lines().any(|l| l == row), "{row}");
        }
        // A place has no default: left out, it is refused by name at the
        // call's line, the two includes on 1 and 2, the manifest on 3 to 8,
        // the zoom on 9 and the call on 10. So is a piece no module declares.
        let r = patch_of(r#"(echo (tab "T") (nodes-from 2) (cables-from 2) (node "echo"))"#)
            .expect_err("the echo's block left out");
        assert_eq!(r.refusal.id, "vla-macro-piece-missing");
        assert_eq!(r.line, 10);
        assert!(r.refusal.text.contains("block"), "{}", r.refusal.text);
        let r = patch_of(
            r#"(echo (tab "T") (block 3) (nodes-from 2) (cables-from 2) (node "echo") (wetness 1))"#,
        )
        .expect_err("a piece the echo does not declare");
        assert_eq!(r.refusal.id, "vla-macro-piece-unknown");
        assert_eq!(r.line, 10);
    }
}
