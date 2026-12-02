//! Index of the public API of the laravel-rust crates resolved in a project's `Cargo.lock`,
//! read from their sources in the cargo registry.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

use proc_macro2::{LineColumn, Span, TokenTree};
use rmcp::schemars;
use serde::Serialize;
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};
use syn::spanned::Spanned;
use syn::{Attribute, Expr, ExprLit, ImplItem, Item as SynItem, Lit, Meta, TraitItem, Visibility};

use crate::lock::PackageVersion;

const UMBRELLA: &str = "laravel-rust";
const MAX_SIGNATURE_LINES: usize = 40;
const MAX_DOC_CHARS: usize = 6000;
const MAX_MEMBERS: usize = 80;
/// Matches that carry their whole doc comment; the others carry its first paragraph.
const FULL_DOCS: usize = 3;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Module,
    Macro,
    AttributeMacro,
    DeriveMacro,
    Trait,
    Struct,
    Enum,
    Union,
    Type,
    Fn,
    Const,
    Static,
    Method,
    AssocType,
    AssocConst,
}

impl Kind {
    fn is_macro(self) -> bool {
        matches!(self, Kind::Macro | Kind::AttributeMacro | Kind::DeriveMacro)
    }

    fn is_member(self) -> bool {
        matches!(self, Kind::Method | Kind::AssocType | Kind::AssocConst)
    }
}

#[derive(Debug)]
struct Item {
    name: String,
    kind: Kind,
    signature: String,
    doc: String,
    file: PathBuf,
    line: usize,
    hidden: bool,
    module: usize,
    /// For members: the type or trait they belong to, once resolved.
    owner: Option<usize>,
    owner_name: Option<String>,
    /// For methods of `impl Trait for Type`: the trait's name.
    trait_name: Option<String>,
    /// Public paths from the `laravel` crate root, shortest first.
    paths: Vec<String>,
    /// Doc comment written on a `pub use` that re-exports the item.
    reexport_doc: Option<String>,
}

/// How far a name is visible: `pub(crate)`, `pub(super)` and `pub(in ..)` all count as the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Vis {
    Private,
    Crate,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    Item(usize),
    Module(usize),
}

#[derive(Debug)]
struct Entry {
    name: String,
    target: Target,
    vis: Vis,
    hidden: bool,
}

#[derive(Debug)]
struct Use {
    segments: Vec<String>,
    leading_colon: bool,
    /// The imported name, `None` for a glob.
    name: Option<String>,
    vis: Vis,
    hidden: bool,
    doc: String,
}

#[derive(Debug, Default)]
struct Module {
    krate: usize,
    path: Vec<String>,
    parent: Option<usize>,
    entries: Vec<Entry>,
    by_name: HashMap<String, Vec<usize>>,
    uses: Vec<Use>,
}

#[derive(Debug)]
struct Krate {
    package: String,
    lib_name: String,
    root: usize,
    /// Extern crate names visible in this crate, mapped to indexed crates.
    externs: HashMap<String, usize>,
}

struct Source {
    text: String,
    line_starts: Vec<usize>,
}

impl Source {
    fn new(text: String) -> Self {
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        Self { text, line_starts }
    }

    fn offset(&self, at: LineColumn) -> usize {
        let start = self
            .line_starts
            .get(at.line.saturating_sub(1))
            .copied()
            .unwrap_or(self.text.len());
        let line = &self.text[start..];
        start
            + line
                .char_indices()
                .nth(at.column)
                .map_or(line.len(), |(i, _)| i)
    }

    /// Source text from `start` to `end`, dedented by `start`'s column and capped in length.
    fn snippet(&self, start: Span, end: LineColumn) -> String {
        let from = self.offset(start.start());
        let to = self.offset(end).max(from);
        let indent = start.start().column;
        let mut lines: Vec<&str> = self.text[from..to]
            .lines()
            .enumerate()
            .map(|(i, line)| {
                if i == 0 {
                    line
                } else {
                    let strip = line.len() - line.trim_start().len();
                    &line[strip.min(indent)..]
                }
            })
            .collect();
        let more = lines.len().saturating_sub(MAX_SIGNATURE_LINES);
        lines.truncate(MAX_SIGNATURE_LINES);
        let mut out = lines.join("\n").trim_end().to_string();
        if more > 0 {
            out.push_str(&format!("\n// ... {more} more lines"));
        }
        out
    }
}

