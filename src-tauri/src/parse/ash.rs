//! Ash, read from its DSL: what the generic macro walk in `elixir.rs` cannot
//! know, because it is Ash that decides it.
//!
//! - **Code interfaces.** `define :settle, action: :post` under a domain's
//!   `resources › resource Journal`, or under a resource's own
//!   `code_interface`, makes Ash write `settle` and `settle!` — functions with
//!   no `def` to find. They are read from the `define`, so a call to
//!   `Ledger.settle!` can be counted as a call into `Journal`.
//! - **AshTypescript's `rpc_action`.** `rpc_action :post_journal, :post` under
//!   `typescript_rpc › resource Journal` lets the frontend run `:post`: a caller
//!   of that action that no Elixir code writes.
//!
//! Read statically, like everything else here: a `define` built by a macro of
//! the app's own is not seen.

use super::elixir::{arguments_of, child_of_kind, line_of, resolve_alias, text};
use super::{Call, Interface};
use std::collections::HashMap;
use tree_sitter::Node;

/// The resource a `define` or `rpc_action` under this call is about: the one a
/// `resource X` names, this module in its own `code_interface`, else whatever
/// the enclosing call said.
pub(super) fn resource_under(
    name: &str,
    node: Node,
    src: &str,
    table: &HashMap<String, String>,
    current: &str,
    outer: Option<&str>,
) -> Option<String> {
    match name {
        "resource" => arguments_of(node)
            .and_then(|a| a.named_child(0))
            .filter(|f| f.kind() == "alias")
            .map(|f| resolve_alias(table, text(f, src))),
        "code_interface" => Some(current.to_string()),
        _ => outer.map(str::to_string),
    }
}

/// `define :settle, action: :run, args: [:a, :b]` — the action defaults to the
/// function's own name.
pub(super) fn define(name: &str, node: Node, src: &str, resource: Option<&str>) -> Option<Interface> {
    if name != "define" {
        return None;
    }
    let resource = resource?;
    let fun = arguments_of(node)?.named_child(0).filter(|f| f.kind() == "atom")?;
    let fun = text(fun, src).trim_start_matches(':').to_string();
    let mut action = fun.clone();
    let mut args = 0;
    if let Some(kw) = arguments_of(node).and_then(|a| child_of_kind(a, "keywords")) {
        let mut cursor = kw.walk();
        for pair in kw.named_children(&mut cursor).filter(|p| p.kind() == "pair") {
            let (Some(k), Some(v)) = (pair.named_child(0), pair.named_child(1)) else { continue };
            match text(k, src).trim_end().trim_end_matches(':') {
                "action" if v.kind() == "atom" => action = text(v, src).trim_start_matches(':').to_string(),
                "args" if v.kind() == "list" => args = v.named_child_count() as u8,
                _ => {}
            }
        }
    }
    Some(Interface { name: fun, resource: resource.to_string(), action, args, line: line_of(node) })
}

/// `rpc_action :warehouse_work, :read` — a call to the resource's `:read`,
/// written as the action is, since an action is not a function: no arity, and
/// nothing in Elixir to open. The walk fills in where it sits.
pub(super) fn rpc_action(name: &str, node: Node, src: &str, resource: Option<&str>) -> Option<Call> {
    if name != "rpc_action" {
        return None;
    }
    let action = arguments_of(node)?.named_child(1).filter(|a| a.kind() == "atom")?;
    Some(Call {
        caller: String::new(),
        module: resource?.to_string(),
        fun: text(action, src).to_string(),
        arity: 0,
        line: line_of(node),
        arg: None,
        at: None,
    })
}
