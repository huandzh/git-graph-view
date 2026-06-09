#[cfg(test)]
pub(crate) mod harness {
use egui::{Context, Color32, RawInput, CentralPanel, Ui, FullOutput};

/// A minimal test harness for rendering egui widgets headlessly.
pub(crate) struct UiHarness {
    ctx: Context,
}

impl UiHarness {
    pub(crate) fn new() -> Self {
        Self { ctx: Context::default() }
    }

    /// Run a closure inside a CentralPanel, returns the FullOutput with shapes.
    /// Note: uses `FnOnce` — the closure is called exactly once.
    pub(crate) fn draw(&mut self, add_contents: impl FnOnce(&mut Ui)) -> FullOutput {
        let input = RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut add = Some(add_contents);
        self.ctx.run(input, |ctx| {
            let add = add.take().expect("draw called only once");
            CentralPanel::default().show(ctx, add);
        })
    }

        /// Count shapes of a specific type by matching on the enum variant name.
        pub(crate) fn shape_count(&self, output: &FullOutput, variant_prefix: &str) -> usize {
            output.shapes.iter().filter(|cs| {
                let debug = format!("{:?}", cs.shape);
                debug.starts_with(variant_prefix)
            }).count()
        }

        /// Collect all text strings from painted shapes.
        pub(crate) fn captured_texts(&self, output: &FullOutput) -> Vec<String> {
            let mut texts = Vec::new();
            for clipped in &output.shapes {
                if let egui::epaint::Shape::Text(text_shape) = &clipped.shape {
                    texts.push(text_shape.galley.job.text.clone());
                }
            }
            texts
        }

        /// Count circle shapes (filled or stroked).
        pub(crate) fn circle_count(&self, output: &FullOutput) -> usize {
            self.shape_count(output, "Circle")
        }

        /// Count line segment shapes.
        pub(crate) fn line_count(&self, output: &FullOutput) -> usize {
            self.shape_count(output, "LineSegment")
        }

        /// Extract fill colors of all Circle shapes.
        pub(crate) fn circle_fills(&self, output: &FullOutput) -> Vec<Color32> {
            output.shapes.iter().filter_map(|cs| {
                if let egui::epaint::Shape::Circle(circle) = &cs.shape {
                    Some(circle.fill)
                } else {
                    None
                }
            }).collect()
        }
    }
}
