use super::*;

impl App {
    pub(super) fn draw_wave_section(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        let (clicked, twist) = tree_row(
            ui,
            0,
            "WAVE",
            false,
            Some(self.open_wave),
            "Open or close the WAVE folder",
        );
        if twist || clicked {
            self.open_wave = !self.open_wave;
        }
        if self.open_wave {
            let (clicked, _) = tree_row(
                ui,
                1,
                "MY WAVE",
                self.node == Node::MyWave,
                None,
                "Play your personal My Wave station",
            );
            if clicked {
                *select = Some(Node::MyWave);
            }
        }
    }
}
