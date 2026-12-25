use super::*;

impl App {
    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let painter = ui.painter();
        painter.text(
            egui::pos2(rect.left() + 6.0, rect.center().y),
            Align2::LEFT_CENTER,
            shorten(&self.status, 52),
            FontId::monospace(9.0),
            GREEN_DIM,
        );
        let elapsed = self.started.elapsed().as_secs();
        painter.text(
            egui::pos2(rect.right() - 6.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:02}:{:02} UPTIME", elapsed / 60, elapsed % 60),
            FontId::monospace(9.0),
            TEXT_DIM,
        );
    }

    /// In screenshot mode with autoplay, wait until the sound really starts.
    pub(crate) fn needs_audio(&self) -> bool {
        self.screenshot.is_some() && self.current.is_some()
    }

    pub(crate) fn maybe_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else {
            return;
        };
        let audio_ready = self.playing
            && self
                .audio
                .as_ref()
                .map(|audio| audio.position().as_millis() > 1200)
                .unwrap_or(false);
        let signin_ready = self
            .signin
            .as_ref()
            .map(|signin| signin.user_code.is_some() || signin.error.is_some())
            .unwrap_or(false);
        let ready = (!self.list.is_empty() && (!self.needs_audio() || audio_ready))
            || signin_ready
            || self.started.elapsed() > Duration::from_secs(15);
        if !ready {
            ctx.request_repaint();
            return;
        }
        if !self.screenshot_wanted {
            self.screenshot_wanted = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            ctx.request_repaint();
            return;
        }

        let mut image = None;
        ctx.input(|input| {
            for event in &input.raw.events {
                if let egui::Event::Screenshot { image: shot, .. } = event {
                    image = Some(shot.clone());
                }
            }
        });

        if let Some(image) = image {
            let size = image.size;
            let mut bytes = Vec::with_capacity(size[0] * size[1] * 4);
            for pixel in &image.pixels {
                bytes.extend_from_slice(&pixel.to_array());
            }
            match image::save_buffer(
                &path,
                &bytes,
                size[0] as u32,
                size[1] as u32,
                image::ColorType::Rgba8,
            ) {
                Ok(()) => eprintln!("screenshot saved to {path}"),
                Err(error) => eprintln!("screenshot failed: {error}"),
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

