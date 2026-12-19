use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeId {
    // Temas Oscuros
    #[default]
    SignalsSlate,
    CyberCyan,
    CrtPhosphor,
    SolarizedDark,
    NordDark,
    AmberRadar,
    // Temas Claros
    SignalsCrisp,
    SolarizedLight,
    NordLight,
    PaperLab,
    EmeraldClean,
}

impl ThemeId {
    pub const fn is_dark(&self) -> bool {
        matches!(
            self,
            Self::SignalsSlate
                | Self::CyberCyan
                | Self::CrtPhosphor
                | Self::SolarizedDark
                | Self::NordDark
                | Self::AmberRadar
        )
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::SignalsSlate => "Signals Slate (Predeterminado)",
            Self::CyberCyan => "Cyber Cyan (Satelital)",
            Self::CrtPhosphor => "CRT Phosphor Green (Laboratorio)",
            Self::SolarizedDark => "Solarized Dark (Precisión)",
            Self::NordDark => "Nord Dark (Ártico)",
            Self::AmberRadar => "Amber Radar (Radar Vintage)",
            Self::SignalsCrisp => "Signals Crisp (Predeterminado)",
            Self::SolarizedLight => "Solarized Light (Cálido)",
            Self::NordLight => "Nord Snow (Nieve)",
            Self::PaperLab => "Paper Lab (Alto Contraste)",
            Self::EmeraldClean => "Emerald Clean (Esmeralda)",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::SignalsSlate => "Azul marino moderno con alta definición y contraste equilibrado.",
            Self::CyberCyan => "Acentos cian brillante sobre negro espacial para misiones satelitales.",
            Self::CrtPhosphor => "Estilo instrumental de fósforo verde P31 tipo osciloscopio analógico.",
            Self::SolarizedDark => "Paleta clásica de precisión con reducción ergonómica de fatiga ocular.",
            Self::NordDark => "Tonos nórdicos glaciales con acentos azul hielo elegantes.",
            Self::AmberRadar => "Tonos cálidos de tubo de radar militar y receptores de onda corta.",
            Self::SignalsCrisp => "Blanco puro con bordes definidos, textos oscuros y trazas de alto contraste.",
            Self::SolarizedLight => "Fondo crema-pergamino cálido sin destellos agresivos.",
            Self::NordLight => "Paleta clara suave inspirada en la bruma y nieve ártica.",
            Self::PaperLab => "Contraste extremo para proyecciones, aulas o laboratorios iluminados.",
            Self::EmeraldClean => "Tonos esmeralda frescos con alta claridad tipográfica.",
        }
    }

    pub fn all_dark() -> &'static [ThemeId] {
        &[
            ThemeId::SignalsSlate,
            ThemeId::CyberCyan,
            ThemeId::CrtPhosphor,
            ThemeId::SolarizedDark,
            ThemeId::NordDark,
            ThemeId::AmberRadar,
        ]
    }

    pub fn all_light() -> &'static [ThemeId] {
        &[
            ThemeId::SignalsCrisp,
            ThemeId::SolarizedLight,
            ThemeId::NordLight,
            ThemeId::PaperLab,
            ThemeId::EmeraldClean,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WaterfallPalette {
    #[default]
    Turbo,
    ClassicJet,
    Viridis,
    Plasma,
    PhosphorGreen,
    Inferno,
}

impl WaterfallPalette {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Turbo => "Google Turbo (Perceptual)",
            Self::ClassicJet => "SDR# Clásico (Jet)",
            Self::Viridis => "Viridis (Científico)",
            Self::Plasma => "Plasma (Vibrante)",
            Self::PhosphorGreen => "Verde Fósforo CRT",
            Self::Inferno => "Inferno (Térmico)",
        }
    }

    pub fn all() -> &'static [WaterfallPalette] {
        &[
            Self::Turbo,
            Self::ClassicJet,
            Self::Viridis,
            Self::Plasma,
            Self::PhosphorGreen,
            Self::Inferno,
        ]
    }

    #[inline]
    pub fn color(&self, t: f32) -> [u8; 4] {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Turbo => {
                // Aproximación polinómica suave de Google Turbo
                let r = (34.61 + t * (1172.0 + t * (-8971.0 + t * (27196.0 + t * (-38753.0 + t * 20743.0))))).clamp(0.0, 255.0) as u8;
                let g = (23.31 + t * (557.3 + t * (1225.0 + t * (-6380.0 + t * (10800.0 + t * -6243.0))))).clamp(0.0, 255.0) as u8;
                let b = (27.2 + t * (3211.0 + t * (-15328.0 + t * (27840.0 + t * (-22569.0 + t * 6839.0))))).clamp(0.0, 255.0) as u8;
                [r, g, b, 255]
            }
            Self::ClassicJet => {
                if t < 0.20 {
                    let f = t / 0.20;
                    [(12.0 * (1.0 - f)) as u8, (16.0 + 104.0 * f) as u8, (48.0 + 162.0 * f) as u8, 255]
                } else if t < 0.45 {
                    let f = (t - 0.20) / 0.25;
                    [(20.0 * f) as u8, (120.0 + 70.0 * f) as u8, (210.0 - 130.0 * f) as u8, 255]
                } else if t < 0.70 {
                    let f = (t - 0.45) / 0.25;
                    [(20.0 + 225.0 * f) as u8, (190.0 + 20.0 * f) as u8, (80.0 - 60.0 * f) as u8, 255]
                } else if t < 0.90 {
                    let f = (t - 0.70) / 0.20;
                    [(245.0 - 5.0 * f) as u8, (210.0 - 160.0 * f) as u8, 20, 255]
                } else {
                    let f = (t - 0.90) / 0.10;
                    [(240.0 + 15.0 * f) as u8, (50.0 + 205.0 * f) as u8, (20.0 + 220.0 * f) as u8, 255]
                }
            }
            Self::Viridis => {
                // Mapa Viridis perceptualmente uniforme
                if t < 0.25 {
                    let f = t / 0.25;
                    [(68.0 - 20.0 * f) as u8, (1.0 + 83.0 * f) as u8, (84.0 + 60.0 * f) as u8, 255]
                } else if t < 0.50 {
                    let f = (t - 0.25) / 0.25;
                    [(48.0 - 17.0 * f) as u8, (84.0 + 56.0 * f) as u8, (144.0 - 2.0 * f) as u8, 255]
                } else if t < 0.75 {
                    let f = (t - 0.50) / 0.25;
                    [(31.0 + 80.0 * f) as u8, (140.0 + 47.0 * f) as u8, (142.0 - 60.0 * f) as u8, 255]
                } else {
                    let f = (t - 0.75) / 0.25;
                    [(111.0 + 142.0 * f) as u8, (187.0 + 45.0 * f) as u8, (82.0 - 44.0 * f) as u8, 255]
                }
            }
            Self::Plasma => {
                // Mapa Plasma
                if t < 0.25 {
                    let f = t / 0.25;
                    [(13.0 + 71.0 * f) as u8, (8.0 + 10.0 * f) as u8, (135.0 + 42.0 * f) as u8, 255]
                } else if t < 0.50 {
                    let f = (t - 0.25) / 0.25;
                    [(84.0 + 97.0 * f) as u8, (18.0 + 46.0 * f) as u8, (177.0 - 67.0 * f) as u8, 255]
                } else if t < 0.75 {
                    let f = (t - 0.50) / 0.25;
                    [(181.0 + 48.0 * f) as u8, (64.0 + 72.0 * f) as u8, (110.0 - 75.0 * f) as u8, 255]
                } else {
                    let f = (t - 0.75) / 0.25;
                    [(229.0 + 11.0 * f) as u8, (136.0 + 115.0 * f) as u8, (35.0 + 1.0 * f) as u8, 255]
                }
            }
            Self::PhosphorGreen => {
                // Monocromático verde fósforo P31
                let g = (t * 255.0) as u8;
                let r = ((t - 0.7).max(0.0) / 0.3 * 220.0) as u8;
                let b = ((t - 0.85).max(0.0) / 0.15 * 200.0) as u8;
                [r, g, b, 255]
            }
            Self::Inferno => {
                // Térmico negro a amarillo fuego
                if t < 0.25 {
                    let f = t / 0.25;
                    [(87.0 * f) as u8, (12.0 * f) as u8, (80.0 * f) as u8, 255]
                } else if t < 0.50 {
                    let f = (t - 0.25) / 0.25;
                    [(87.0 + 100.0 * f) as u8, (12.0 + 40.0 * f) as u8, (80.0 - 45.0 * f) as u8, 255]
                } else if t < 0.75 {
                    let f = (t - 0.50) / 0.25;
                    [(187.0 + 62.0 * f) as u8, (52.0 + 95.0 * f) as u8, (35.0 - 25.0 * f) as u8, 255]
                } else {
                    let f = (t - 0.75) / 0.25;
                    [(249.0 + 3.0 * f) as u8, (147.0 + 108.0 * f) as u8, (10.0 + 140.0 * f) as u8, 255]
                }
            }

        }
    }
}
