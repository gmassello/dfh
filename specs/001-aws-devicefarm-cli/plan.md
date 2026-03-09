# Plan de Implementación: dfh - AWS Device Farm Helper CLI

**Branch**: `001-aws-devicefarm-cli` | **Fecha**: 2026-03-09 | **Spec**: [spec.md](./spec.md)
**Input**: Especificación de feature desde `specs/001-aws-devicefarm-cli/spec.md`

## Resumen

CLI en Rust que simplifica la interacción con AWS Device Farm, permitiendo subir apps, ejecutar tests en dispositivos reales, monitorear ejecuciones y descargar artefactos desde la terminal con un solo comando en lugar de múltiples pasos en la consola AWS.

## Contexto Técnico

**Lenguaje/Versión**: Rust 1.75+
**Dependencias Principales**: `clap` (CLI), `aws-sdk-devicefarm` + `aws-config` (AWS), `tokio` (async), `indicatif` (progreso), `comfy-table` (tablas), `serde` + `toml` (config), `anyhow` + `thiserror` (errores), `dirs` (rutas de plataforma)
**Almacenamiento**: Archivo TOML local (`~/.config/dfh/config.toml`)
**Testing**: `cargo test`, `mockall` para mocks de trait, `aws-smithy-mocks` para comportamiento SDK
**Plataforma Objetivo**: Linux, macOS, Windows (cross-platform)
**Tipo de Proyecto**: CLI
**Objetivos de Rendimiento**: Respuesta sub-segundo para comandos de listado, subidas limitadas por ancho de banda de red
**Restricciones**: Sin dependencias de runtime externas más allá de credenciales AWS configuradas
**Escala/Alcance**: Herramienta individual para desarrolladores y equipos QA, integrable en CI/CD

## Verificación de Constitución

*GATE: Constitución v1.3.0 ratificada. 8 principios verificados.*

| Principio | Estado | Notas |
|-----------|--------|-------|
| I. Simplicidad y YAGNI | ✅ | Single crate, sin abstracciones prematuras |
| II. Clean Code | ✅ | Módulos por subcomando, nombres descriptivos |
| III. SOLID | ✅ | Subordinado a YAGNI; traits solo cuando testabilidad lo requiera |
| IV. DRY | ✅ | output.rs y client.rs centralizan lógica compartida |
| V. TDD | ✅ | mockall + aws-smithy-mocks; ciclo Red→Green→Refactor |
| VI. Manejo de Errores | ✅ | thiserror en módulos, anyhow en capa de app |
| VII. Seguridad | ✅ | Cadena de credenciales estándar, permisos restrictivos en config, sanitización de paths |
| VIII. Performance | ✅ | Streaming para I/O, descargas concurrentes, paginación |

Sin violaciones. No se requiere Complexity Tracking.

## Estructura del Proyecto

### Documentación (este feature)

```text
specs/001-aws-devicefarm-cli/
├── plan.md              # Este archivo
├── spec.md              # Especificación de feature
├── research.md          # Investigación de tecnologías
├── data-model.md        # Modelo de datos
├── quickstart.md        # Guía de inicio rápido
├── contracts/
│   └── cli-commands.md  # Contratos de comandos CLI
└── tasks.md             # Tareas (generado por /speckit.tasks)
```

### Código Fuente (raíz del repositorio)

```text
src/
├── main.rs              # Punto de entrada: parsear args, cargar config, despachar
├── cli.rs               # Parser clap + enum de Subcommands
├── config.rs            # Struct Config, carga/guardado desde TOML
├── client.rs            # Wrapper de inicialización del cliente AWS Device Farm
├── output.rs            # Formateo de tablas, helpers de salida JSON
├── error.rs             # Definiciones de error con thiserror
└── commands/
    ├── mod.rs           # Re-exports
    ├── run.rs           # dfh run (crear ejecución completa)
    ├── runs.rs          # dfh runs list/get/watch
    ├── projects.rs      # dfh projects list/create/set-default
    ├── devices.rs       # dfh devices list
    ├── device_pools.rs  # dfh device-pools list/create/delete
    ├── uploads.rs       # dfh uploads create/list
    ├── artifacts.rs     # dfh artifacts list/download
    └── config_cmd.rs    # dfh config set/get

tests/
├── integration/
│   ├── mod.rs
│   └── cli_tests.rs     # Tests de integración del CLI
└── unit/
    └── mod.rs           # Tests unitarios con mocks
```

**Decisión de Estructura**: Proyecto único (single crate) con módulos por subcomando. Cada archivo en `commands/` define sus propios Args de clap y una función async `execute()`. El main.rs despacha al comando correspondiente via match sobre el enum de subcomandos.

## Seguimiento de Complejidad

> Sin violaciones de constitución. No aplica.
