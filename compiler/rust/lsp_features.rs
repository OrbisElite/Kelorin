//! ==========================================================================
//! KELORIN / Language server features
//!
//! File     : compiler/rust/lsp_features.rs
//! Purpose  : Answer completion, hover, call help, symbol, definition, and
//!            reference requests.
//! Contract : Reads documents without changing them. Unknown or incomplete
//!            requests produce an empty answer, never a failure.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    builtin_docs::{self, BuiltinDoc, BUILTIN_DOCS},
    json::Json,
    lsp_text::LineIndex,
    navigate::{self, Documents, Target},
    outline::{Declaration, Outline, Role, Token, KEYWORDS},
};

/// Members of the `initialize` capabilities object that this module serves.
pub const CAPABILITIES: &str = "\"definitionProvider\":true,\"referencesProvider\":true,\"hoverProvider\":true,\"documentSymbolProvider\":true,\"completionProvider\":{\"triggerCharacters\":[\".\"]},\"signatureHelpProvider\":{\"triggerCharacters\":[\"(\",\",\"]}";

// Numbers assigned by the protocol.
const COMPLETION_FUNCTION: usize = 3;
const COMPLETION_VARIABLE: usize = 6;
const COMPLETION_MODULE: usize = 9;
const COMPLETION_KEYWORD: usize = 14;
const COMPLETION_CONSTANT: usize = 21;
const SYMBOL_MODULE: usize = 2;
const SYMBOL_FUNCTION: usize = 12;
const SYMBOL_VARIABLE: usize = 13;
const SYMBOL_CONSTANT: usize = 14;

/// A document together with the cursor of one request.
struct View<'a> {
    uri: &'a str,
    outline: Outline<'a>,
    lines: LineIndex<'a>,
    offset: usize,
    documents: &'a Documents,
}

/// Answer a feature request, or return `None` when the method is not one.
pub fn handle(method: &str, params: &Json, documents: &Documents) -> Option<Json> {
    let answer: fn(&View, &Json) -> Option<Json> = match method {
        "textDocument/completion" => |view, _| Some(completion(view)),
        "textDocument/hover" => |view, _| hover(view),
        "textDocument/signatureHelp" => |view, _| signature_help(view),
        "textDocument/documentSymbol" => |view, _| Some(symbols(view)),
        "textDocument/definition" => |view, _| definition(view),
        "textDocument/references" => |view, params| Some(references(view, params)),
        _ => return None,
    };
    let view = View::open(params, documents);
    Some(
        view.and_then(|view| answer(&view, params))
            .unwrap_or(Json::Null),
    )
}

impl<'a> View<'a> {
    fn open(params: &'a Json, documents: &'a Documents) -> Option<Self> {
        let uri = params.text_at(&["textDocument", "uri"])?;
        let source = documents.get(uri)?;
        let lines = LineIndex::new(source);
        let line = params.index_at(&["position", "line"]).unwrap_or(0);
        let character = params.index_at(&["position", "character"]).unwrap_or(0);
        Some(Self {
            uri,
            outline: Outline::new(source),
            offset: lines.offset(line, character),
            lines,
            documents,
        })
    }

    fn location(&self, token: &Token) -> Json {
        location(self.uri, &self.lines, token.start, token.end)
    }
}

fn location(uri: &str, lines: &LineIndex, start: usize, end: usize) -> Json {
    Json::object([("uri", Json::text(uri)), ("range", lines.range(start, end))])
}

fn markdown(value: String) -> Json {
    Json::object([
        ("kind", Json::text("markdown")),
        ("value", Json::Text(value)),
    ])
}

// ---------------------------------------------------------------- Signatures

fn builtin_signature(item: &BuiltinDoc) -> String {
    format!(
        "{}({}) -> {}",
        item.name,
        item.parameters.join(", "),
        item.result
    )
}

fn signature(item: &Declaration) -> String {
    let export = if item.exported { "export " } else { "" };
    match item.role {
        Role::Function => format!("{export}fn {}({})", item.name, item.parameters.join(", ")),
        Role::Constant => format!("{export}let {}", item.name),
        Role::Variable => format!("{export}var {}", item.name),
        Role::Parameter => format!("parameter {}", item.name),
        Role::Module => format!("import \"{}\" as {}", item.path, item.name),
    }
}

// ---------------------------------------------------------------- Completion

fn completion(view: &View) -> Json {
    let outline = &view.outline;
    if outline.is_prose(view.offset) {
        return Json::List(Vec::new());
    }
    // The word being typed is replaced, so its context is the token before it.
    let next = outline
        .name_at(view.offset)
        .unwrap_or_else(|| outline.tokens.partition_point(|t| t.end <= view.offset));
    let before = next.checked_sub(1);
    if before.is_some_and(|i| outline.is_symbol(i, b'.')) {
        return Json::List(members(view, before.unwrap_or(0)));
    }
    // `fn |` expects a new name, while `fn|` is still the keyword itself.
    let finished = before.filter(|i| outline.tokens[*i].end < view.offset);
    let introduced_by = finished.map(|i| outline.word(i));
    if matches!(introduced_by, Some("fn" | "let" | "var" | "as" | "import")) {
        return Json::List(Vec::new());
    }
    Json::List(names(view))
}

