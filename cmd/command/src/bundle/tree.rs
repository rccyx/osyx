use super::Source;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fmt::Write,
    path::Path,
};

#[derive(Default)]
struct Node {
    _children: BTreeMap<OsString, Self>,
}

struct Branch<'a> {
    _name: &'a OsStr,
    _node: &'a Node,
    _prefix: String,
    _last: bool,
}

pub(super) fn render(files: &[Source]) -> String {
    let mut root = Node::default();
    for file in files {
        let mut node = &mut root;
        for part in &file.relative {
            node = node._children.entry(part.to_owned()).or_default();
        }
    }
    let mut output = String::new();
    for (index, (name, node)) in root._children.iter().enumerate() {
        _draw(
            &mut output,
            &Branch {
                _name: name,
                _node: node,
                _prefix: String::new(),
                _last: index.saturating_add(1)
                    == root._children.len(),
            },
        );
    }
    output
}

fn _draw(output: &mut String, branch: &Branch<'_>) {
    let connector = if branch._last {
        "└── "
    } else {
        "├── "
    };
    let directory = if branch._node._children.is_empty() {
        ""
    } else {
        "/"
    };
    // writing into a String can't fail
    let _written = writeln!(
        output,
        "{}{connector}{}{directory}",
        branch._prefix,
        crate::path::label(Path::new(branch._name))
    );
    let prefix = format!(
        "{}{}",
        branch._prefix,
        if branch._last { "    " } else { "│   " }
    );
    for (index, (name, node)) in
        branch._node._children.iter().enumerate()
    {
        _draw(
            output,
            &Branch {
                _name: name,
                _node: node,
                _prefix: prefix.clone(),
                _last: index.saturating_add(1)
                    == branch._node._children.len(),
            },
        );
    }
}
