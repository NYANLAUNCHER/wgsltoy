//! Crate-wide interface to access asset files.
use eframe::egui;

/// Static asset data.
pub struct Assets;

#[allow(dead_code)]
impl Assets {
    pub const SCRIPT_ICON: egui::ImageSource<'_> =
        egui::include_image!("../assets/script_icon.png");
    pub const NIGWARD: egui::ImageSource<'_> = egui::include_image!("../assets/nigward.jpg");
}
