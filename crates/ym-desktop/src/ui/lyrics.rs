use super::*;

impl App {
    pub(crate) fn draw_lyrics(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        bevel(ui.painter(), rect, PANEL, false);
        let inner = rect.shrink(6.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("lyrics"));
        child.set_clip_rect(inner);
        child.label(RichText::new("LYRICS").color(GREEN).strong());
        child.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("lyrics_scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                if let Some(text) = &self.lyrics {
                    for line in text.lines() {
                        ui.label(RichText::new(line).color(TEXT).size(11.0));
                    }
                } else {
                    ui.label(RichText::new("NO LYRICS LOADED").color(TEXT_DIM).size(10.0));
                }
            });
    }
}
