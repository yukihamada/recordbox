//! The SOLUNA logo: one SVG asset (sun mark + wordmark in a single colour, `assets/brand/`),
//! drawn wherever the app shows its name as a logo, and the record tile as the app icon.

use eframe::egui;
use egui::{Color32, Rect, Ui};

/// Sun mark and wordmark, `fill="currentColor"`: the colour is set when drawing.
pub const LOGO_SVG: &str = include_str!("../assets/brand/soluna-logo.svg");
/// The app icon (a record split along its middle on a rounded tile), small-size drawing:
/// the manual's page icon.
pub const MARK_SVG: &str = include_str!("../assets/brand/soluna-icon.svg");
/// The app icon as pictures, for the window and the Dock: the regular one and the one for
/// the system's dark appearance.
const ICON_PNG: &[u8] = include_bytes!("../assets/brand/soluna-icon-512.png");
const ICON_DARK_PNG: &[u8] = include_bytes!("../assets/brand/soluna-icon-dark-512.png");
/// Width / height of the logo's view box (6232 x 1784 units).
pub const LOGO_ASPECT: f32 = 6232.0 / 1784.0;

/// The logo as one SVG, its ink drawn in `col`.
fn logo_svg(col: &str) -> String {
    LOGO_SVG.replace("currentColor", col)
}

fn hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// The logo in colour `c` as an image of the given height (pt), its width following.
pub fn logo_image(c: Color32, height: f32) -> egui::Image<'static> {
    let col = hex(c);
    let svg = logo_svg(&col);
    egui::Image::from_bytes(format!("bytes://recordbox-logo2-{col}.svg"), svg.into_bytes()).fit_to_exact_size(egui::vec2(height * LOGO_ASPECT, height))
}

/// Draws the logo with its view box's top-left corner at `rect.min`, `rect.height()` tall.
pub fn paint_logo(ui: &Ui, rect: Rect, c: Color32) {
    let r = Rect::from_min_size(rect.min, egui::vec2(rect.height() * LOGO_ASPECT, rect.height()));
    logo_image(c, rect.height()).paint_at(ui, r);
}

/// The app icon as RGBA pixels, for the window and Dock icon. `dark`: the variant for the
/// system's dark appearance.
pub fn app_icon(dark: bool) -> Option<egui::IconData> {
    let img = image::load_from_memory(if dark { ICON_DARK_PNG } else { ICON_PNG }).ok()?.to_rgba8();
    let (width, height) = (img.width(), img.height());
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

/// The system is in its dark appearance (macOS: the global AppleInterfaceStyle setting).
pub fn system_dark() -> bool {
    std::process::Command::new("/usr/bin/defaults").args(["read", "-g", "AppleInterfaceStyle"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "Dark").unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use eframe::egui;

    #[test]
    fn logo_and_icon_render() {
        let svg = super::logo_svg("#FFFFFF");
        let img = egui_extras::image::load_svg_bytes_with_size(svg.as_bytes(), Some(egui::SizeHint::Size(349, 100))).unwrap();
        assert_eq!(img.size, [349, 100]);
        let at = |x: usize, y: usize| img.pixels[y * 349 + x];
        // The sun mark sits at the left; the wordmark fills the rest, all in the asked colour.
        let ink = |x0: usize, x1: usize| (x0..x1).any(|x| (0..100).any(|y| at(x, y).a() > 200 && at(x, y).r() > 200));
        assert!(ink(0, 60), "sun mark should be drawn on the left");
        assert!(ink(120, 349), "SOLUNA wordmark should be drawn to the right");
        for dark in [false, true] {
            let m = super::app_icon(dark).unwrap();
            assert_eq!((m.width, m.height), (512, 512));
        }
    }
}