/// The index of one resolved set of crates. Built once, then read-only.
#[derive(Debug)]
pub struct Index {
    pub laravel_rust: String,
    crates: Vec<Krate>,
    modules: Vec<Module>,
    items: Vec<Item>,
    /// Lowercased name -> items.
    by_name: HashMap<String, Vec<usize>>,
    /// Public module path (`laravel::model`) -> module.
    module_paths: HashMap<String, usize>,
    /// Files or packages that could not be read, so a missing symbol can be explained.
    pub problems: Vec<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Symbol {
    pub name: String,
    pub kind: Kind,
    /// Paths that user code can import, shortest first. Empty when the item is not re-exported
    /// by `laravel` (internal or only reachable through a sub-crate).
    pub paths: Vec<String>,
    /// Where the item is defined: `<crate>::<module>::<name>`.
    pub defined_in: String,
    /// For methods of a trait implementation: the trait.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trait_impl: Option<String>,
    pub signature: String,
    /// The doc comment, whole for the first three matches, its first paragraph for the others.
    pub doc: String,
    /// `file:line` of the definition in the cargo registry.
    pub location: String,
    /// Methods and associated items of a type (inherent) or a trait (its own).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Lookup {
    pub laravel_rust: String,
    pub query: String,
    /// Number of matches before the limit.
    pub total: usize,
    pub matches: Vec<Symbol>,
    /// Close names when nothing matched.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ModuleEntry {
    pub name: String,
    pub kind: Kind,
    pub path: String,
    /// First paragraph of the doc comment.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub summary: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ModuleListing {
    pub laravel_rust: String,
    pub module: String,
    pub entries: Vec<ModuleEntry>,
}

#[derive(Debug, Clone)]
struct LocalMacro {
    /// The kind of `pub struct $name` (or enum, trait, fn) its body declares from an argument.
    generates: Option<Kind>,
    fixed: Vec<Fixed>,
}

#[derive(Debug, Clone)]
struct Fixed {
    name: String,
    kind: Kind,
    signature: String,
    doc: String,
    file: PathBuf,
    line: usize,
}

struct Builder {
    /// `macro_rules!` in textual scope that declare a `pub struct`, `pub enum` or `pub trait`
    /// named by an argument, with that kind.
    local_macros: HashMap<String, LocalMacro>,
    crates: Vec<Krate>,
    modules: Vec<Module>,
    items: Vec<Item>,
    problems: Vec<String>,
}

pub fn build(laravel_rust: &str, packages: &[PackageVersion]) -> Result<Index, String> {
    let mut b = Builder {
        local_macros: HashMap::new(),
        crates: Vec::new(),
        modules: Vec::new(),
        items: Vec::new(),
        problems: Vec::new(),
    };
    let mut dirs = Vec::new();
    for package in packages {
        let Some(dir) = &package.source_dir else {
            if package.name == UMBRELLA {
                return Err(format!(
                    "the sources of laravel-rust {} are not in the cargo registry; run `cargo fetch` in the project",
                    package.version
                ));
            }
            b.problems.push(format!(
                "{}-{}: sources not in the cargo registry",
                package.name, package.version
            ));
            continue;
        };
        let dir = PathBuf::from(dir);
        let krate = b.crates.len();
        let root = b.new_module(krate, Vec::new(), None);
        b.crates.push(Krate {
            package: package.name.clone(),
            lib_name: String::new(),
            root,
            externs: HashMap::new(),
        });
        let lib = dir.join("src").join("lib.rs");
        b.load_file(root, &lib, &dir.join("src"));
        dirs.push((krate, dir));
    }
    if !b.crates.iter().any(|k| k.package == UMBRELLA) {
        return Err("laravel-rust is not in the lock file".to_string());
    }
    let manifests: Vec<(usize, Option<toml::Table>)> = dirs
        .iter()
        .map(|(krate, dir)| (*krate, b.manifest(dir)))
        .collect();
    for (krate, manifest) in &manifests {
        let lib = manifest
            .as_ref()
            .and_then(|m| m.get("lib")?.get("name")?.as_str().map(str::to_string));
        b.crates[*krate].lib_name =
            lib.unwrap_or_else(|| b.crates[*krate].package.replace('-', "_"));
    }
    for (krate, manifest) in &manifests {
        if let Some(manifest) = manifest {
            b.crates[*krate].externs = b.externs(manifest);
        }
    }
    b.resolve_uses();
    b.report_unresolved();
    Ok(b.finish(laravel_rust.to_string()))
}

impl Builder {
    fn new_module(&mut self, krate: usize, path: Vec<String>, parent: Option<usize>) -> usize {
        self.modules.push(Module {
            krate,
            path,
            parent,
            ..Module::default()
        });
        self.modules.len() - 1
    }

    fn add_entry(
        &mut self,
        module: usize,
        name: String,
        target: Target,
        vis: Vis,
        hidden: bool,
    ) -> bool {
        let m = &mut self.modules[module];
        if let Some(existing) = m.by_name.get(&name)
            && let Some(&e) = existing.iter().find(|&&e| m.entries[e].target == target)
        {
            // A private import (often a glob) can come first; a public one makes the name public.
            let entry = &mut m.entries[e];
            let before = (entry.vis, entry.hidden);
            if vis == Vis::Public {
                entry.hidden = if entry.vis == Vis::Public {
                    entry.hidden && hidden
                } else {
                    hidden
                };
            }
            entry.vis = entry.vis.max(vis);
            return before != (entry.vis, entry.hidden);
        }
        m.by_name
            .entry(name.clone())
            .or_default()
            .push(m.entries.len());
        m.entries.push(Entry {
            name,
            target,
            vis,
            hidden,
        });
        true
    }

    fn load_file(&mut self, module: usize, file: &Path, dir: &Path) {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => {
                self.problems.push(format!("{}: {e}", file.display()));
                return;
            }
        };
        let ast = match syn::parse_file(&text) {
            Ok(ast) => ast,
            Err(e) => {
                self.problems.push(format!("{}: {e}", file.display()));
                return;
            }
        };
        let source = Source::new(text);
        let outer_macros = self.local_macros.clone();
        self.walk(module, &ast.items, file, dir, &source);
        self.local_macros = outer_macros;
    }

