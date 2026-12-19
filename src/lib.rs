//! # signal-instrument
//!
//! Instrumento virtual en Rust para visualizar y analizar señales digitalizadas
//! (espectro, cascada/waterfall, osciloscopio I/Q, diagrama de ojo y constelación).

pub mod config;
pub mod dsp;

pub use config::{ThemeId, WaterfallPalette};
pub use dsp::{compute_spectrum_db, fft_radix2_inplace, WindowType};

#[cfg(feature = "egui")]
pub mod file_dialog;
#[cfg(feature = "egui")]
pub mod icons;
#[cfg(feature = "egui")]
pub mod spectrogram;
#[cfg(feature = "egui")]
pub mod theme;
#[cfg(feature = "egui")]
pub mod virtual_sink;
#[cfg(feature = "egui")]
pub mod web_utils;
#[cfg(feature = "egui")]
pub mod widget;

#[cfg(feature = "egui")]
pub use spectrogram::{render_spectrogram_widget, SpectrogramState};
#[cfg(feature = "egui")]
pub use theme::AppTheme;
#[cfg(feature = "egui")]
pub use virtual_sink::{VirtualSinkModal, VirtualSinkTab};
#[cfg(feature = "egui")]
pub use widget::SignalInstrument;
