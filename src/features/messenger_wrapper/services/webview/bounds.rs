use iced::Size;
use wry::Rect;
use wry::dpi::{LogicalPosition, LogicalSize};

const MIN_WEBVIEW_EDGE: f32 = 1.0;
/// Logical-pixel height of the Facebook top bar, clipped off the top edge of the
/// window so the chrome is hidden without depending on Facebook's DOM.
const TOP_BAR_CROP: f32 = 56.0;

/// Builds wry child-webview bounds that fill the iced window while shifting the
/// webview up by [`TOP_BAR_CROP`] so the Facebook top bar is clipped off-screen.
pub(super) fn webview_bounds(size: Size) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, f64::from(-TOP_BAR_CROP)).into(),
        size: LogicalSize::new(
            f64::from(size.width.max(MIN_WEBVIEW_EDGE)),
            f64::from(size.height.max(MIN_WEBVIEW_EDGE) + TOP_BAR_CROP),
        )
        .into(),
    }
}

#[cfg(test)]
mod tests {
    use iced::Size;

    use super::{TOP_BAR_CROP, webview_bounds};

    #[test]
    fn webview_bounds_crop_top_bar_off_screen() {
        let bounds = webview_bounds(Size::new(1200.0, 800.0));
        let position = bounds.position.to_logical::<f64>(1.0);
        let size = bounds.size.to_logical::<f64>(1.0);

        assert_eq!(position.x, 0.0);
        assert_eq!(position.y, f64::from(-TOP_BAR_CROP));
        assert_eq!(size.width, 1200.0);
        assert_eq!(size.height, f64::from(800.0 + TOP_BAR_CROP));
    }

    #[test]
    fn webview_bounds_clamp_empty_dimensions() {
        let bounds = webview_bounds(Size::new(0.0, 0.0));
        let size = bounds.size.to_logical::<f64>(1.0);

        assert_eq!(size.width, 1.0);
        assert_eq!(size.height, f64::from(1.0 + TOP_BAR_CROP));
    }
}
