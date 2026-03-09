# Investigación: dfh - AWS Device Farm Helper CLI

**Fecha**: 2026-03-09
**Feature**: [spec.md](./spec.md)

## Framework CLI

**Decisión**: `clap` con macros derive
**Justificación**: Estándar de facto en Rust para CLIs. Soporte nativo de subcomandos anidados (`dfh projects list`), validación en tiempo de compilación, `#[clap(flatten)]` para opciones globales compartidas (`--profile`, `--region`).
**Alternativas descartadas**: `argh` (convenciones no-Unix), `pico-args` (muy minimalista, sin generación de help).

## AWS SDK

**Decisión**: `aws-sdk-devicefarm` + `aws-config`
**Justificación**: SDK oficial de AWS, GA desde noviembre 2023, mantenido activamente. La autenticación usa la cadena de credenciales por defecto via `aws_config::load_from_env().await` (env vars → archivos ~/.aws → instance profile). No requiere código custom para SSO o perfiles.
**Versión**: ~1.68.0 (se incrementa frecuentemente, auto-generado desde modelos Smithy).

## Runtime Async

**Decisión**: `tokio` con `features = ["full"]`
**Justificación**: Requerido por el AWS SDK para Rust. No hay alternativa compatible.

## UX de Terminal

| Necesidad | Crate | Justificación |
|-----------|-------|---------------|
| Barras de progreso | `indicatif` | Estándar de facto. Soporta `MultiProgress` para uploads concurrentes, estimación de ETA. |
| Tablas | `comfy-table` | Robusto, auto-wrap de contenido, cross-platform. |
| Salida con color | `console` (incluido por `indicatif`) | Detección de terminal, estilos ANSI, cross-platform. |
| Actualización en vivo (watch) | `indicatif` spinners + refresh periódico | Suficiente para polling de estado. `ratatui` sería overkill para un comando watch. |

## Gestión de Configuración

**Decisión**: `dirs` + `toml` + `serde`
**Justificación**: `dirs::config_dir()` da la ruta correcta por plataforma (`~/.config/dfh/`). TOML es idiomático en el ecosistema Rust. `serde` con derive para serialización. No se necesitan crates más pesados para una config simple.
**Alternativas descartadas**: `config-rs`, `confique` (excesivos para config simple de CLI).

## Manejo de Errores

**Decisión**: `anyhow` + `thiserror`
**Justificación**: Patrón estándar en Rust. `thiserror` para definir enums de error estructurados en módulos internos. `anyhow` en la capa de aplicación para propagación con `.context()`.

## Estructura del Proyecto

**Decisión**: Layout idiomático con módulos por subcomando.

```
src/
  main.rs              # Punto de entrada: parsear args, cargar config, despachar
  cli.rs               # Parser clap + enum de Subcommands
  config.rs            # Struct Config, carga/guardado desde TOML
  client.rs            # Wrapper de inicialización del cliente AWS Device Farm
  commands/
    mod.rs             # Re-exports
    projects.rs        # projects list, projects create, projects set-default
    runs.rs            # runs list, runs get, runs watch, run (crear ejecución)
    uploads.rs         # uploads create, uploads list
    devices.rs         # devices list, device-pools list/create/delete
    artifacts.rs       # artifacts list, artifacts download
    config_cmd.rs      # config set, config get
  error.rs             # Definiciones de error con thiserror
  output.rs            # Formateo de tablas, helpers de salida JSON
```

## Estrategia de Testing

**Decisión**: Trait abstraction + `mockall` para unit tests, `aws-smithy-mocks` para comportamiento SDK.
**Justificación**: Definir un trait sobre las operaciones de Device Farm usadas, implementarlo para el cliente real, usar `mockall` para unit tests. `aws-smithy-mocks` para testear comportamiento específico del SDK (paginación, reintentos).
**Alternativas consideradas**: `StaticReplayClient` (bueno para regresión pero más setup), `wiremock-rs` (server mock local, útil para integration tests).

## Streaming y Concurrencia (Performance)

**Decisión**: `tokio::io` para streaming de archivos, `tokio::task::JoinSet` para descargas concurrentes.
**Justificación**: Alineado con el principio VIII (Performance Consciente) de la constitución. Los uploads y downloads DEBEN usar streaming para evitar cargar archivos completos en memoria. El AWS SDK ya soporta `ByteStream` para uploads y respuestas con body streameable para downloads. Para descargas de artefactos múltiples, usar `JoinSet` permite concurrencia controlada con un límite configurable de tareas simultáneas.
**Decisiones específicas**:
- Uploads: Usar `ByteStream::from_path()` que hace streaming desde disco.
- Downloads: Leer el body de la respuesta HTTP en chunks y escribir a disco incrementalmente.
- Concurrencia: Máximo 8 descargas simultáneas por defecto (balance entre velocidad y no saturar la red/API).
- Paginación: Usar los tokens de paginación del SDK en lugar de traer todos los resultados de una vez.

## Seguridad de Archivos

**Decisión**: Sanitización de paths + permisos restrictivos.
**Justificación**: Alineado con el principio VII (Seguridad por Defecto). Los nombres de artefactos provienen de la API de AWS y podrían contener caracteres de path traversal. Al escribir artefactos a disco, se DEBE validar que el path resultante esté dentro del directorio de salida especificado.
**Decisiones específicas**:
- Usar `Path::components()` para filtrar componentes `..` y paths absolutos.
- El archivo de configuración (`config.toml`) se crea con permisos `0600` (solo usuario).
- No loguear ARNs completos ni URLs pre-firmadas en mensajes de error.
