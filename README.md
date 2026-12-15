# Macro.gg

Alternativa nativa y ultra liviana a iTero.gg escrita **100% en Rust** con `egui` (sin Electron ni Overwolf).

## Qué hace esta primera versión (MVP)

- **Detección automática del cliente de LoL**: encuentra el `lockfile` leyendo el proceso `LeagueClientUx.exe` (sin hardcodear rutas) y se reconecta automáticamente si abrís/cerrás el cliente.
- **Auto-importación de Runas (LCU)**: crea y reutiliza una página propia (`MacroGG: <Campeón>`) sin pisar tus otras páginas de runas si tenés espacio libre. Valida cada ID de runa contra `runesReforged.json` del parche activo para que nunca falle por cambios de temporada.
- **Auto-importación de Builds (Item Set en la tienda)**: inyecta un set gestionado (`MacroGG · <Campeón>`) con bloques de **Inicio**, **Botas**, **Core** y **Situacional**, preservando tus demás conjuntos de objetos.
- **Motor local adaptativo**:
  - Catálogo vivo de **Data Dragon** (`es_AR`) cacheado en disco (`%LOCALAPPDATA%\macrogg\cache\`).
  - Presets curados para campeones populares + generador automático por arquetipo y rol para los 170+ campeones.
  - **Adaptación a la composición enemiga en Champ Select**: ajusta botas (Mercurio vs AP/CC, Blindadas vs AD), fragmento defensivo (Tenacidad vs mucho CC) e ítems situacionales (corta-curas, penetración, MR/Armadura).
  - Overrides externos en `data/builds.json` (ver [data/builds.example.json](data/builds.example.json)) para enchufar a futuro estadísticas por parche o un modelo ML/Riot API sin recompilar.
- **Interfaz minimalista con `egui`**: modo oscuro compacto, buscador instantáneo para ver builds incluso con LoL cerrado, botón "Fijar" (siempre encima) y consumo mínimo (~20–35 MB de RAM y ~0% CPU en reposo).

## Cómo compilar y ejecutar desde VS Code

El proyecto usa [rust-toolchain.toml](rust-toolchain.toml) apuntando a `stable-x86_64-pc-windows-gnu` junto con **WinLibs (MinGW-w64)** — sin necesidad de Visual Studio.

Desde la terminal de VS Code (reiniciala una vez después de instalar WinLibs para cargar el `PATH`):

```powershell
# Correr tests
cargo test

# Ejecutar en desarrollo
cargo run

# Compilar ejecutable optimizado (target\release\macrogg.exe)
cargo build --release
```

## Estructura del proyecto

- `src/main.rs` — Arranque de la app, runtime Tokio y bucle de monitoreo del cliente de LoL.
- `src/ddragon.rs` — Descarga y caché local del catálogo de campeones, ítems y runas de Riot Data Dragon.
- `src/lcu/` — Descubrimiento de `lockfile`, lectura de Champ Select, importador de runas (`/lol-perks/v1/pages`) e importador de Item Sets (`/lol-item-sets/v1/item-sets/{summonerId}/sets`).
- `src/engine/` — Motor de recomendaciones, presets curados, soporte para `data/builds.json` y adaptación a enemigos.
- `src/ui.rs` — Interfaz nativa en `egui`.
