//! Evidence for the review of agusev's open pull requests (docs/reviews/agusev-prs-2026-12.md),
//! on main 7d648a6. Each submodule asserts the behaviour one PR asks for; a test that fails on
//! main is `#[ignore]`d with the PR's number, so `cargo test` stays green and
//! `cargo test agusev_review_tests -- --ignored` shows the bugs that are still there.
//! PRs #27 and #28 need `app`'s private code: their tests are in
//! `src/app/tests/agusev_review_tests.rs`.

mod graphing;
mod pr_18;
mod pr_22;
mod pr_38;
mod pr_39;
mod pr_40;
mod pr_49;
/// PRs #55, #58, #59 and #60 (graph analysis), with soft checks that list every mismatch.
mod pr_55_to_60;
mod pr_56;
mod pr_64;
mod pr_65;
mod pr_67;
mod pr_68;