fn members(view: &View, dot: usize) -> Vec<Json> {
    let module = navigate::member_owner(&view.outline, dot)
        .and_then(|alias| navigate::load(view.uri, alias, view.documents));
    let Some(module) = module else {
        return Vec::new();
    };
    let outline = Outline::new(&module.source);
    let public = outline.declarations.iter().filter(|item| item.exported);
    public.map(|item| declared_item(&outline, item)).collect()
}

fn names(view: &View) -> Vec<Json> {
    let visible = view.outline.visible(view.offset);
    let builtins = BUILTIN_DOCS
        .iter()
        .filter(|doc| visible.iter().all(|item| item.name != doc.name));
    let mut items: Vec<Json> = visible
        .iter()
        .map(|item| declared_item(&view.outline, item))
        .collect();
    items.extend(builtins.map(|doc| {
        completion_item(
            doc.name,
            COMPLETION_FUNCTION,
            &builtin_signature(doc),
            doc.summary,
        )
    }));
    items.extend(
        KEYWORDS
            .iter()
            .map(|word| completion_item(word, COMPLETION_KEYWORD, "keyword", "")),
    );
    items
}

fn declared_item(outline: &Outline, item: &Declaration) -> Json {
    let kind = match item.role {
        Role::Function => COMPLETION_FUNCTION,
        Role::Constant => COMPLETION_CONSTANT,
        Role::Variable | Role::Parameter => COMPLETION_VARIABLE,
        Role::Module => COMPLETION_MODULE,
    };
    completion_item(&item.name, kind, &signature(item), &outline.notes(item))
}

fn completion_item(label: &str, kind: usize, detail: &str, notes: &str) -> Json {
    let mut fields = vec![
        ("label".to_owned(), Json::text(label)),
        ("kind".to_owned(), Json::number(kind)),
        ("detail".to_owned(), Json::text(detail)),
    ];
    if !notes.is_empty() {
        fields.push(("documentation".to_owned(), markdown(notes.to_owned())));
    }
    Json::Object(fields)
}

// --------------------------------------------------------------------- Hover

fn hover(view: &View) -> Option<Json> {
    let token = view.outline.tokens[view.outline.name_at(view.offset)?];
    let (code, notes) = describe(view, navigate::target(&view.outline, view.offset)?)?;
    Some(Json::object([
        (
            "contents",
            markdown(format!("```kelorin\n{code}\n```\n\n{notes}")),
        ),
        ("range", view.lines.range(token.start, token.end)),
    ]))
}

/// Signature and notes of whatever a name stands for.
fn describe(view: &View, target: Target) -> Option<(String, String)> {
    match target {
        Target::Local(item) => Some((signature(item), view.outline.notes(item))),
        Target::Unbound(name) => {
            let doc = builtin_docs::find(name)?;
            Some((builtin_signature(doc), doc.summary.to_owned()))
        }
        Target::Member { alias, name } => {
            let module = navigate::load(view.uri, alias, view.documents)?;
            let outline = Outline::new(&module.source);
            let item = navigate::exported(&outline, name)?;
            Some((signature(item), outline.notes(item)))
        }
    }
}

// ----------------------------------------------------------------- Call help

fn signature_help(view: &View) -> Option<Json> {
    if view.outline.is_prose(view.offset) {
        return None;
    }
    let (callee, argument) = enclosing_call(&view.outline, view.offset)?;
    let start = view.outline.tokens[callee].start;
    let (label, parameters, notes) = callable(view, navigate::target(&view.outline, start)?)?;
    let parameters = parameters
        .into_iter()
        .map(|name| Json::object([("label", Json::Text(name))]));
    let signature = Json::object([
        ("label", Json::Text(label)),
        ("documentation", markdown(notes)),
        ("parameters", Json::List(parameters.collect())),
    ]);
    Some(Json::object([
        ("signatures", Json::List(vec![signature])),
        ("activeSignature", Json::number(0)),
        ("activeParameter", Json::number(argument)),
    ]))
}

/// The function name and argument position of the innermost open call.
fn enclosing_call(outline: &Outline, offset: usize) -> Option<(usize, usize)> {
    let mut commas = 0;
    let mut closed = 0usize;
    let last = outline.tokens.partition_point(|token| token.end <= offset);
    for index in (0..last).rev() {
        let is = |symbols: &[u8]| symbols.iter().any(|s| outline.is_symbol(index, *s));
        if is(b")]}") {
            closed += 1;
        } else if is(b"([{") && closed > 0 {
            closed -= 1;
        } else if closed > 0 {
            continue;
        } else if is(b";") {
            return None;
        } else if is(b",") {
            commas += 1;
        } else if is(b"[{") {
            // The cursor is in a nested literal; its commas are not arguments.
            commas = 0;
        } else if is(b"(") {
            let callee = index.checked_sub(1)?;
            let defines = callee > 0 && outline.word(callee - 1) == "fn";
            return (outline.is_name(callee) && !defines).then_some((callee, commas));
        }
    }
    None
}

