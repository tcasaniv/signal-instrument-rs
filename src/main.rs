//! Aplicación independiente para abrir archivos I/Q y analizarlos con `signal-instrument`.

use eframe::egui;
use iq_files::{read_iq_file, IqFormat};
use signal_instrument::{AppTheme, ThemeId, VirtualSinkModal};

struct StandaloneApp {
    modal: VirtualSinkModal,
    theme: AppTheme,
    samples: Vec<(f32, f32)>,
    sample_rate: u32,
    center_freq_hz: f64,
    info: String,
}

impl Default for StandaloneApp {
    fn default() -> Self {
        let mut modal = VirtualSinkModal::new();
        modal.open = true;
        Self {
            modal,
            theme: AppTheme::new(ThemeId::default()),
            samples: Vec::new(),
            sample_rate: 48_000,
            center_freq_hz: 0.0,
            info: "Ningún archivo cargado. Usa 'Abrir Archivo I/Q...'.".to_string(),
        }
    }
}

impl eframe::App for StandaloneApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.modal.open = true;
        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Abrir Archivo I/Q...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Archivos I/Q", &["wav", "cf32", "fc32", "cs16", "cu8", "raw"])
                        .pick_file()
                    {
                        let ext = path
                            .extension()
                            .and_then(|e| e.to_str())
                            .map(|s| s.to_ascii_lowercase())
                            .unwrap_or_default();
                        let format = match ext.as_str() {
                            "wav" => IqFormat::WavIq16,
                            "cs16" | "sc16" | "i16" => IqFormat::RawSc16Full,
                            "cs8" | "sc8" | "i8" => IqFormat::RawInt8,
                            _ => IqFormat::RawFloat32,
                        };
                        match read_iq_file(&path, format) {
                            Ok((samples, fs)) => {
                                self.sample_rate = fs;
                                self.info = format!(
                                    "{} | {} muestras | {} Hz",
                                    path.file_name().unwrap_or_default().to_string_lossy(),
                                    samples.len(),
                                    fs
                                );
                                self.samples = samples;
                                self.modal.reset_peaks();
                                self.modal.is_playing = true;
                            }
                            Err(e) => self.info = format!("Error al abrir archivo: {}", e),
                        }
                    }
                }
                ui.label(&self.info);
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.modal.render_inline_panel(
                ui,
                &self.theme,
                &self.samples,
                self.sample_rate,
                self.center_freq_hz,
            );
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Signal Instrument",
        options,
        Box::new(|cc| {
            egui_icons::initialize(&cc.egui_ctx);
            Ok(Box::<StandaloneApp>::default())
        }),
    )
}
