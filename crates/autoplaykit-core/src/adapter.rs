use crate::actions::ActionExecutor;
use crate::navigation::Navigator;
use crate::perception::{OcrProvider, ScreenCapturer, TemplateMatcher};
use crate::window::WindowProvider;

pub trait GameAdapter {
    type Windows: WindowProvider;
    type Capturer: ScreenCapturer;
    type Ocr: OcrProvider;
    type Templates: TemplateMatcher;
    type Actions: ActionExecutor;
    type Navigator: Navigator;

    fn windows(&self) -> &Self::Windows;
    fn capturer(&self) -> &Self::Capturer;
    fn ocr(&self) -> &Self::Ocr;
    fn templates(&self) -> &Self::Templates;
    fn actions(&self) -> &Self::Actions;
    fn navigator(&self) -> &Self::Navigator;
}
