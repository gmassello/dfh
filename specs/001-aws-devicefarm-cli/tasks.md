# Tasks: dfh - AWS Device Farm Helper CLI

**Input**: Documentos de diseño desde `/specs/001-aws-devicefarm-cli/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: TDD obligatorio por constitución del proyecto (Principio V). Los tests se escriben ANTES de la implementación.

**Organización**: Las tareas están agrupadas por historia de usuario para permitir implementación y testing independiente de cada historia.

## Formato: `[ID] [P?] [Story] Descripción`

- **[P]**: Puede ejecutarse en paralelo (archivos distintos, sin dependencias)
- **[Story]**: Historia de usuario a la que pertenece (ej. US1, US2)
- Incluye rutas exactas de archivos en las descripciones

---

## Fase 1: Setup (Infraestructura Compartida)

**Propósito**: Inicialización del proyecto y estructura básica

- [ ] T001 Inicializar proyecto Rust con `cargo init --name dfh` y configurar Cargo.toml con dependencias: clap (derive), tokio (full), aws-sdk-devicefarm, aws-config, serde (derive), toml, anyhow, thiserror, indicatif, comfy-table, dirs, mockall (dev), aws-smithy-mocks (dev)
- [ ] T002 Crear estructura de directorios: `src/commands/`, `tests/integration/`, `tests/unit/`
- [ ] T003 [P] Configurar rustfmt.toml y clippy.toml con configuración pedantic
- [ ] T004 [P] Crear .github/workflows/ci.yml con steps: cargo fmt --check, cargo clippy, cargo test

---

## Fase 2: Fundacional (Prerequisitos Bloqueantes)

**Propósito**: Infraestructura central que DEBE completarse antes de CUALQUIER historia de usuario

**CRITICO**: Ninguna historia de usuario puede comenzar hasta que esta fase esté completa

### Tests Fundacionales

- [ ] T005 [P] Escribir tests para parsing de configuración TOML (cargar, guardar, valores por defecto, merge con flags CLI) en tests/unit/config_test.rs — DEBEN FALLAR
- [ ] T006 [P] Escribir tests para formateo de salida (tabla y JSON) con datos de ejemplo en tests/unit/output_test.rs — DEBEN FALLAR
- [ ] T007 [P] Escribir tests para tipos de error estructurados y mensajes accionables en tests/unit/error_test.rs — DEBEN FALLAR

### Implementación Fundacional

- [ ] T008 Implementar tipos de error en src/error.rs: DfhError enum con variantes (AwsAuth, AwsApi, Config, Upload, Download, NotFound, InvalidInput) y mensajes accionables
- [ ] T009 Implementar struct Config con carga/guardado TOML en src/config.rs: campos profile, region, default_project, output_format. Ubicación: dirs::config_dir()/dfh/config.toml. Permisos 0600 al crear
- [ ] T010 Implementar helpers de salida en src/output.rs: funciones para renderizar tabla (comfy-table) y JSON (serde_json) según OutputFormat
- [ ] T011 Definir CLI top-level con clap derive en src/cli.rs: struct Cli con opciones globales (--profile, --region, --project, --output-format, --help, --version) y enum Commands con todos los subcomandos
- [ ] T012 Implementar inicialización del cliente AWS Device Farm en src/client.rs: función async que recibe Config y devuelve Client configurado con perfil/región
- [ ] T013 Implementar main.rs: parsear args con clap, cargar config, inicializar client, despachar al comando correspondiente via match sobre Commands
- [ ] T014 Crear src/commands/mod.rs con re-exports de todos los módulos de comandos

**Checkpoint**: Fundación lista — la implementación de historias de usuario puede comenzar

---

## Fase 3: Historia de Usuario 1 — Subir y Ejecutar Tests en Dispositivos Reales (Prioridad: P1) MVP

**Objetivo**: Un usuario puede subir su app y tests, y ejecutar un test run en Device Farm con un solo comando

**Test Independiente**: Ejecutar `dfh run --app ./app.apk --tests ./tests.zip --device-pool "Top Devices" --wait` y verificar que sube, ejecuta y muestra resultados

### Tests para Historia de Usuario 1

> **NOTA: Escribir estos tests PRIMERO, asegurar que FALLAN antes de implementar**

- [ ] T015 [P] [US1] Escribir test unitario para lógica de upload: detectar tipo de archivo por extensión, crear upload en Device Farm, subir via URL pre-firmada con streaming en tests/unit/upload_test.rs
- [ ] T016 [P] [US1] Escribir test unitario para lógica de creación de run: validar parámetros requeridos (app, tests, device-pool), crear scheduled run en tests/unit/run_test.rs
- [ ] T017 [P] [US1] Escribir test unitario para lógica de espera de run (--wait): polling de estado, timeout, formateo de resumen de resultados en tests/unit/run_wait_test.rs

### Implementación para Historia de Usuario 1

- [ ] T018 [US1] Implementar función de upload con streaming en src/commands/run.rs: crear upload via API, obtener URL pre-firmada, subir archivo con ByteStream::from_path(), mostrar progreso con indicatif, esperar estado Succeeded
- [ ] T019 [US1] Implementar creación de test run en src/commands/run.rs: resolver device pool por nombre o ARN, auto-detectar test type por extensión, llamar schedule_run, mostrar ARN y enlace
- [ ] T020 [US1] Implementar lógica de --wait en src/commands/run.rs: polling con intervalo configurable, mostrar spinner con indicatif, al completar mostrar resumen (pass/fail por dispositivo), código de salida 0/2
- [ ] T021 [US1] Implementar comando `dfh run` completo con clap Args en src/commands/run.rs: orquestar upload de app + tests + creación de run + wait opcional. Soportar tanto rutas de archivo como ARNs existentes

**Checkpoint**: La Historia de Usuario 1 DEBE ser funcional e independientemente testeable

---

## Fase 4: Historia de Usuario 2 — Monitorear Ejecuciones de Tests (Prioridad: P1)

**Objetivo**: Un usuario puede listar runs, ver detalles y monitorear en vivo

**Test Independiente**: Ejecutar `dfh runs list`, `dfh runs get <arn>` y `dfh runs watch <arn>` y verificar salida correcta

### Tests para Historia de Usuario 2

- [ ] T022 [P] [US2] Escribir test unitario para listado de runs: formateo de tabla con estado, resultado, contadores, fecha en tests/unit/runs_test.rs
- [ ] T023 [P] [US2] Escribir test unitario para detalle de run: resultados por dispositivo, contadores por job en tests/unit/runs_test.rs
- [ ] T024 [P] [US2] Escribir test unitario para watch: polling, actualización de estado, detección de completado en tests/unit/runs_test.rs

### Implementación para Historia de Usuario 2

- [ ] T025 [US2] Implementar comando `dfh runs list` en src/commands/runs.rs: listar runs del proyecto con paginación, filtro por --status, --limit, formatear tabla con nombre/estado/resultado/dispositivos/fecha
- [ ] T026 [US2] Implementar comando `dfh runs get` en src/commands/runs.rs: obtener run por ARN, listar jobs (resultados por dispositivo), mostrar contadores detallados
- [ ] T027 [US2] Implementar comando `dfh runs watch` en src/commands/runs.rs: polling con --interval (default 10s), spinner de indicatif, actualización en vivo del estado, resumen al completar, código de salida 0/2

**Checkpoint**: Las Historias de Usuario 1 Y 2 DEBEN funcionar independientemente

---

## Fase 5: Historia de Usuario 3 — Gestionar Proyectos (Prioridad: P2)

**Objetivo**: Un usuario puede listar, crear y configurar proyectos por defecto

**Test Independiente**: Ejecutar `dfh projects list`, `dfh projects create --name "Test"` y `dfh projects set-default --name "Test"`

### Tests para Historia de Usuario 3

- [ ] T028 [P] [US3] Escribir test unitario para listado, creación y set-default de proyectos en tests/unit/projects_test.rs

### Implementación para Historia de Usuario 3

- [ ] T029 [US3] Implementar comando `dfh projects list` en src/commands/projects.rs: listar proyectos con nombre, ARN, fecha de creación
- [ ] T030 [US3] Implementar comando `dfh projects create` en src/commands/projects.rs: crear proyecto por nombre, mostrar ARN
- [ ] T031 [US3] Implementar comando `dfh projects set-default` en src/commands/projects.rs: resolver proyecto por nombre o ARN, guardar en config.toml como default_project

**Checkpoint**: Historia de Usuario 3 funcional

---

## Fase 6: Historia de Usuario 4 — Gestionar Device Pools (Prioridad: P2)

**Objetivo**: Un usuario puede listar dispositivos, crear y gestionar device pools

**Test Independiente**: Ejecutar `dfh devices list --os android` y `dfh device-pools create --name "Pool" --rules "os=android"`

### Tests para Historia de Usuario 4

- [ ] T032 [P] [US4] Escribir test unitario para listado de dispositivos con filtros y para CRUD de device pools en tests/unit/devices_test.rs

### Implementación para Historia de Usuario 4

- [ ] T033 [US4] Implementar comando `dfh devices list` en src/commands/devices.rs: listar dispositivos con filtros --os, --min-version, --manufacturer, --form-factor. Tabla con nombre/SO/versión/fabricante/factor/disponibilidad
- [ ] T034 [US4] Implementar comando `dfh device-pools list` en src/commands/device_pools.rs: listar pools con nombre, ARN, tipo (curado/privado), cantidad de dispositivos
- [ ] T035 [US4] Implementar comando `dfh device-pools create` en src/commands/device_pools.rs: parsear --rules en formato "attr=value,attr>=value" a reglas de Device Farm, crear pool
- [ ] T036 [US4] Implementar comando `dfh device-pools delete` en src/commands/device_pools.rs: eliminar pool por ARN con confirmación

**Checkpoint**: Historia de Usuario 4 funcional

---

## Fase 7: Historia de Usuario 5 — Descargar Artefactos de Tests (Prioridad: P2)

**Objetivo**: Un usuario puede listar y descargar artefactos de runs completados

**Test Independiente**: Ejecutar `dfh artifacts list <arn>` y `dfh artifacts download <arn> --output ./results`

### Tests para Historia de Usuario 5

- [ ] T037 [P] [US5] Escribir test unitario para listado de artefactos agrupados por tipo en tests/unit/artifacts_test.rs
- [ ] T038 [P] [US5] Escribir test unitario para descarga con streaming, sanitización de paths (prevenir path traversal), y organización por dispositivo/suite en tests/unit/artifacts_test.rs

### Implementación para Historia de Usuario 5

- [ ] T039 [US5] Implementar comando `dfh artifacts list` en src/commands/artifacts.rs: listar artefactos de un run agrupados por tipo (logs, screenshots, videos)
- [ ] T040 [US5] Implementar función de sanitización de paths en src/commands/artifacts.rs: filtrar componentes `..` y paths absolutos de nombres de artefactos recibidos de la API
- [ ] T041 [US5] Implementar comando `dfh artifacts download` en src/commands/artifacts.rs: descargar artefactos con streaming (no cargar en memoria), descargas concurrentes con JoinSet (max 8 simultáneas), organizar en <output>/<device>/<suite>/<type>/, mostrar progreso con MultiProgress

**Checkpoint**: Historia de Usuario 5 funcional

---

## Fase 8: Historia de Usuario 6 — Configuración y Perfiles (Prioridad: P3)

**Objetivo**: Un usuario puede configurar defaults y cambiar entre perfiles

**Test Independiente**: Ejecutar `dfh config set --profile staging --region us-west-2` y luego `dfh config get`

### Tests para Historia de Usuario 6

- [ ] T042 [P] [US6] Escribir test unitario para comandos config set/get: persistencia, override por flags, mostrar origen de cada valor en tests/unit/config_cmd_test.rs

### Implementación para Historia de Usuario 6

- [ ] T043 [US6] Implementar comando `dfh config set` en src/commands/config_cmd.rs: recibir --profile, --region, --default-project, --output-format y guardar en config.toml
- [ ] T044 [US6] Implementar comando `dfh config get` en src/commands/config_cmd.rs: mostrar tabla con todos los valores actuales y su origen (archivo, env, default)

**Checkpoint**: Historia de Usuario 6 funcional

---

## Fase 9: Historia de Usuario 7 — Gestión de Uploads (Prioridad: P3)

**Objetivo**: Un usuario puede subir y listar artefactos independientemente de los runs

**Test Independiente**: Ejecutar `dfh uploads create --type android-app --file ./app.apk` y `dfh uploads list`

### Tests para Historia de Usuario 7

- [ ] T045 [P] [US7] Escribir test unitario para creación y listado de uploads en tests/unit/uploads_test.rs

### Implementación para Historia de Usuario 7

- [ ] T046 [US7] Implementar comando `dfh uploads create` en src/commands/uploads.rs: subir archivo con streaming, mostrar progreso, retornar ARN. Reutilizar lógica de upload de US1 (extraer a función compartida si es la tercera vez — regla DRY)
- [ ] T047 [US7] Implementar comando `dfh uploads list` en src/commands/uploads.rs: listar uploads con filtro --type, tabla con nombre/tipo/estado/fecha

**Checkpoint**: Todas las historias de usuario DEBEN ser independientemente funcionales

---

## Fase 10: Polish y Concerns Transversales

**Propósito**: Mejoras que afectan múltiples historias de usuario

- [ ] T048 [P] Ejecutar cargo clippy -- -W clippy::pedantic y corregir todos los warnings en src/
- [ ] T049 [P] Ejecutar cargo fmt y verificar formateo consistente
- [ ] T050 Validar quickstart.md ejecutando el flujo completo descrito en specs/001-aws-devicefarm-cli/quickstart.md
- [ ] T051 [P] Ejecutar cargo audit y resolver vulnerabilidades en dependencias

---

## Dependencias y Orden de Ejecución

### Dependencias entre Fases

- **Setup (Fase 1)**: Sin dependencias — puede comenzar inmediatamente
- **Fundacional (Fase 2)**: Depende de Fase 1 — BLOQUEA todas las historias
- **Historias de Usuario (Fase 3+)**: Todas dependen de Fase 2
  - US1 y US2 son ambas P1, pero US2 puede reutilizar lógica de polling de US1
  - US3-US7 son independientes entre sí
  - US7 puede reutilizar lógica de upload de US1
- **Polish (Fase 10)**: Depende de todas las historias deseadas

### Dependencias entre Historias

- **US1 (P1)**: Independiente después de Fase 2
- **US2 (P1)**: Independiente después de Fase 2. Puede compartir lógica de polling con US1
- **US3 (P2)**: Independiente después de Fase 2
- **US4 (P2)**: Independiente después de Fase 2
- **US5 (P2)**: Independiente después de Fase 2
- **US6 (P3)**: Independiente después de Fase 2 (config ya implementada en Fase 2, esto agrega comandos CLI)
- **US7 (P3)**: Independiente después de Fase 2. Puede extraer lógica compartida de upload con US1

### Dentro de Cada Historia

- Tests DEBEN escribirse y FALLAR antes de la implementación
- Lógica core antes de integración CLI
- Story completa antes de pasar a la siguiente prioridad
- Commit después de cada tarea o grupo lógico

### Oportunidades de Paralelismo

- T003 + T004 (setup: rustfmt + CI)
- T005 + T006 + T007 (tests fundacionales)
- T015 + T016 + T017 (tests US1)
- T022 + T023 + T024 (tests US2)
- Todas las historias P2 (US3, US4, US5) pueden ejecutarse en paralelo
- Ambas historias P3 (US6, US7) pueden ejecutarse en paralelo
- T048 + T049 + T051 (polish)

---

## Estrategia de Implementación

### MVP Primero (Solo Historia de Usuario 1)

1. Completar Fase 1: Setup
2. Completar Fase 2: Fundacional (CRITICO — bloquea todas las historias)
3. Completar Fase 3: Historia de Usuario 1
4. **PARAR y VALIDAR**: Testear US1 independientemente
5. Desplegar/demostrar si está listo

### Entrega Incremental

1. Setup + Fundacional → Fundación lista
2. US1 → Test independiente → MVP listo
3. US2 → Test independiente → Monitoreo completo
4. US3 + US4 + US5 (paralelo) → Gestión completa
5. US6 + US7 (paralelo) → Features de conveniencia
6. Polish → Release ready

---

## Notas

- Las tareas [P] pueden ejecutarse en paralelo (archivos distintos, sin dependencias)
- La etiqueta [Story] mapea la tarea a la historia de usuario específica
- Cada historia de usuario DEBE ser independientemente completable y testeable
- Verificar que los tests fallan antes de implementar (ciclo TDD Red→Green→Refactor)
- Commit después de cada tarea o grupo lógico
- Detenerse en cualquier checkpoint para validar la historia independientemente
