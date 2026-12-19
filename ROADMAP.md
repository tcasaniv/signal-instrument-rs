# Roadmap — `signal-instrument` (`signal-instrument-rs`)

## Visión y Alcance

`signal-instrument` es un **instrumento virtual de laboratorio en software** para visualizar y analizar cualquier señal digitalizada (proveniente de streaming SDR/red o de archivo), reemplazando equipos físicos en la parte de visualización y análisis.

## Política de Versionado (`MAJOR.MINOR.PATCH`)

- **`MAJOR` (`X.0.0`):** cambios incompatibles en la API pública (o estabilización en `1.0.0`).
- **`MINOR` (`0.X.0`):** nuevas capacidades compatibles hacia atrás (nuevas vistas, mediciones, fuentes en vivo).
- **`PATCH` (`0.0.X`):** correcciones de bugs, mejoras internas y optimizaciones sin romper la API pública.

---

## `v0.1.0` — Base Modular y Modo Standalone
- [x] Arquitectura desacoplada con features `no-ui` (`default-features = false`), `egui` (default) y `standalone`.
- [x] Paletas científicas (`WaterfallPalette`), núcleo DSP (FFT radix-2, ventanas, magnitud dB) y generación de espectrograma PNG.
- [x] Binario independiente (`cargo run --features standalone`) con apertura de archivos I/Q mediante `iq-files` y visualización de metadatos.
- [ ] Migración completa del widget avanzado (`virtual_sink.rs` + `spectrogram.rs`) desde `signals-sdr`.

---

## `v0.2.0` — Mediciones Automáticas (`MINOR`)
- [ ] Cálculo de **EVM**, **SNR estimado**, **potencia RMS / dBFS** y **ancho de banda ocupado (OBW)**.
- [ ] Cursores diferenciales (`Δf`, `Δt`, `ΔdB`) mejorados en espectro y osciloscopio.

---

## `v0.3.0` — Entradas en Streaming (`MINOR`)
- [ ] Integración opcional con **`sdr-network`** (`rtl_tcp`, UDP/TCP) para analizar señales en vivo directamente desde la app `standalone`.

---

## `v1.0.0` — API Estable (`MAJOR`)
- [ ] Congelación de API pública para integración a largo plazo en apps `egui`/`eframe` y herramientas CLI.
