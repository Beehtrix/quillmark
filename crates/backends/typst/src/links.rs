//! Link targets at compile: a link the quill builds to a target no export
//! carries ([`quillmark_docx::link::carried`]) renders as its text alone in
//! every format, as a markdown link to one does.

use typst::Library;
use typst::comemo::Track;
use typst::engine::Sink;
use typst::foundations::{
    Array, Context, Func, NativeElement, Recipe, Regex, Scope, Selector, Transformation, Value,
};
use typst::introspection::EmptyIntrospector;
use typst::model::LinkElem;
use typst::routines::SpanMode;
use typst::syntax::{Span, SyntaxMode};
use typst::utils::LazyHash;

/// Reads a URL's scheme as [`quillmark_docx::link::carried`] does, and
/// refuses the characters XML 1.0 cannot carry, which an SVG `href` would
/// hold. A refused link leaves the marker the Word export reports it from.
const RULE: &str = r#"it => {
  if type(it.dest) != str { return it }
  let head = it.dest.replace(STRIPPED, "").split(regex("[/?#]")).first()
  let colon = head.position(":")
  let carried = colon == none or lower(head.slice(0, colon)) in SCHEMES
  if carried and not it.dest.contains(UNENCODABLE) { return it }
  [#metadata((kind: "__qm_hint__", hint: "unlinked"))<__qm_hint__>]
  it.body
}"#;

/// `library` with the rule in its base styles, so it covers every link
/// without the plate's applying it. `None` when the rule fails to evaluate.
pub(crate) fn with_rule(world: &dyn typst::World, library: &LazyHash<Library>) -> Option<Library> {
    let regex = |r: &str| Regex::new(r).ok().map(Value::dynamic);
    let mut scope = Scope::new();
    scope.define(
        "SCHEMES",
        quillmark_docx::link::SCHEMES
            .iter()
            .map(|s| Value::Str((*s).into()))
            .collect::<Array>(),
    );
    scope.define("STRIPPED", regex(r"[\s\p{Cc}]")?);
    scope.define(
        "UNENCODABLE",
        regex(r"[\x00-\x08\x0B\x0C\x0E-\x1F\x{FFFE}\x{FFFF}]")?,
    );
    let mut sink = Sink::new();
    let func = (library.routines.eval_string)(
        world.track(),
        library,
        sink.track_mut(),
        EmptyIntrospector.track(),
        Context::none().track(),
        RULE,
        SpanMode::Uniform(Span::detached()),
        SyntaxMode::Code,
        scope,
    )
    .ok()?
    .cast::<Func>()
    .ok()?;
    let mut out = (**library).clone();
    out.styles.apply_one(
        Recipe::new(
            Some(Selector::Elem(LinkElem::ELEM, None)),
            Transformation::Func(func),
            Span::detached(),
        )
        .into(),
    );
    Some(out)
}
