#[path = "../../../scripts/bench_support/scaling.rs"]
mod scaling;

use base::{LanguageProjector, ProjectionInput, ProjectionMode, RepoPath, SupportedPath};
use lang_swift::SwiftProjector;
use std::{hint::black_box, time::Duration};

fn measure(n: usize) -> Duration {
    // Increase distances between declarations without adding nested syntax.
    let padding = "x".repeat(256);
    let source: String = (0..n)
        .map(|i| format!("// {padding}\nfunc f{i:04}() {{}}\n"))
        .collect();
    let path = SupportedPath::new(RepoPath::new("Example.swift").unwrap()).unwrap();
    scaling::median(|| {
        let file = SwiftProjector::new()
            .project(ProjectionInput {
                path: &path,
                source: &source,
                mode: ProjectionMode::Signatures,
            })
            .unwrap();
        assert_eq!(black_box(file).items().len(), n);
    })
}

fn main() {
    scaling::check_growth(measure(512), measure(2048));
}
