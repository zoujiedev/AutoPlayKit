//! Windows-specific providers.
//!
//! Phase 1 will implement these types with Win32 window discovery, capture, and SendInput.

#[derive(Debug, Default)]
pub struct Win32WindowProvider;

#[derive(Debug, Default)]
pub struct Win32ScreenCapturer;

#[derive(Debug, Default)]
pub struct SendInputActionExecutor;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_types_are_constructible() {
        let _ = Win32WindowProvider;
        let _ = Win32ScreenCapturer;
        let _ = SendInputActionExecutor;
    }
}
