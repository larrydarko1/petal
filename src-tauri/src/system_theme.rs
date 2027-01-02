//! Reads the desktop's colours, one way per platform.

#[cfg(target_os = "linux")]
pub use linux::{refresh, watch};
#[cfg(target_os = "macos")]
pub use macos::refresh;

/// A colour as CSS writes it, from channels between 0 and 1.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn hex(red: f64, green: f64, blue: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the clamp keeps the product between 0 and 255"
    )]
    let byte = |channel: f64| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(red), byte(green), byte(blue))
}

#[cfg(target_os = "linux")]
mod linux {
    use gtk::gdk::RGBA;
    use gtk::prelude::{StyleContextExt, WidgetExt};
    use tauri::{AppHandle, Manager};

    use crate::commands::theme::{update_theme, Surfaces, SystemTheme};

    // Each colour under every name it goes by, first match wins. libadwaita's names come first: a
    // theme that sets them means them. KDE's `_breeze` names come before GTK's own because the
    // AppImage forces the Adwaita theme, and there only KDE's still hold the user's colours.
    const BACKGROUND: [&str; 3] = [
        "view_bg_color",
        "theme_base_color_breeze",
        "theme_base_color",
    ];
    const TEXT: [&str; 3] = [
        "view_fg_color",
        "theme_text_color_breeze",
        "theme_text_color",
    ];
    const TOOLBAR: [&str; 3] = [
        "headerbar_bg_color",
        "theme_header_background_breeze",
        "theme_bg_color",
    ];
    const TOOLBAR_TEXT: [&str; 3] = [
        "headerbar_fg_color",
        "theme_header_foreground_breeze",
        "theme_fg_color",
    ];
    const ACCENT: [&str; 3] = [
        "accent_color",
        "theme_selected_bg_color_breeze",
        "theme_selected_bg_color",
    ];

    /// Reads the theme now, and again after every change GTK reports.
    pub fn watch(app: &AppHandle) -> tauri::Result<()> {
        refresh(app)?;
        if let Some(window) = app.get_webview_window("main") {
            let app = app.clone();
            window
                .gtk_window()?
                .connect_style_updated(move |window| update_theme(&app, read(window)));
        }
        Ok(())
    }

    pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
        if let Some(window) = app.get_webview_window("main") {
            update_theme(app, read(&window.gtk_window()?));
        }
        Ok(())
    }

    /// `None` unless the theme names all four surfaces: half a theme could put text on its own colour.
    fn read(widget: &impl WidgetExt) -> Option<SystemTheme> {
        let style = widget.style_context();
        let find = |names: [&str; 3]| names.iter().find_map(|name| style.lookup_color(name));
        let (background, text) = (find(BACKGROUND)?, find(TEXT)?);
        Some(SystemTheme {
            accent: find(ACCENT).as_ref().map(hex),
            surfaces: Some(Surfaces {
                is_dark: luminance(&background) < luminance(&text),
                background: hex(&background),
                text: hex(&text),
                toolbar: hex(&find(TOOLBAR)?),
                toolbar_text: hex(&find(TOOLBAR_TEXT)?),
            }),
        })
    }

    /// Drops the alpha: Petal's window is opaque, so there is nothing behind it to show.
    fn hex(color: &RGBA) -> String {
        super::hex(color.red(), color.green(), color.blue())
    }

    /// How bright a colour looks, by Rec. 709's weights.
    fn luminance(color: &RGBA) -> f64 {
        0.0722f64.mul_add(
            color.blue(),
            0.2126f64.mul_add(color.red(), 0.7152 * color.green()),
        )
    }

    #[cfg(test)]
    mod tests {
        use super::{luminance, RGBA};

        #[test]
        fn luminance_ranks_colours_the_way_the_eye_does() {
            let grey = RGBA::new(0.5, 0.5, 0.5, 1.0);
            let blue = RGBA::new(0.0, 0.0, 1.0, 1.0);
            let yellow = RGBA::new(1.0, 1.0, 0.0, 1.0);
            assert!(luminance(&blue) < luminance(&grey));
            assert!(luminance(&grey) < luminance(&yellow));
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2_app_kit::{NSColor, NSColorSpace};

    use tauri::AppHandle;

    use crate::commands::theme::{update_theme, SystemTheme};

    pub fn refresh(app: &AppHandle) {
        update_theme(app, Some(read()));
    }

    /// The accent alone: `WebKit` follows light and dark, but gives every page the default blue.
    fn read() -> SystemTheme {
        let accent = NSColor::controlAccentColor()
            .colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
            .map(|color| {
                super::hex(
                    color.redComponent(),
                    color.greenComponent(),
                    color.blueComponent(),
                )
            });
        SystemTheme {
            accent,
            surfaces: None,
        }
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use super::hex;

    #[test]
    fn hex_writes_each_channel_as_two_digits() {
        assert_eq!(hex(0.0, 0.533_333, 1.0), "#0088ff");
    }

    #[test]
    fn hex_clamps_a_channel_outside_the_srgb_range() {
        // A wide-gamut accent converted to sRGB can land just outside it.
        assert_eq!(hex(-0.02, 1.04, 0.5), "#00ff80");
    }
}
