use iced::Size;
use wry::Rect;
use wry::dpi::{LogicalPosition, LogicalSize};

const MIN_WEBVIEW_EDGE: f32 = 1.0;

/// Builds wry child-webview bounds that cover the full iced window.
pub(super) fn webview_bounds(size: Size) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(
            f64::from(size.width.max(MIN_WEBVIEW_EDGE)),
            f64::from(size.height.max(MIN_WEBVIEW_EDGE)),
        )
        .into(),
    }
}

#[cfg(test)]
mod tests {
    use iced::Size;

    use super::webview_bounds;

    #[test]
    fn webview_bounds_fill_window_from_origin() {
        let bounds = webview_bounds(Size::new(1200.0, 800.0));
        let position = bounds.position.to_logical::<f64>(1.0);
        let size = bounds.size.to_logical::<f64>(1.0);

        assert_eq!(position.x, 0.0);
        assert_eq!(position.y, 0.0);
        assert_eq!(size.width, 1200.0);
        assert_eq!(size.height, 800.0);
    }

    #[test]
    fn webview_bounds_clamp_empty_dimensions() {
        let bounds = webview_bounds(Size::new(0.0, 0.0));
        let size = bounds.size.to_logical::<f64>(1.0);

        assert_eq!(size.width, 1.0);
        assert_eq!(size.height, 1.0);
    }
}