    fn walk(&mut self, module: usize, items: &[SynItem], file: &Path, dir: &Path, src: &Source) {
        let krate = self.modules[module].krate;
        for item in items {
            match item {
                SynItem::Mod(m) => {
                    if is_cfg_test(&m.attrs) {
                        continue;
                    }
                    let name = m.ident.to_string();
                    let mut path = self.modules[module].path.clone();
                    path.push(name.clone());
                    let child = self.new_module(krate, path, Some(module));
                    self.add_entry(
                        module,
                        name.clone(),
                        Target::Module(child),
                        vis_of(&m.vis),
                        is_hidden(&m.attrs),
                    );
                    let child_dir = dir.join(&name);
                    if let Some((_, content)) = &m.content {
                        self.walk(child, content, file, &child_dir, src);
                    } else if let Some(custom) = path_attr(&m.attrs) {
                        let child_file = file.parent().unwrap_or(dir).join(custom);
                        let child_dir = module_dir(&child_file);
                        self.load_file(child, &child_file, &child_dir);
                    } else {
                        let flat = dir.join(format!("{name}.rs"));
                        let nested = child_dir.join("mod.rs");
                        if flat.is_file() {
                            self.load_file(child, &flat, &child_dir);
                        } else {
                            self.load_file(child, &nested, &child_dir);
                        }
                    }
                }
                SynItem::Use(u) => {
                    let mut flat = Vec::new();
                    flatten_use(&u.tree, &mut Vec::new(), &mut flat);
                    for (segments, name) in flat {
                        self.modules[module].uses.push(Use {
                            segments,
                            leading_colon: u.leading_colon.is_some(),
                            name,
                            vis: vis_of(&u.vis),
                            hidden: is_hidden(&u.attrs),
                            doc: doc_of(&u.attrs),
                        });
                    }
                }
                SynItem::Macro(m) => {
                    let Some(ident) = &m.ident else {
                        self.generated_items(module, m, file, src);
                        continue;
                    };
                    let mut fixed = Vec::new();
                    fixed_items(m.mac.tokens.clone(), src, file, &mut Vec::new(), &mut fixed);
                    let local = LocalMacro {
                        generates: generated_kind(&m.mac.tokens),
                        fixed,
                    };
                    if local.generates.is_some() || !local.fixed.is_empty() {
                        self.local_macros.insert(ident.to_string(), local);
                    }
                    if !m.attrs.iter().any(|a| a.path().is_ident("macro_export")) {
                        continue;
                    }
                    let name = ident.to_string();
                    let signature = macro_rules_signature(&name, &m.mac.tokens, src);
                    let root = self.root_of(module);
                    self.push_item(
                        root,
                        &m.attrs,
                        name,
                        Kind::Macro,
                        signature,
                        m.mac.path.span(),
                        file,
                        true,
                    );
                }
                SynItem::Impl(imp) => {
                    if is_cfg_test(&imp.attrs) {
                        continue;
                    }
                    let syn::Type::Path(self_ty) = &*imp.self_ty else {
                        continue;
                    };
                    let Some(owner) = self_ty.path.segments.last() else {
                        continue;
                    };
                    let owner = owner.ident.to_string();
                    let trait_name = imp
                        .trait_
                        .as_ref()
                        .and_then(|(_, path, _)| path.segments.last())
                        .map(|s| s.ident.to_string());
                    let impl_hidden = is_hidden(&imp.attrs);
                    for member in &imp.items {
                        let (attrs, vis, name, kind, signature, span) = match member {
                            ImplItem::Fn(f) => (
                                &f.attrs,
                                &f.vis,
                                f.sig.ident.to_string(),
                                Kind::Method,
                                src.snippet(start_span(&f.vis, f.sig.span()), f.sig.span().end()),
                                f.sig.span(),
                            ),
                            ImplItem::Const(c) => (
                                &c.attrs,
                                &c.vis,
                                c.ident.to_string(),
                                Kind::AssocConst,
                                src.snippet(start_span(&c.vis, c.const_token.span), c.span().end()),
                                start_span(&c.vis, c.const_token.span),
                            ),
                            _ => continue,
                        };
                        if trait_name.is_none() && !is_pub(vis) || is_cfg_test(attrs) {
                            continue;
                        }
                        let index =
                            self.push_item(module, attrs, name, kind, signature, span, file, false);
                        let item = &mut self.items[index];
                        item.hidden |= impl_hidden;
                        item.owner_name = Some(owner.clone());
                        item.trait_name = trait_name.clone();
                    }
                }
                SynItem::Trait(t) => {
                    if !is_pub(&t.vis) || is_cfg_test(&t.attrs) {
                        continue;
                    }
                    let open = t.brace_token.span.open().start();
                    let signature = format!(
                        "{} {{ ... }}",
                        src.snippet(start_span(&t.vis, t.trait_token.span), open)
                    );
                    let trait_index = self.push_item(
                        module,
                        &t.attrs,
                        t.ident.to_string(),
                        Kind::Trait,
                        signature,
                        start_span(&t.vis, t.trait_token.span),
                        file,
                        true,
                    );
                    for member in &t.items {
                        let (attrs, name, kind, signature, span) = match member {
                            TraitItem::Fn(f) => (
                                &f.attrs,
                                f.sig.ident.to_string(),
                                Kind::Method,
                                src.snippet(f.sig.span(), f.sig.span().end()),
                                f.sig.span(),
                            ),
                            TraitItem::Type(ty) => (
                                &ty.attrs,
                                ty.ident.to_string(),
                                Kind::AssocType,
                                src.snippet(ty.type_token.span, ty.span().end()),
                                ty.type_token.span,
                            ),
                            TraitItem::Const(c) => (
                                &c.attrs,
                                c.ident.to_string(),
                                Kind::AssocConst,
                                src.snippet(c.const_token.span, c.span().end()),
                                c.const_token.span,
                            ),
                            _ => continue,
                        };
                        let index =
                            self.push_item(module, attrs, name, kind, signature, span, file, false);
                        self.items[index].owner = Some(trait_index);
                    }
                }
                other => {
                    let Some((attrs, vis, name, kind, start, end)) = plain_item(other) else {
                        continue;
                    };
                    if !is_pub(vis) || is_cfg_test(attrs) {
                        continue;
                    }
                    let (kind, name, signature) = match (kind, proc_macro_kind(attrs, &name)) {
                        (Kind::Fn, Some((kind, macro_name, signature))) => {
                            (kind, macro_name, signature)
                        }
                        _ => (kind, name, src.snippet(start_span(vis, start), end)),
                    };
                    self.push_item(
                        module,
                        attrs,
                        name,
                        kind,
                        signature,
                        start_span(vis, start),
                        file,
                        true,
                    );
                }
            }
        }
    }

