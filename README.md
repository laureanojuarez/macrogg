# Macro.gg

Alternativa nativa y ultra liviana a iTero.gg escrita **100% en Rust** con `GPUI` (sin Electron ni Overwolf), compatible con **Windows y macOS**.

## Qué hace esta primera versión (MVP)

- **Detección automática del cliente de LoL**: encuentra el `lockfile` leyendo el proceso `LeagueClientUx.exe` (sin hardcodear rutas) y se reconecta automáticamente si abrís/cerrás el cliente.
- **Auto-importación de Runas (LCU)**: crea y reutiliza una página propia (`MacroGG: <Campeón>`) sin pisar tus otras páginas de runas si tenés espacio libre. Valida cada ID de runa contra `runesReforged.json` del parche activo para que nunca falle por cambios de temporada.
- **Auto-importación de Builds (Item Set en la tienda)**: inyecta un set gestionado (`MacroGG · <Campeón>`) con bloques de **Inicio**, **Botas**, **Core** y **Situacional**, preservando tus demás conjuntos de objetos.
- **Motor local adaptativo**:
  - Catálogo vivo de **Data Dragon** (`es_AR`) cacheado en disco (`%LOCALAPPDATA%\macrogg\cache\`).
  - Presets curados para campeones populares + generador automático por arquetipo y rol para los 170+ campeones.
  - **Adaptación a la composición enemiga en Champ Select**: ajusta botas (Mercurio vs AP/CC, Blindadas vs AD), fragmento defensivo (Tenacidad vs mucho CC) e ítems situacionales (corta-curas, penetración, MR/Armadura).
  - Overrides externos en `data/builds.json` (ver [data/builds.example.json](data/builds.example.json)) para enchufar a futuro estadísticas por parche o un modelo ML/Riot API sin recompilar.
- **Interfaz nativa GPU-acelerada con `GPUI`**: modo oscuro Hextech, tipografía nativa, buscador instantáneo para ver builds incluso con LoL cerrado, botón "Fijar" (siempre encima en Windows) y consumo mínimo de recursos.

## Cómo compilar y ejecutar desde VS Code

El proyecto usa [rust-toolchain.toml](rust-toolchain.toml) en el canal `stable` (MSVC en Windows, nativo en macOS):

- **Windows**: requiere Rust `stable-x86_64-pc-windows-msvc` + **Visual Studio Build Tools** (*Desarrollo para el escritorio con C++* + Windows 10/11 SDK).
- **macOS**: requiere Rust `stable` + Xcode Command Line Tools (`xcode-select --install`).

Desde la terminal de VS Code:

```powershell
# Correr tests
cargo test

# Ejecutar en desarrollo
cargo run

# Compilar ejecutables optimizados (macrogg.exe + macrogg_sync.exe)
cargo build --release
```

## Sincronizar builds reales del meta & OTP (Riot API)

`macrogg_sync` recolecta partidas reales de **Challenger / Grandmaster / Master** del parche actual usando tu Riot API Key, detecta **OTPs** (ponderándolos x2.5) y actualiza automáticamente `data/builds.json`:

1. Creá un archivo `.env` en la raíz del proyecto (ignorado por git) con tu clave:
   ```env
   RIOT_API_KEY=RGAPI-tu-clave-aca
   ```
2. Corré el sincronizador (respeta automáticamente los límites de la Development API Key de Riot):
   ```powershell
   # Ejemplo: 60 partidas únicas de Challenger KR (~600 muestras en ~1.5 min)
   cargo run --release --bin macrogg_sync -- --region kr --matches 60

   # Podés acumular también de EUW o LAS (se fusionan automáticamente)
   cargo run --release --bin macrogg_sync -- --region la2 --matches 40
   ```
3. En **Macro.gg**, tocá **Recargar builds.json** (o reabrí la app) para ver los winrates, partidas OTP y builds reales al instante.

## Arquitectura (Clean Architecture + SOLID + DI)

- `src/domain/` — **Dominio puro** (0 dependencias de red, disco o UI):
  - `models.rs` — Entidades y tipos del dominio (`Role`, `BuildRecommendation`, `DraftCoachReport`, `FlashKey`).
  - `catalog.rs` — Modelo del catálogo de campeones, ítems y runas + validación de parche.
  - `build_index.rs` — Índice en memoria de builds meta/personalizadas.
  - `data/` — Tablas estáticas separadas de la lógica (`presets.rs`, `matchups.rs`).
  - `draft.rs` — Optimizador de matchup y composición 5v5.
  - `coach.rs` — Recomendador de Top 5 counter picks + sinergia de equipo.
  - `engine.rs` — Motor principal (`RecommendationEngine`).
- `src/application/` — **Casos de uso y Puertos (Traits)**:
  - `ports.rs` — Interfaces (`LeagueGateway`, `CatalogProvider`, `BuildRepository`, `SettingsRepository`, `UiNotifier`).
  - `state.rs` — Estado de aplicación y comandos (`AppState`, `AppSettings`, `WorkerCommand`).
  - `import_service.rs` — Caso de uso de auto-importación (`ImportService`).
  - `worker.rs` — Orquestador con Inyección de Dependencias (`ChampSelectOrchestrator`) + tests unitarios con `MockGateway`.
- `src/infrastructure/` — **Adaptadores concretos**:
  - `lcu/` — `LcuHttpGateway`, descubrimiento de `lockfile`, Champ Select, runas, Item Sets y Summoner Spells.
  - `ddragon_client.rs` — Adaptador HTTP + caché de Data Dragon.
  - `json_build_repo.rs` y `json_settings_repo.rs` — Repositorios locales en JSON.
- `src/ui/` — **Presentación (`GPUI`) dividida por componente (SRP)**:
  - `theme.rs`, `icons.rs`, `top_bar.rs`, `controls.rs`, `coach_card.rs`, `hero_card.rs`, `draft_card.rs`, `build_panel.rs`, `runes_panel.rs`, `mod.rs`.
- `src/main.rs` — **Composition Root** (conecta los adaptadores reales con la aplicación y GPUI).
- `src/bin/macrogg_sync.rs` — Recolector CLI High-Elo & OTP vía Riot API.