fn callable(view: &View, target: Target) -> Option<(String, Vec<String>, String)> {
    let of = |outline: &Outline, item: &Declaration| {
        (item.role == Role::Function).then(|| {
            let label = format!("{}({})", item.name, item.parameters.join(", "));
            (label, item.parameters.clone(), outline.notes(item))
        })
    };
    match target {
        Target::Local(item) => of(&view.outline, item),
        Target::Unbound(name) => {
            let doc = builtin_docs::find(name)?;
            let parameters = doc.parameters.iter().map(|name| (*name).to_owned());
            Some((
                builtin_signature(doc),
                parameters.collect(),
                doc.summary.to_owned(),
            ))
        }
        Target::Member { alias, name } => {
            let module = navigate::load(view.uri, alias, view.documents)?;
            let outline = Outline::new(&module.source);
            of(&outline, navigate::exported(&outline, name)?)
        }
    }
}

// ------------------------------------------------------------------- Symbols

/// Top-level declarations, with functions nested inside functions below them.
fn symbols(view: &View) -> Json {
    let items = &view.outline.declarations;
    let top = items.iter().filter(|item| item.scope == 0);
    Json::List(top.map(|item| symbol(view, item)).collect())
}

fn symbol(view: &View, item: &Declaration) -> Json {
    let kind = match item.role {
        Role::Function => SYMBOL_FUNCTION,
        Role::Constant => SYMBOL_CONSTANT,
        Role::Variable | Role::Parameter => SYMBOL_VARIABLE,
        Role::Module => SYMBOL_MODULE,
    };
    let mut fields = vec![
        ("name".to_owned(), Json::text(item.name.as_str())),
        ("detail".to_owned(), Json::Text(signature(item))),
        ("kind".to_owned(), Json::number(kind)),
        ("range".to_owned(), view.lines.range(item.from, item.to)),
        (
            "selectionRange".to_owned(),
            view.lines.range(item.start, item.end),
        ),
    ];
    let inner = |other: &&Declaration| {
        other.role == Role::Function && item.start < other.from && other.to <= item.to
    };
    let functions: Vec<&Declaration> = view.outline.declarations.iter().filter(inner).collect();
    // Functions deeper than one level belong to the nested function instead.
    let direct = functions.iter().filter(|a| {
        !functions
            .iter()
            .any(|b| b.start < a.from && a.to <= b.to && b.start != a.start)
    });
    let children: Vec<Json> = direct.map(|item| symbol(view, item)).collect();
    if !children.is_empty() {
        fields.push(("children".to_owned(), Json::List(children)));
    }
    Json::Object(fields)
}

// ---------------------------------------------------------------- Navigation

fn definition(view: &View) -> Option<Json> {
    match navigate::target(&view.outline, view.offset)? {
        Target::Local(item) => Some(location(view.uri, &view.lines, item.start, item.end)),
        Target::Unbound(_) => None,
        Target::Member { alias, name } => {
            let module = navigate::load(view.uri, alias, view.documents)?;
            let outline = Outline::new(&module.source);
            let item = navigate::exported(&outline, name)?;
            let lines = LineIndex::new(&module.source);
            Some(location(&module.uri, &lines, item.start, item.end))
        }
    }
}

fn references(view: &View, params: &Json) -> Json {
    let outline = &view.outline;
    let mut tokens = match navigate::target(outline, view.offset) {
        Some(Target::Local(item)) => {
            let mut tokens = outline.uses_of(item);
            let declared = params.at(&["context", "includeDeclaration"]);
            if declared != Some(&Json::Bool(false)) {
                let name = outline.name_at(item.end).map(|i| outline.tokens[i]);
                tokens.extend(name);
            }
            tokens
        }
        Some(Target::Unbound(name)) => outline.unbound_uses(name),
        Some(Target::Member { alias, name }) => member_uses(outline, alias, name),
        None => Vec::new(),
    };
    tokens.sort_by_key(|token| token.start);
    Json::List(tokens.iter().map(|token| view.location(token)).collect())
}

fn member_uses(outline: &Outline, alias: &Declaration, name: &str) -> Vec<Token> {
    (2..outline.tokens.len())
        .filter(|i| outline.is_name(*i) && outline.word(*i) == name)
        .filter(|i| outline.is_symbol(*i - 1, b'.'))
        .filter(|i| {
            navigate::member_owner(outline, *i - 1).is_some_and(|item| item.start == alias.start)
        })
        .map(|i| outline.tokens[i])
        .collect()
}