    /// Indexes what an invocation of a local macro declares, without expanding it: the items its
    /// body declares under a fixed name (`pub struct Config`), and for a body that declares
    /// `pub struct $name` or `pub fn $name`, each argument of the shape `/// doc  [fn] Name ..`.
    fn generated_items(&mut self, module: usize, m: &syn::ItemMacro, file: &Path, src: &Source) {
        let Some(macro_name) = m.mac.path.get_ident().map(ToString::to_string) else {
            return;
        };
        let Some(local) = self.local_macros.get(&macro_name).cloned() else {
            return;
        };
        for fixed in local.fixed {
            let index = self.push_item(
                module,
                &[],
                fixed.name,
                fixed.kind,
                fixed.signature,
                Span::call_site(),
                &fixed.file,
                true,
            );
            self.items[index].doc = fixed.doc;
            self.items[index].line = fixed.line;
        }
        let Some(kind) = local.generates else { return };
        let parser = |input: ParseStream| {
            let mut out = Vec::new();
            while !input.is_empty() {
                let attrs = input.call(Attribute::parse_outer)?;
                let mut first: syn::Ident = input.call(syn::Ident::parse_any)?;
                let start = first.span();
                if ["fn", "struct", "enum", "trait"].contains(&first.to_string().as_str()) {
                    first = input.parse()?;
                }
                let mut end = first.span().end();
                while !input.is_empty()
                    && !input.peek(syn::Token![#])
                    && !input.peek(syn::Token![;])
                {
                    end = input.parse::<TokenTree>()?.span().end();
                }
                if input.peek(syn::Token![;]) {
                    input.parse::<syn::Token![;]>()?;
                }
                out.push((attrs, first, start, end));
            }
            Ok(out)
        };
        // Arguments of another shape are not declarations this heuristic understands: no item.
        let Ok(declared) = parser.parse2(m.mac.tokens.clone()) else {
            return;
        };
        for (attrs, name, start, end) in declared {
            let signature = format!(
                "{macro_name}! {{ {} }}\n// generated by the local macro `{macro_name}!` as a `pub {}`; read it for the exact definition",
                src.snippet(start, end),
                keyword(kind),
            );
            self.push_item(
                module,
                &attrs,
                name.to_string(),
                kind,
                signature,
                name.span(),
                file,
                true,
            );
        }
    }

    /// Whether a name of visibility `vis` held by `module` can be named from module `from`.
    fn visible(&self, module: usize, vis: Vis, from: usize) -> bool {
        match vis {
            Vis::Public => true,
            Vis::Crate => self.modules[module].krate == self.modules[from].krate,
            Vis::Private => self.is_ancestor(module, from),
        }
    }

    fn is_ancestor(&self, ancestor: usize, mut module: usize) -> bool {
        loop {
            if module == ancestor {
                return true;
            }
            match self.modules[module].parent {
                Some(parent) => module = parent,
                None => return false,
            }
        }
    }

    fn root_of(&self, mut module: usize) -> usize {
        while let Some(parent) = self.modules[module].parent {
            module = parent;
        }
        module
    }

    #[allow(clippy::too_many_arguments)]
    fn push_item(
        &mut self,
        module: usize,
        attrs: &[Attribute],
        name: String,
        kind: Kind,
        signature: String,
        span: Span,
        file: &Path,
        add_entry: bool,
    ) -> usize {
        let index = self.items.len();
        let hidden = is_hidden(attrs);
        self.items.push(Item {
            name: name.clone(),
            kind,
            signature,
            doc: doc_of(attrs),
            file: file.to_path_buf(),
            line: span.start().line,
            hidden,
            module,
            owner: None,
            owner_name: None,
            trait_name: None,
            paths: Vec::new(),
            reexport_doc: None,
        });
        if add_entry {
            self.add_entry(module, name, Target::Item(index), Vis::Public, hidden);
        }
        index
    }

    fn manifest(&mut self, dir: &Path) -> Option<toml::Table> {
        let manifest = dir.join("Cargo.toml");
        let parsed = std::fs::read_to_string(&manifest)
            .map_err(|e| e.to_string())
            .and_then(|text| text.parse::<toml::Table>().map_err(|e| e.to_string()));
        parsed
            .map_err(|e| self.problems.push(format!("{}: {e}", manifest.display())))
            .ok()
    }

    /// Dependency names as the crate's code sees them, mapped to indexed crates: the key of a
    /// renamed dependency (`laravel_database`), otherwise the dependency's lib name (`inertia`).
    fn externs(&self, table: &toml::Table) -> HashMap<String, usize> {
        let mut tables: Vec<&toml::Table> = table
            .get("dependencies")
            .and_then(|d| d.as_table())
            .into_iter()
            .collect();
        if let Some(targets) = table.get("target").and_then(|t| t.as_table()) {
            tables.extend(
                targets
                    .values()
                    .filter_map(|t| t.get("dependencies").and_then(|d| d.as_table())),
            );
        }
        let mut externs = HashMap::new();
        for deps in tables {
            for (key, value) in deps {
                let renamed = value.get("package").and_then(|p| p.as_str());
                let package = renamed.unwrap_or(key);
                if let Some(krate) = self.crates.iter().position(|k| k.package == package) {
                    let name = match renamed {
                        Some(_) => key.replace('-', "_"),
                        None => self.crates[krate].lib_name.clone(),
                    };
                    externs.insert(name, krate);
                }
            }
        }
        externs
    }

    /// What `name` means in `module`, as seen from module `from`: a private name is only visible
    /// inside the module that holds it and its descendants.
    fn lookup_entries(&self, module: usize, name: &str, from: usize) -> Vec<Target> {
        let m = &self.modules[module];
        m.by_name
            .get(name)
            .into_iter()
            .flatten()
            .map(|&e| &m.entries[e])
            .filter(|e| self.visible(module, e.vis, from))
            .map(|e| e.target)
            .collect()
    }

    fn child_module(&self, module: usize, name: &str, from: usize) -> Option<usize> {
        match name {
            "self" => Some(module),
            "super" => self.modules[module].parent,
            "crate" => Some(self.root_of(module)),
            _ => self
                .lookup_entries(module, name, from)
                .into_iter()
                .find_map(|t| match t {
                    Target::Module(m) => Some(m),
                    Target::Item(_) => None,
                }),
        }
    }

    /// The module a path starts from and the segments left to walk.
    fn start<'a>(
        &self,
        module: usize,
        segments: &'a [String],
        leading_colon: bool,
    ) -> Option<(usize, &'a [String])> {
        let first = segments.first()?;
        let krate = self.modules[module].krate;
        let extern_root = || {
            self.crates[krate]
                .externs
                .get(first)
                .map(|&k| (self.crates[k].root, &segments[1..]))
        };
        if leading_colon {
            return extern_root();
        }
        match first.as_str() {
            "crate" => Some((self.root_of(module), &segments[1..])),
            "self" | "super" => Some((module, segments)),
            // A local module shadows a crate of the same name; a function `ulid` does not shadow `ulid::`.
            _ if self.child_module(module, first, module).is_some() => Some((module, segments)),
            _ => extern_root(),
        }
    }

    fn resolve_module(
        &self,
        module: usize,
        segments: &[String],
        leading_colon: bool,
    ) -> Option<usize> {
        let (mut current, rest) = self.start(module, segments, leading_colon)?;
        for segment in rest {
            current = self.child_module(current, segment, module)?;
        }
        Some(current)
    }

    fn resolve(&self, module: usize, segments: &[String], leading_colon: bool) -> Vec<Target> {
        let Some((last, prefix)) = segments.split_last() else {
            return Vec::new();
        };
        if last == "self" {
            return self
                .resolve_module(module, prefix, leading_colon)
                .map(Target::Module)
                .into_iter()
                .collect();
        }
        if prefix.is_empty() && !leading_colon {
            if let Some(&krate) = self.crates[self.modules[module].krate].externs.get(last)
                && !self.modules[module].by_name.contains_key(last)
            {
                return vec![Target::Module(self.crates[krate].root)];
            }
            return self.lookup_entries(module, last, module);
        }
        match self.resolve_module(module, prefix, leading_colon) {
            Some(parent) => self.lookup_entries(parent, last, module),
            None => Vec::new(),
        }
    }

    /// Adds the names that `use` declarations bring into each module, until nothing changes, so
    /// chains of re-exports across crates resolve whatever order they are declared in.
    fn resolve_uses(&mut self) {
        for _ in 0..32 {
            let mut additions = Vec::new();
            for (module, m) in self.modules.iter().enumerate() {
                for u in &m.uses {
                    match &u.name {
                        Some(name) => {
                            for target in self.resolve(module, &u.segments, u.leading_colon) {
                                additions.push((
                                    module,
                                    name.clone(),
                                    target,
                                    u.vis,
                                    u.hidden,
                                    u.doc.clone(),
                                ));
                            }
                        }
                        None => {
                            let Some(source) =
                                self.resolve_module(module, &u.segments, u.leading_colon)
                            else {
                                continue;
                            };
                            for entry in &self.modules[source].entries {
                                if self.visible(source, entry.vis, module) {
                                    additions.push((
                                        module,
                                        entry.name.clone(),
                                        entry.target,
                                        u.vis.min(entry.vis),
                                        u.hidden || entry.hidden,
                                        String::new(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            let mut changed = false;
            for (module, name, target, vis, hidden, doc) in additions {
                if self.add_entry(module, name, target, vis, hidden) {
                    changed = true;
                    if vis == Vis::Public
                        && !doc.is_empty()
                        && let Target::Item(item) = target
                        && self.items[item].reexport_doc.is_none()
                    {
                        self.items[item].reexport_doc = Some(doc);
                    }
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// Whether a path ends in a crate that is not indexed (axum, serde, ...), through re-exports.
    fn leads_outside(
        &self,
        module: usize,
        segments: &[String],
        leading_colon: bool,
        depth: usize,
    ) -> bool {
        if depth > 8 {
            return false;
        }
        if self.start(module, segments, leading_colon).is_none() {
            return true;
        }
        let Some((last, prefix)) = segments.split_last() else {
            return false;
        };
        let parent = if prefix.is_empty() {
            Some(module)
        } else {
            self.resolve_module(module, prefix, leading_colon)
        };
        let Some(parent) = parent else {
            return self.leads_outside(module, prefix, leading_colon, depth + 1);
        };
        self.modules[parent].uses.iter().any(|u| match &u.name {
            Some(name) => {
                name == last && self.leads_outside(parent, &u.segments, u.leading_colon, depth + 1)
            }
            None => {
                let mut through_glob = u.segments.clone();
                through_glob.push(last.clone());
                self.leads_outside(parent, &through_glob, u.leading_colon, depth + 1)
            }
        })
    }

    /// Public re-exports into an indexed crate that lead nowhere mean the index missed items.
    fn report_unresolved(&mut self) {
        let mut unresolved = Vec::new();
        for (module, m) in self.modules.iter().enumerate() {
            for u in m.uses.iter().filter(|u| u.vis == Vis::Public) {
                let found = match &u.name {
                    Some(_) => !self
                        .resolve(module, &u.segments, u.leading_colon)
                        .is_empty(),
                    None => self
                        .resolve_module(module, &u.segments, u.leading_colon)
                        .is_some(),
                };
                if !found && !self.leads_outside(module, &u.segments, u.leading_colon, 0) {
                    let mut path = vec![self.crates[m.krate].package.clone()];
                    path.extend(m.path.iter().cloned());
                    unresolved.push(format!(
                        "{}: unresolved `pub use {}`",
                        path.join("::"),
                        u.segments.join("::")
                    ));
                }
            }
        }
        self.problems.extend(unresolved);
    }

    fn finish(mut self, laravel_rust: String) -> Index {
        let umbrella = self
            .crates
            .iter()
            .position(|k| k.package == UMBRELLA)
            .unwrap_or(0);
        let mut module_paths = HashMap::new();
        let mut queue = VecDeque::from([(self.crates[umbrella].root, "laravel".to_string())]);
        let mut visited = HashSet::from([self.crates[umbrella].root]);
        module_paths.insert("laravel".to_string(), self.crates[umbrella].root);
        while let Some((module, prefix)) = queue.pop_front() {
            for entry in &self.modules[module].entries {
                if entry.vis != Vis::Public || entry.hidden || entry.name.starts_with("__") {
                    continue;
                }
                let path = format!("{prefix}::{}", entry.name);
                match entry.target {
                    Target::Item(item) => {
                        let item = &mut self.items[item];
                        if !item.hidden && !item.paths.contains(&path) {
                            item.paths.push(path);
                        }
                    }
                    Target::Module(child) => {
                        if visited.insert(child) {
                            module_paths.insert(path.clone(), child);
                            queue.push_back((child, path));
                        }
                    }
                }
            }
        }

        for index in 0..self.items.len() {
            if !self.items[index].kind.is_member() || self.items[index].owner.is_some() {
                continue;
            }
            let Some(owner_name) = self.items[index].owner_name.clone() else {
                continue;
            };
            let owner = self
                .resolve(self.items[index].module, &[owner_name], false)
                .into_iter()
                .find_map(|t| match t {
                    Target::Item(i)
                        if matches!(
                            self.items[i].kind,
                            Kind::Struct | Kind::Enum | Kind::Union | Kind::Type | Kind::Trait
                        ) =>
                    {
                        Some(i)
                    }
                    _ => None,
                });
            self.items[index].owner = owner;
        }
        for index in 0..self.items.len() {
            let item = &self.items[index];
            if item.hidden {
                continue;
            }
            let Some(owner) = item.owner else { continue };
            let paths: Vec<String> = self.items[owner]
                .paths
                .iter()
                .map(|p| format!("{p}::{}", item.name))
                .collect();
            self.items[index].paths = paths;
        }

        let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, item) in self.items.iter().enumerate() {
            by_name
                .entry(item.name.to_lowercase())
                .or_default()
                .push(index);
        }
        Index {
            laravel_rust,
            crates: self.crates,
            modules: self.modules,
            items: self.items,
            by_name,
            module_paths,
            problems: self.problems,
        }
    }
}

impl Index {
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    fn crate_name(&self, krate: usize) -> String {
        let package = &self.crates[krate].package;
        if package == UMBRELLA {
            "laravel".to_string()
        } else {
            package.replace('-', "_")
        }
    }

    fn defined_in(&self, item: &Item) -> String {
        let module = &self.modules[item.module];
        let mut parts = vec![self.crate_name(module.krate)];
        parts.extend(module.path.iter().cloned());
        if let Some(owner) = item.owner {
            parts.push(self.items[owner].name.clone());
        } else if let Some(owner) = &item.owner_name {
            parts.push(owner.clone());
        }
        parts.push(item.name.clone());
        parts.join("::")
    }

    fn doc(&self, item: &Item) -> String {
        let doc = if item.doc.is_empty() {
            item.reexport_doc.as_deref().unwrap_or("")
        } else {
            &item.doc
        };
        match doc.char_indices().nth(MAX_DOC_CHARS) {
            Some((cut, _)) => format!("{}\n... (truncated)", &doc[..cut]),
            None => doc.to_string(),
        }
    }

    fn symbol(&self, index: usize, full_doc: bool) -> Symbol {
        let item = &self.items[index];
        let members = if matches!(
            item.kind,
            Kind::Struct | Kind::Enum | Kind::Union | Kind::Type | Kind::Trait
        ) {
            let mut members: Vec<String> = self
                .items
                .iter()
                .filter(|m| m.owner == Some(index) && m.trait_name.is_none() && !m.hidden)
                .map(|m| m.name.clone())
                .collect();
            members.dedup();
            members.truncate(MAX_MEMBERS);
            members
        } else {
            Vec::new()
        };
        Symbol {
            name: item.name.clone(),
            kind: item.kind,
            paths: item.paths.clone(),
            defined_in: self.defined_in(item),
            trait_impl: item.trait_name.clone(),
            signature: item.signature.clone(),
            doc: if full_doc {
                self.doc(item)
            } else {
                summary(&self.doc(item))
            },
            location: format!("{}:{}", item.file.display(), item.line),
            members,
        }
    }

    fn rank(&self, index: usize, exact_case: &str) -> impl Ord {
        let item = &self.items[index];
        (
            item.name != exact_case,
            item.paths.is_empty(),
            item.hidden,
            item.kind.is_member(),
            item.trait_name.is_some(),
            item.paths.first().map_or(usize::MAX, String::len),
            item.kind,
        )
    }

    /// Finds items by name (`Model`), path (`laravel::model::Model`), owner and member
    /// (`Builder::paginate`) or macro (`create!`, `#[model]`).
    pub fn lookup(&self, query: &str, limit: usize) -> Lookup {
        let trimmed = query.trim();
        let macro_only = trimmed.ends_with('!') || trimmed.starts_with("#[");
        let cleaned = trimmed
            .trim_start_matches("#[")
            .trim_start_matches("derive(")
            .trim_end_matches(['!', ']', ')', '('])
            .trim_start_matches("::");
        let segments: Vec<&str> = cleaned
            .split("::")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        let Some((&name, qualifier)) = segments.split_last() else {
            return self.empty_lookup(query, Vec::new());
        };
        let full = segments.join("::");
        let mut found: Vec<usize> = self
            .by_name
            .get(&name.to_lowercase())
            .into_iter()
            .flatten()
            .copied()
            .filter(|&i| !macro_only || self.items[i].kind.is_macro())
            .filter(|&i| {
                let item = &self.items[i];
                qualifier.is_empty()
                    || item.paths.iter().any(|p| ends_with_path(p, &full))
                    || ends_with_path(&self.defined_in(item), &full)
                    || (qualifier.len() == 1
                        && (item.owner_name.as_deref() == Some(qualifier[0])
                            || item
                                .owner
                                .is_some_and(|o| self.items[o].name == qualifier[0])))
            })
            .collect();
        if found.is_empty() {
            let suggestions = if qualifier.is_empty() {
                self.suggest(name)
            } else {
                let same_name: Vec<&Item> = self
                    .by_name
                    .get(&name.to_lowercase())
                    .into_iter()
                    .flatten()
                    .map(|&i| &self.items[i])
                    .collect();
                let exact_case = same_name
                    .iter()
                    .any(|i| i.name == name && !i.paths.is_empty());
                let mut paths: Vec<String> = same_name
                    .into_iter()
                    .filter(|i| !exact_case || i.name == name)
                    .flat_map(|i| i.paths.iter().take(1).cloned())
                    .collect();
                paths.sort();
                paths.dedup();
                paths.truncate(10);
                if paths.is_empty() {
                    self.suggest(name)
                } else {
                    paths
                }
            };
            return self.empty_lookup(query, suggestions);
        }
        found.sort_by_cached_key(|&i| self.rank(i, name));
        let total = found.len();
        Lookup {
            laravel_rust: self.laravel_rust.clone(),
            query: query.to_string(),
            total,
            matches: found
                .into_iter()
                .take(limit)
                .enumerate()
                .map(|(rank, i)| self.symbol(i, rank < FULL_DOCS))
                .collect(),
            suggestions: Vec::new(),
        }
    }

    fn empty_lookup(&self, query: &str, suggestions: Vec<String>) -> Lookup {
        Lookup {
            laravel_rust: self.laravel_rust.clone(),
            query: query.to_string(),
            total: 0,
            matches: Vec::new(),
            suggestions,
        }
    }

    fn suggest(&self, name: &str) -> Vec<String> {
        let wanted = name.to_lowercase();
        let max_distance = (wanted.chars().count() / 3).max(2);
        let mut scored: Vec<(usize, &str)> = self
            .by_name
            .iter()
            .filter(|(key, _)| {
                levenshtein(&wanted, key) <= max_distance
                    || (wanted.len() >= 3 && key.contains(&wanted))
            })
            .flat_map(|(key, items)| {
                let distance = levenshtein(&wanted, key);
                items
                    .iter()
                    .map(|&i| &self.items[i])
                    .filter(|i| !i.hidden && !i.paths.is_empty())
                    .map(move |i| (distance, i.name.as_str()))
            })
            .collect();
        scored.sort();
        scored.dedup();
        scored
            .into_iter()
            .take(10)
            .map(|(_, name)| name.to_string())
            .collect()
    }

    /// Lists what a public module of `laravel` exports.
    pub fn list_module(&self, path: &str) -> Result<ModuleListing, String> {
        let cleaned = path.trim().trim_start_matches("::").trim_end_matches("::*");
        let full = if cleaned == "laravel" || cleaned.starts_with("laravel::") {
            cleaned.to_string()
        } else {
            format!("laravel::{cleaned}")
        };
        let Some(&module) = self.module_paths.get(&full) else {
            let mut close: Vec<(usize, &String)> = self
                .module_paths
                .keys()
                .map(|p| (levenshtein(&full, p), p))
                .filter(|(d, p)| *d <= 2 || p.contains(cleaned))
                .collect();
            close.sort();
            let close: Vec<&str> = close.iter().take(8).map(|(_, p)| p.as_str()).collect();
            return Err(format!(
                "no public module `{full}` in laravel-rust {}; close: {}",
                self.laravel_rust,
                if close.is_empty() {
                    "none".to_string()
                } else {
                    close.join(", ")
                }
            ));
        };
        let mut seen = HashSet::new();
        let mut entries: Vec<ModuleEntry> = self.modules[module]
            .entries
            .iter()
            .filter(|e| e.vis == Vis::Public && !e.hidden && !e.name.starts_with("__"))
            .filter(|e| seen.insert((e.name.clone(), e.target)))
            .filter_map(|e| {
                let path = format!("{full}::{}", e.name);
                match e.target {
                    Target::Module(_) => Some(ModuleEntry {
                        name: e.name.clone(),
                        kind: Kind::Module,
                        path,
                        summary: String::new(),
                    }),
                    Target::Item(i) if !self.items[i].hidden => Some(ModuleEntry {
                        name: e.name.clone(),
                        kind: self.items[i].kind,
                        path,
                        summary: summary(&self.doc(&self.items[i])),
                    }),
                    Target::Item(_) => None,
                }
            })
            .collect();
        entries.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.name.cmp(&b.name)));
        Ok(ModuleListing {
            laravel_rust: self.laravel_rust.clone(),
            module: full,
            entries,
        })
    }
}

fn ends_with_path(path: &str, suffix: &str) -> bool {
    path == suffix || path.ends_with(&format!("::{suffix}"))
}

fn summary(doc: &str) -> String {
    let paragraph: Vec<&str> = doc
        .lines()
        .take_while(|l| !l.trim().is_empty())
        .map(str::trim)
        .collect();
    let text = paragraph.join(" ");
    match text.char_indices().nth(200) {
        Some((cut, _)) => format!("{}...", &text[..cut]),
        None => text,
    }
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let substitution = previous + usize::from(ca != cb);
            previous = row[j + 1];
            row[j + 1] = substitution.min(row[j] + 1).min(previous + 1);
        }
    }
    row[b.len()]
}

/// The directory that holds the children of a module loaded from `file`.
fn module_dir(file: &Path) -> PathBuf {
    let parent = file.parent().unwrap_or(Path::new("."));
    match file.file_name().and_then(|n| n.to_str()) {
        Some("mod.rs" | "lib.rs" | "main.rs") => parent.to_path_buf(),
        _ => parent.join(file.file_stem().unwrap_or_default()),
    }
}

fn vis_of(vis: &Visibility) -> Vis {
    match vis {
        Visibility::Public(_) => Vis::Public,
        Visibility::Restricted(_) => Vis::Crate,
        Visibility::Inherited => Vis::Private,
    }
}

fn is_pub(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn start_span(vis: &Visibility, keyword: Span) -> Span {
    if is_pub(vis) { vis.span() } else { keyword }
}

fn is_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && matches!(&a.meta, Meta::List(list) if list.tokens.to_string() == "test")
    })
}

fn is_hidden(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("doc")
            && matches!(&a.meta, Meta::List(list) if list.tokens.to_string() == "hidden")
    })
}

fn path_attr(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().find_map(|a| match &a.meta {
        Meta::NameValue(nv) if nv.path.is_ident("path") => match &nv.value {
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => Some(s.value()),
            _ => None,
        },
        _ => None,
    })
}

/// The doc comment, with the `# ` setup lines of code examples removed as rustdoc hides them.
fn doc_of(attrs: &[Attribute]) -> String {
    let lines: Vec<String> = attrs
        .iter()
        .filter(|a| a.path().is_ident("doc"))
        .filter_map(|a| match &a.meta {
            Meta::NameValue(nv) => match &nv.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(s), ..
                }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    clean_doc(lines)
}

fn clean_doc(values: Vec<String>) -> String {
    let lines: Vec<String> = values
        .iter()
        .flat_map(|value| value.split('\n').map(str::to_string).collect::<Vec<_>>())
        .collect();
    let mut out = Vec::new();
    let mut in_code = false;
    for line in &lines {
        let line = line.strip_prefix(' ').unwrap_or(line);
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        } else if in_code && (line.trim() == "#" || line.trim_start().starts_with("# ")) {
            continue;
        }
        out.push(line);
    }
    out.join("\n").trim().to_string()
}

fn flatten_use(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, Option<String>)>,
) {
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use(&p.tree, prefix, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            let name = n.ident.to_string();
            let mut segments = prefix.clone();
            segments.push(name.clone());
            let name = if name == "self" {
                prefix.last().cloned().unwrap_or(name)
            } else {
                name
            };
            out.push((segments, Some(name)));
        }
        syn::UseTree::Rename(r) => {
            let mut segments = prefix.clone();
            segments.push(r.ident.to_string());
            let rename = r.rename.to_string();
            if rename != "_" {
                out.push((segments, Some(rename)));
            }
        }
        syn::UseTree::Glob(_) => out.push((prefix.clone(), None)),
        syn::UseTree::Group(g) => {
            for item in &g.items {
                flatten_use(item, prefix, out);
            }
        }
    }
}

type Plain<'a> = (
    &'a [Attribute],
    &'a Visibility,
    String,
    Kind,
    Span,
    LineColumn,
);

fn plain_item(item: &SynItem) -> Option<Plain<'_>> {
    Some(match item {
        SynItem::Struct(s) => (
            &s.attrs,
            &s.vis,
            s.ident.to_string(),
            Kind::Struct,
            s.struct_token.span,
            s.span().end(),
        ),
        SynItem::Enum(e) => (
            &e.attrs,
            &e.vis,
            e.ident.to_string(),
            Kind::Enum,
            e.enum_token.span,
            e.span().end(),
        ),
        SynItem::Union(u) => (
            &u.attrs,
            &u.vis,
            u.ident.to_string(),
            Kind::Union,
            u.union_token.span,
            u.span().end(),
        ),
        SynItem::Type(t) => (
            &t.attrs,
            &t.vis,
            t.ident.to_string(),
            Kind::Type,
            t.type_token.span,
            t.span().end(),
        ),
        SynItem::Const(c) => (
            &c.attrs,
            &c.vis,
            c.ident.to_string(),
            Kind::Const,
            c.const_token.span,
            c.span().end(),
        ),
        SynItem::Static(s) => (
            &s.attrs,
            &s.vis,
            s.ident.to_string(),
            Kind::Static,
            s.static_token.span,
            s.span().end(),
        ),
        SynItem::Fn(f) => (
            &f.attrs,
            &f.vis,
            f.sig.ident.to_string(),
            Kind::Fn,
            f.sig.span(),
            f.sig.span().end(),
        ),
        _ => return None,
    })
}

/// For a proc-macro entry point: its kind, the name user code writes and how it is written.
fn proc_macro_kind(attrs: &[Attribute], fn_name: &str) -> Option<(Kind, String, String)> {
    for attr in attrs {
        let path = attr.path();
        if path.is_ident("proc_macro") {
            return Some((Kind::Macro, fn_name.to_string(), format!("{fn_name}!(...)")));
        }
        if path.is_ident("proc_macro_attribute") {
            return Some((
                Kind::AttributeMacro,
                fn_name.to_string(),
                format!("#[{fn_name}]"),
            ));
        }
        if path.is_ident("proc_macro_derive") {
            let Meta::List(list) = &attr.meta else {
                continue;
            };
            let tokens: Vec<TokenTree> = list.tokens.clone().into_iter().collect();
            let name = tokens.first()?.to_string();
            let helpers = tokens.iter().find_map(|t| match t {
                TokenTree::Group(g) => Some(g.stream().to_string()),
                _ => None,
            });
            let signature = match helpers {
                Some(h) => format!("#[derive({name})] // helper attributes: {h}"),
                None => format!("#[derive({name})]"),
            };
            return Some((Kind::DeriveMacro, name, signature));
        }
    }
    None
}

fn keyword(kind: Kind) -> &'static str {
    match kind {
        Kind::Enum => "enum",
        Kind::Trait => "trait",
        Kind::Fn => "fn",
        _ => "struct",
    }
}

