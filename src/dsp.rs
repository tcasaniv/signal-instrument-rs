//! Núcleo DSP puro (sin dependencias de UI) para análisis espectral y visualización I/Q.

/// Tipo de ventana espectral aplicada antes de la FFT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowType {
    Rectangular,
    #[default]
    Hann,
    Hamming,
    Blackman,
}

impl WindowType {
    pub fn weight(self, n: usize, len: usize) -> f32 {
        if len <= 1 {
            return 1.0;
        }
        let nf = n as f32;
        let lf = (len - 1) as f32;
        let two_pi = 2.0 * std::f32::consts::PI;
        match self {
            Self::Rectangular => 1.0,
            Self::Hann => 0.5 * (1.0 - (two_pi * nf / lf).cos()),
            Self::Hamming => 0.54 - 0.46 * (two_pi * nf / lf).cos(),
            Self::Blackman => {
                0.42 - 0.5 * (two_pi * nf / lf).cos() + 0.08 * (2.0 * two_pi * nf / lf).cos()
            }
        }
    }
}

/// Paleta científica de colores para cascada (waterfall) y espectrograma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WaterfallPalette {
    #[default]
    Turbo,
    Viridis,
    Plasma,
    Inferno,
    Grayscale,
}

impl WaterfallPalette {
    /// Convierte un valor normalizado `t` en `[0.0, 1.0]` a `[R, G, B]`.
    pub fn color_rgb(self, t: f32) -> [u8; 3] {
        let x = t.clamp(0.0, 1.0);
        match self {
            Self::Grayscale => {
                let v = (x * 255.0) as u8;
                [v, v, v]
            }
            Self::Turbo => {
                let r = (0.13572138 + x * (4.6153926 + x * (-42.66032258 + x * (132.13108234 + x * (-152.94239396 + x * 59.28637943))))).clamp(0.0, 1.0);
                let g = (0.09140261 + x * (2.19418839 + x * (4.84296658 + x * (-14.18503333 + x * (4.27729857 + x * 2.82956604))))).clamp(0.0, 1.0);
                let b = (0.1066733 + x * (12.64194608 + x * (-60.58204836 + x * (110.36276771 + x * (-89.90310912 + x * 27.34824973))))).clamp(0.0, 1.0);
                [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
            }
            Self::Viridis => lerp_stops(x, &[(68, 1, 84), (59, 82, 139), (33, 145, 140), (94, 201, 98), (253, 231, 37)]),
            Self::Plasma => lerp_stops(x, &[(13, 8, 135), (126, 3, 168), (204, 71, 120), (248, 149, 64), (240, 249, 33)]),
            Self::Inferno => lerp_stops(x, &[(0, 0, 4), (87, 16, 110), (188, 55, 84), (249, 142, 9), (252, 255, 164)]),
        }
    }
}

fn lerp_stops(t: f32, stops: &[(u8, u8, u8)]) -> [u8; 3] {
    if stops.is_empty() {
        return [0, 0, 0];
    }
    if stops.len() == 1 {
        return [stops[0].0, stops[0].1, stops[0].2];
    }
    let scaled = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let idx = (scaled.floor() as usize).min(stops.len() - 2);
    let frac = scaled - idx as f32;
    let a = stops[idx];
    let b = stops[idx + 1];
    [
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * frac) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * frac) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * frac) as u8,
    ]
}

/// FFT radix-2 Cooley-Tukey *in-place* sobre slices `re` e `im` (longitud potencia de 2).
pub fn fft_radix2_inplace(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    debug_assert_eq!(n, im.len());
    debug_assert!(n.is_power_of_two());

    // Reordenamiento bit-reversal
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        for i in (0..n).step_by(len) {
            let mut w_re = 1.0_f32;
            let mut w_im = 0.0_f32;
            for k in 0..(len / 2) {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + len / 2] * w_re - im[i + k + len / 2] * w_im;
                let v_im = re[i + k + len / 2] * w_im + im[i + k + len / 2] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + len / 2] = u_re - v_re;
                im[i + k + len / 2] = u_im - v_im;
                let next_w_re = w_re * wlen_re - w_im * wlen_im;
                let next_w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_w_re;
                w_im = next_w_im;
            }
        }
        len <<= 1;
    }
}

/// Calcula el espectro de potencia en dBFS centrado en DC (`fftshift`) para muestras I/Q.
pub fn compute_spectrum_db(samples: &[(f32, f32)], fft_size: usize, window: WindowType) -> Vec<f32> {
    if fft_size == 0 || !fft_size.is_power_of_two() || samples.is_empty() {
        return Vec::new();
    }
    let mut re = vec![0.0_f32; fft_size];
    let mut im = vec![0.0_f32; fft_size];
    let count = samples.len().min(fft_size);
    for i in 0..count {
        let w = window.weight(i, count);
        re[i] = samples[i].0 * w;
        im[i] = samples[i].1 * w;
    }
    fft_radix2_inplace(&mut re, &mut im);

    let norm = fft_size as f32;
    let half = fft_size / 2;
    let mut out = vec![0.0_f32; fft_size];
    for i in 0..fft_size {
        let shifted = (i + half) % fft_size;
        let mag = (re[shifted] * re[shifted] + im[shifted] * im[shifted]).sqrt() / norm;
        out[i] = 20.0 * mag.max(1e-7).log10();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fft_dc_tone() {
        let samples = vec![(1.0_f32, 0.0_f32); 64];
        let spec = compute_spectrum_db(&samples, 64, WindowType::Rectangular);
        assert_eq!(spec.len(), 64);
        // DC está en el centro tras fftshift (índice 32)
        assert!(spec[32] > -0.1, "DC peak esperado ~0 dB, obtenido {}", spec[32]);
    }

    #[test]
    fn test_palettes_bounds() {
        for pal in [
            WaterfallPalette::Turbo,
            WaterfallPalette::Viridis,
            WaterfallPalette::Plasma,
            WaterfallPalette::Inferno,
            WaterfallPalette::Grayscale,
        ] {
            let _ = pal.color_rgb(-0.5);
            let _ = pal.color_rgb(0.0);
            let _ = pal.color_rgb(0.5);
            let _ = pal.color_rgb(1.0);
            let _ = pal.color_rgb(1.5);
        }
    }
}
