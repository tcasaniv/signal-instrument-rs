//! Widget embebible para `egui`/`eframe`.

use crate::dsp::{compute_spectrum_db, WaterfallPalette, WindowType};
use egui::{Color32, Pos2, Rect, Stroke, Ui, Vec2};

/// Pestañas disponibles en el instrumento virtual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InstrumentTab {
    #[default]
    Spectrum,
    Oscilloscope,
    Constellation,
}

/// Estado y widget del instrumento virtual para señales digitalizadas.
pub struct SignalInstrument {
    pub active_tab: InstrumentTab,
    pub fft_size: usize,
    pub window: WindowType,
    pub palette: WaterfallPalette,
    pub sample_rate: f32,
}

impl Default for SignalInstrument {
    fn default() -> Self {
        Self {
            active_tab: InstrumentTab::Spectrum,
            fft_size: 1024,
            window: WindowType::Hann,
            palette: WaterfallPalette::Turbo,
            sample_rate: 48_000.0,
        }
    }
}

impl SignalInstrument {
    pub fn new() -> Self {
        Self::default()
    }

    /// Dibuja el instrumento virtual sobre `samples` (muestras I/Q `(f32, f32)`).
    pub fn show(&mut self, ui: &mut Ui, samples: &[(f32, f32)]) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.active_tab, InstrumentTab::Spectrum, "Espectro");
            ui.selectable_value(&mut self.active_tab, InstrumentTab::Oscilloscope, "Osciloscopio");
            ui.selectable_value(&mut self.active_tab, InstrumentTab::Constellation, "Constelación");
        });
        ui.separator();

        let avail = ui.available_size();
        let size = Vec2::new(avail.x.max(240.0), avail.y.max(180.0));
        let (rect, _resp) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6.0, Color32::from_rgb(16, 20, 28));

        if samples.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Sin muestras cargadas",
                egui::FontId::proportional(14.0),
                Color32::GRAY,
            );
            return;
        }

        match self.active_tab {
            InstrumentTab::Spectrum => self.paint_spectrum(&painter, rect, samples),
            InstrumentTab::Oscilloscope => self.paint_oscilloscope(&painter, rect, samples),
            InstrumentTab::Constellation => self.paint_constellation(&painter, rect, samples),
        }
    }

    fn paint_spectrum(&self, painter: &egui::Painter, rect: Rect, samples: &[(f32, f32)]) {
        let spec = compute_spectrum_db(samples, self.fft_size.min(samples.len().next_power_of_two()), self.window);
        if spec.is_empty() {
            return;
        }
        let min_db = -100.0_f32;
        let max_db = 0.0_f32;
        let n = spec.len();
        let points: Vec<Pos2> = spec
            .iter()
            .enumerate()
            .map(|(i, &db)| {
                let x = rect.left() + (i as f32 / (n - 1).max(1) as f32) * rect.width();
                let norm = ((db - min_db) / (max_db - min_db)).clamp(0.0, 1.0);
                let y = rect.bottom() - norm * rect.height();
                Pos2::new(x, y)
            })
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(1.5, Color32::from_rgb(80, 180, 255))));
    }

    fn paint_oscilloscope(&self, painter: &egui::Painter, rect: Rect, samples: &[(f32, f32)]) {
        let count = samples.len().min(512);
        let mid_y = rect.center().y;
        let amp = rect.height() * 0.42;
        let pts_i: Vec<Pos2> = (0..count)
            .map(|i| {
                let x = rect.left() + (i as f32 / (count - 1).max(1) as f32) * rect.width();
                Pos2::new(x, mid_y - samples[i].0.clamp(-1.0, 1.0) * amp)
            })
            .collect();
        let pts_q: Vec<Pos2> = (0..count)
            .map(|i| {
                let x = rect.left() + (i as f32 / (count - 1).max(1) as f32) * rect.width();
                Pos2::new(x, mid_y - samples[i].1.clamp(-1.0, 1.0) * amp)
            })
            .collect();
        painter.add(egui::Shape::line(pts_i, Stroke::new(1.2, Color32::from_rgb(80, 180, 255))));
        painter.add(egui::Shape::line(pts_q, Stroke::new(1.2, Color32::from_rgb(255, 160, 80))));
    }

    fn paint_constellation(&self, painter: &egui::Painter, rect: Rect, samples: &[(f32, f32)]) {
        let center = rect.center();
        let radius = rect.width().min(rect.height()) * 0.42;
        let step = (samples.len() / 2000).max(1);
        for &(i, q) in samples.iter().step_by(step) {
            let x = center.x + i.clamp(-1.2, 1.2) * radius;
            let y = center.y - q.clamp(-1.2, 1.2) * radius;
            painter.circle_filled(Pos2::new(x, y), 1.8, Color32::from_rgb(80, 220, 140));
        }
    }
}