/// Items a `macro_rules!` body declares under a fixed name, with the doc comments before them.
fn fixed_items(
    tokens: proc_macro2::TokenStream,
    src: &Source,
    file: &Path,
    docs: &mut Vec<String>,
    out: &mut Vec<Fixed>,
) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut i = 0;
    while i < tokens.len() {
        match (&tokens[i], tokens.get(i + 1), tokens.get(i + 2)) {
            (TokenTree::Punct(hash), Some(TokenTree::Group(attr)), _) if hash.as_char() == '#' => {
                if let Ok(nv) = syn::parse2::<syn::MetaNameValue>(attr.stream())
                    && nv.path.is_ident("doc")
                    && let Expr::Lit(ExprLit {
                        lit: Lit::Str(s), ..
                    }) = &nv.value
                {
                    docs.push(s.value());
                }
                i += 2;
                continue;
            }
            (TokenTree::Ident(vis), Some(TokenTree::Ident(kw)), Some(TokenTree::Ident(name)))
                if vis == "pub" =>
            {
                let kind = match kw.to_string().as_str() {
                    "struct" => Some(Kind::Struct),
                    "enum" => Some(Kind::Enum),
                    "trait" => Some(Kind::Trait),
                    "fn" => Some(Kind::Fn),
                    _ => None,
                };
                if let Some(kind) = kind {
                    out.push(Fixed {
                        name: name.to_string(),
                        kind,
                        signature: format!(
                            "{}\n// declared inside a local `macro_rules!`; read it for the full definition",
                            src.snippet(vis.span(), name.span().end())
                        ),
                        doc: clean_doc(std::mem::take(docs)),
                        file: file.to_path_buf(),
                        line: vis.span().start().line,
                    });
                    i += 3;
                    continue;
                }
            }
            (TokenTree::Group(group), _, _) => {
                fixed_items(group.stream(), src, file, &mut Vec::new(), out)
            }
            _ => {}
        }
        docs.clear();
        i += 1;
    }
}

fn generated_kind(tokens: &proc_macro2::TokenStream) -> Option<Kind> {
    let body = tokens.to_string();
    [
        ("pub struct $", Kind::Struct),
        ("pub enum $", Kind::Enum),
        ("pub trait $", Kind::Trait),
        ("pub fn $", Kind::Fn),
    ]
    .into_iter()
    .find(|(needle, _)| body.contains(needle))
    .map(|(_, kind)| kind)
}

fn macro_rules_signature(name: &str, tokens: &proc_macro2::TokenStream, src: &Source) -> String {
    let tokens: Vec<TokenTree> = tokens.clone().into_iter().collect();
    let mut arms = Vec::new();
    for window in tokens.windows(3) {
        if let [
            TokenTree::Group(matcher),
            TokenTree::Punct(eq),
            TokenTree::Punct(gt),
        ] = window
            && eq.as_char() == '='
            && gt.as_char() == '>'
        {
            arms.push(format!(
                "{name}! {}",
                src.snippet(matcher.span(), matcher.span().end())
            ));
        }
    }
    if arms.is_empty() {
        format!("macro_rules! {name}")
    } else {
        arms.join("\n")
    }
}
