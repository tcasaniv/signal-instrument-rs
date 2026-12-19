//! # signal-instrument
//!
//! Instrumento virtual en Rust para visualizar y analizar señales digitalizadas
//! (espectro, cascada/waterfall, osciloscopio I/Q, diagrama de ojo y constelación).

pub mod dsp;

pub use dsp::{
    compute_spectrum_db, fft_radix2_inplace, WindowType, WaterfallPalette,
};

#[cfg(feature = "egui")]
pub mod widget;

#[cfg(feature = "egui")]
pub use widget::SignalInstrument;
