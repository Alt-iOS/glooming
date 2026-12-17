//! Phoenix's router, read from its DSL: `scope "/", MyAppWeb do` prefixes the
//! module of every route inside it, so `get "/", PageController, :home` names
//! `MyAppWeb.PageController` — which the generic macro walk in `elixir.rs`,
//! resolving aliases the way Elixir does, would read as `PageController`.

use super::elixir::{arguments_of, text};
use std::collections::HashMap;
use tree_sitter::Node;

/// The prefix inside this call, when it is a scope that sets one: `scope "/",
/// MyAppWeb` or `scope "/", alias: MyAppWeb`, nested scopes adding up.
pub(super) fn scope(name: &str, node: Node, src: &str, outer: Option<&str>) -> Option<String> {
    if name != "scope" {
        return None;
    }
    let args = arguments_of(node)?;
    let mut cursor = args.walk();
    let prefix = args.named_children(&mut cursor).find_map(|a| match a.kind() {
        "alias" => Some(text(a, src).to_string()),
        "keywords" => {
            let mut kc = a.walk();
            let v = a
                .named_children(&mut kc)
                .filter(|p| p.kind() == "pair")
                .find(|p| p.named_child(0).is_some_and(|k| text(k, src).trim_end().trim_end_matches(':') == "alias"))
                .and_then(|p| p.named_child(1))
                .filter(|v| v.kind() == "alias")
                .map(|v| text(v, src).to_string());
            v
        }
        _ => None,
    })?;
    Some(match outer {
        Some(o) => format!("{o}.{prefix}"),
        None => prefix,
    })
}

/// A module written inside a scope: the scope's prefix and it, unless the file
/// aliased it — Elixir expands that before the router sees it.
pub(super) fn routed(scope: Option<&str>, written: &str, table: &HashMap<String, String>) -> Option<String> {
    let first = written.split('.').next().unwrap_or(written);
    scope.filter(|_| !table.contains_key(first)).map(|p| format!("{p}.{written}"))
}
