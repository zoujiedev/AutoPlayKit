//! OpenCV-backed perception providers.
//!
//! The OpenCV crate is intentionally not wired in this skeleton yet, so the workspace can compile
//! before native OpenCV runtime requirements are documented and verified.

#[derive(Debug, Default)]
pub struct OpenCvTemplateMatcher;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matcher_type_is_constructible() {
        let _ = OpenCvTemplateMatcher;
    }
}
