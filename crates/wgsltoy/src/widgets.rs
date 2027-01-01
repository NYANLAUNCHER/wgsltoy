//! My custom widgets for [`crate`].
use eframe::egui::{self, Color32, FontSelection, Pos2, Rect, Response, Sense, Ui, Widget};
use eframe::emath::Rot2;
use eframe::epaint::TextShape;

#[must_use = "You should put this widget in an ui with `ui.add(widget);`"]
pub struct RotatedLabel {
    text: String,
    angle: f32,
}

#[allow(dead_code)]
impl RotatedLabel {
    pub fn new(text: impl ToString) -> Self {
        Self {
            text: text.to_string(),
            angle: 0.0,
        }
    }

    pub fn text(&self) -> &String {
        &self.text
    }

    pub fn angle(mut self, angle: impl Into<f32>) -> Self {
        self.angle = angle.into();
        self
    }

    /// Returns the size of the axis-aligned bounding box for [`Self`].
    pub fn size(&self, ui: &Ui) -> egui::Vec2 {
        let font_id = FontSelection::Default.resolve(ui.style());
        let galley =
            ui.painter()
                .layout_no_wrap(self.text.clone(), font_id, ui.visuals().text_color());

        Rect::from_center_size(Pos2::ZERO, galley.size())
            .rotate_bb(Rot2::from_angle(self.angle))
            .size()
    }

    /// Same as [`Self::size()`] but adds button padding based on active style.
    /// Will be the same size as the button created by [`Self::button()`]
    pub fn button_size(&self, ui: &Ui) -> egui::Vec2 {
        self.size(ui) + ui.spacing().button_padding * 2.0
    }

    pub fn button(self, ui: &mut Ui) -> Response {
        let galley = {
            let color = ui.visuals().text_color();
            let font_id = FontSelection::Default.resolve(ui.style());

            ui.painter()
                .layout_no_wrap(self.text.clone(), font_id, color)
        };

        let rotation = Rot2::from_angle(self.angle);

        let text_rect = Rect::from_center_size(Pos2::ZERO, galley.size()).rotate_bb(rotation);

        let size = text_rect.size() + ui.spacing().button_padding * 2.0;

        let (rect, response) = ui.allocate_exact_size(size, Sense::click());

        let visuals = ui.style().interact(&response);

        if ui.is_rect_visible(rect) {
            // Button background and border
            ui.painter().rect(
                rect,
                visuals.corner_radius,
                visuals.bg_fill,
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );

            // Rotated text
            let pos = rect.center() - rotation * (galley.size() / 2.0);

            ui.painter().add(TextShape {
                angle: self.angle,
                ..TextShape::new(pos, galley, visuals.text_color())
            });
        }

        response
    }
}

impl Widget for RotatedLabel {
    fn ui(self, ui: &mut Ui) -> Response {
        let galley = {
            let color = ui.style().visuals.text_color();
            let font_id = FontSelection::Default.resolve(ui.style());
            ui.painter().layout_no_wrap(self.text, font_id, color)
        };

        let rotation = Rot2::from_angle(self.angle);

        let (rect, response) = {
            let bounding_rect =
                Rect::from_center_size(Pos2::ZERO, galley.size()).rotate_bb(rotation);
            ui.allocate_exact_size(bounding_rect.size(), Sense::hover())
        };

        if ui.is_rect_visible(rect) {
            let pos = rect.center() - (rotation * (galley.size() / 2.0));

            ui.painter().add(TextShape {
                angle: self.angle,
                ..TextShape::new(pos, galley, Color32::from_rgb(255, 255, 255))
            });
        }

        response
    }
}
