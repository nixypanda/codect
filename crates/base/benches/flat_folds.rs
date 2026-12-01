#[path = "../../../scripts/bench_support/scaling.rs"]
mod scaling;

use base::{
    ItemKind, ProjectedItem, RepoPath, SourceSpan, SupportedPath, assemble_outline, fold_regions,
};
use std::{hint::black_box, time::Duration};

fn measure(n: usize) -> Duration {
    let path = SupportedPath::new(RepoPath::new("src/lib.rs").unwrap()).unwrap();
    let items: Vec<_> = (0..n)
        .map(|i| ProjectedItem {
            stable_key: format!("src/lib.rs::function::f{i}"),
            parent_key: None,
            kind: ItemKind::Function,
            name: format!("f{i}"),
            span: SourceSpan::new(i * 2, i * 2 + 1, i, 0, i, 1),
            canonical_text: format!("fn f{i}() {{ ... }}"),
        })
        .collect();
    let outline = assemble_outline(&path, items.clone(), items).unwrap();
    let lines = vec!["x"; n];
    scaling::median(|| assert_eq!(black_box(fold_regions(&outline, &lines)).len(), n))
}

fn main() {
    scaling::check_growth(measure(2000), measure(8000));
}
