mod assets;
mod editor;
mod prelude;
mod render;
mod widgets;
use crate::prelude::*;
use crate::{assets::Assets, editor::WgslEditor, render::RenderViewport, widgets::RotatedLabel};
use eframe::egui::{
    self, CentralPanel, Color32, FontFamily, FontId, Label, MenuBar, Panel, RichText, ScrollArea,
    TextStyle, Window,
};
use eframe::egui_wgpu;

struct App {
    // Windows & Panels:
    #[allow(unused)]
    viewport: RenderViewport,
    editor: WgslEditor,
    properties_panel: bool,
    debug_panel: bool,

    // Tools:
    tool_nigward: bool,

    // Data:
    log: Vec<String>,
}

impl App {
    /// Name of the application binary to be found in $PATH.
    const NAME: &'static str = "wgsltoy";

    /// Initialize [`App`] state.
    fn new(cc: &eframe::CreationContext) -> Self {
        info!("Data directory: {:?}", App::get_data_dir());
        let viewport = RenderViewport::new(cc).unwrap();
        Self {
            viewport,
            editor: WgslEditor::new(),
            properties_panel: false,
            debug_panel: false,
            tool_nigward: false,
            log: Vec::<String>::default(),
        }
    }

    /// Push log messages to the stack.
    fn log(&mut self, message: impl Into<String>) {
        self.log.push(message.into());
    }

    /// Save project data to disk.
    /// `file`: The file to save to.
    /// `overwrite`: Optional closure to run if an existing file is encountered. Meant for confirmation pop-ups.
    #[allow(unused)]
    fn save_project(file: &Path, overwrite: impl Fn(&Path) -> bool) -> std::io::Result<()> {
        todo!();
    }

    /// Returns canonical data directory for [`Self::NAME`].
    fn get_data_dir() -> std::io::Result<std::path::PathBuf> {
        let path = std::env::var_os("XDG_DATA_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".local/share"))
            })
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "No data directory found")
            })?;
        let path = path.join(Self::NAME);
        std::fs::canonicalize(&path)
    }
}

impl eframe::App for App {
    fn on_exit(&mut self) {
        debug!("Exiting app.");
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut style = ui.style().as_ref().clone();
        style.text_styles = [
            (TextStyle::Heading, FontId::new(30.0, FontFamily::Monospace)),
            (TextStyle::Body, FontId::new(18.0, FontFamily::Monospace)),
            (TextStyle::Button, FontId::new(22.0, FontFamily::Monospace)),
            (TextStyle::Small, FontId::new(14.0, FontFamily::Monospace)),
            (
                TextStyle::Monospace,
                FontId::new(14.0, FontFamily::Monospace),
            ),
        ]
        .into();
        ui.set_style(style);

        // Nigward tool:
        Window::new("nigward_tool")
            .open(&mut self.tool_nigward)
            .resizable(true)
            .show(ui, |ui| {
                ui.image(Assets::NIGWARD);
                ui.allocate_space(ui.available_size());
            });
        // Shader editor:
        if self.editor.open {
            self.editor.show(ui);
        }
        // Menu Bar:
        MenuBar::new().ui(ui, |ui| {
            // ui.style_mut().visuals.panel_fill = style.clone().visuals.panel_fill;
            ui.visuals_mut().panel_fill = Color32::LIGHT_RED;
            ui.horizontal(|ui| {
                ui.menu_button("project", |ui| {
                    if ui.button("new").clicked() {
                        self.log("`project>new` does nothing.");
                    };
                    if ui.button("open").clicked() {
                        self.log("`project>open` does nothing.");
                    };
                    if ui.button("exit").clicked() {
                        ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    };
                });
                ui.separator();
                ui.menu_button("window", |ui| {
                    if ui.button("shader editor").clicked() {
                        debug!("Opening shader editor.");
                        self.editor.open = true;
                        ui.close();
                    }
                });
            });
        });
        // Toolbar:
        Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                let button_size = egui::vec2(64.0, 64.0);
                let button_radius = 5.0_f32;
                // Shader editor:
                if {
                    ui.add(
                        egui::Image::new(Assets::SCRIPT_ICON)
                            .fit_to_exact_size(button_size)
                            .corner_radius(button_radius)
                            .sense(egui::Sense::click()),
                    )
                    .on_hover_text_at_pointer("shader_editor")
                    .clicked()
                } {
                    debug!("Opening shader editor window.");
                    self.editor.open = true;
                }
                // Nigward tool:
                if {
                    ui.add(
                        egui::Image::new(Assets::NIGWARD)
                            .fit_to_exact_size(button_size)
                            .corner_radius(button_radius)
                            .sense(egui::Sense::click()),
                    )
                    .on_hover_text_at_pointer("nigward_tool")
                    .clicked()
                } {
                    debug!("Opening nigward window.");
                    self.tool_nigward = true;
                }
            });
        });
        // Side panel tabs:
        Panel::right("side_panel_tabs")
            .resizable(false)
            .max_size(40.)
            .show(ui, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(2.0, 2.0);
                if {
                    RotatedLabel::new("properties")
                        .angle((-90.0_f32).to_radians())
                        .button(ui)
                        .clicked()
                } {
                    self.properties_panel = !self.properties_panel;
                }
                ui.separator();
                if {
                    RotatedLabel::new("debug")
                        .angle((-90.0_f32).to_radians())
                        .button(ui)
                        .clicked()
                } {
                    self.debug_panel = !self.debug_panel;
                }
            });
        // Properties Panel:
        if self.properties_panel {
            let title = "properties";
            Panel::right(title).resizable(true).show(ui, |ui| {
                ui.label(format!("{}:", title));
                ui.separator();
                ui.allocate_space(ui.available_size());
            });
        }
        // Debug Panel:
        // Prints debug messages from the renderer
        if self.debug_panel {
            let title = "debug";
            Panel::right(title).resizable(true).show(ui, |ui| {
                ui.label(format!("{}:", title));
                ui.separator();
                if !self.log.is_empty() {
                    ScrollArea::vertical().show(ui, |ui| {
                        for line in &self.log {
                            egui::Frame::default()
                                .fill(ui.style().visuals.panel_fill.linear_multiply(0.25))
                                .inner_margin(egui::Margin::same(5))
                                .corner_radius(5)
                                .show(ui, |ui| {
                                    ui.add(
                                        Label::new(RichText::new(line).small())
                                            .wrap_mode(egui::TextWrapMode::Extend)
                                            .selectable(true),
                                    );
                                });
                        }
                    });
                }
                ui.allocate_space(ui.available_size());
            });
        }
        // Renderer Viewport:
        CentralPanel::default().show(ui, |ui| {
            egui::Frame::canvas(ui.style()).show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::Vec2::splat(300.0), egui::Sense::drag());
                self.viewport.angle += response.drag_motion().x * 0.01;
                ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                    rect,
                    render::RenderViewportCallback {
                        angle: self.viewport.angle,
                    },
                ))
            })
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_resizable(true)
            .with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "My RSS App",
        options,
        Box::new(|ctx| {
            egui_extras::install_image_loaders(&ctx.egui_ctx);
            Ok(Box::new(App::new(ctx)))
        }),
    )
}
