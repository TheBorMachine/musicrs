use super::*;

impl App {
    pub(crate) fn draw_lyrics(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        bevel(ui.painter(), rect, PANEL, false);
        let inner = rect.shrink(6.0);
        let header = Rect::from_min_max(
            egui::pos2(inner.left(), inner.top()),
            egui::pos2(inner.right(), inner.top() + 18.0),
        );
        section_header(ui, header, "LYRICS");
        let body = Rect::from_min_max(egui::pos2(inner.left(), header.bottom() + 4.0), inner.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body).id_salt("lyrics"));
        child.set_clip_rect(body);
        egui::ScrollArea::vertical()
            .id_salt("lyrics_scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                if let Some(text) = &self.lyrics {
                    for line in text.lines() {
                        ui.label(RichText::new(line).color(TEXT).size(11.0));
                    }
                } else if self.current.is_none() {
                    ui.label(
                        RichText::new("PLAY A TRACK TO SEE ITS LYRICS")
                            .monospace()
                            .color(GREEN_DIM)
                            .size(10.0),
                    );
                } else {
                    ui.label(
                        RichText::new("NO LYRICS FOR THIS TRACK")
                            .monospace()
                            .color(TEXT_DIM)
                            .size(10.0),
                    );
                }
            });
    }
}
