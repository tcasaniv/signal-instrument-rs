//! Aplicación independiente para abrir archivos I/Q y analizarlos con `signal-instrument`.

use eframe::egui;
use iq_files::{read_iq_file, IqFormat};
use signal_instrument::SignalInstrument;

struct StandaloneApp {
    instrument: SignalInstrument,
    samples: Vec<(f32, f32)>,
    info: String,
}

impl Default for StandaloneApp {
    fn default() -> Self {
        Self {
            instrument: SignalInstrument::new(),
            samples: Vec::new(),
            info: "Ningún archivo cargado. Usa 'Abrir Archivo I/Q...'.".to_string(),
        }
    }
}

impl eframe::App for StandaloneApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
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
                                self.instrument.sample_rate = fs as f32;
                                self.info = format!(
                                    "{} | {} muestras | {} Hz",
                                    path.file_name().unwrap_or_default().to_string_lossy(),
                                    samples.len(),
                                    fs
                                );
                                self.samples = samples;
                            }
                            Err(e) => self.info = format!("Error al abrir archivo: {}", e),
                        }
                    }
                }
                ui.label(&self.info);
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.instrument.show(ui, &self.samples);
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Signal Instrument",
        options,
        Box::new(|_cc| Ok(Box::<StandaloneApp>::default())),
    )
}
