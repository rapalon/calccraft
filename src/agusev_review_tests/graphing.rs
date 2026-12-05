//! Helpers for the graphing analysis evidence (PRs #64, #65, #67, #68).
use crate::engine::Angle;
use crate::graphing::analysis::{AnalysisError, Features, analyze};
use crate::graphing::{Equation, Syntax};

/// The function analysis of `text` in `angle`, as the Graphing mode's panel gets it.
pub fn analyze_in(text: &str, angle: Angle) -> Result<Features, AnalysisError> {
    let equation = Equation::parse(text, Syntax::default()).unwrap();
    analyze(&equation, angle)
}

/// The analysis in radians; panics if it isn't supported.
pub fn analyze_text(text: &str) -> Features {
    analyze_in(text, Angle::Radians).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}
