# signal-instrument

[![Crates.io](https://img.shields.io/crates/v/signal-instrument.svg)](https://crates.io/crates/signal-instrument)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

Instrumento virtual en Rust para visualizar y analizar señales digitalizadas (en streaming desde SDR/red o cargadas desde archivo), diseñado tanto como **widget embebible para `egui`/`eframe`**, **núcleo DSP sin UI**, o **aplicación independiente** (`standalone`).

## Capacidades

- **Analizador de Espectro y Cascada (Waterfall)** con paletas científicas (`Turbo`, `Viridis`, `Plasma`, `Inferno`, `Grayscale`).
- **Osciloscopio I/Q y en cuadratura** con trigger y zoom.
- **Diagrama de Ojo y Constelación** (recuperación de portadora y sincronismo).
- **Espectrograma estático** de alta resolución y exportación PNG.
- **Modo `standalone`:** ventana independiente lista para abrir archivos I/Q con `iq-files`.

## Features

| Feature | Descripción |
| :--- | :--- |
| `default-features = false` | Núcleo DSP puro sin dependencias de UI |
| `egui` *(default)* | Widget embebible para aplicaciones `egui`/`eframe` |
| `standalone` | Ejecutable independiente con `eframe`, `rfd` e `iq-files` |

## Uso

Como dependencia en `Cargo.toml`:

```toml
[dependencies]
signal-instrument = "0.1"
```

Como aplicación independiente:

```bash
cargo run --features standalone
```

## Versionado y Roadmap

`signal-instrument` sigue [Semantic Versioning](https://semver.org/lang/es/) (`MAJOR.MINOR.PATCH`).  
Consulta [ROADMAP.md](ROADMAP.md) para ver la visión del proyecto y las próximas versiones.

## Repositorio

- Código fuente: <https://github.com/tcasaniv/signal-instrument-rs>

## Licencia

GPL-3.0-or-later
