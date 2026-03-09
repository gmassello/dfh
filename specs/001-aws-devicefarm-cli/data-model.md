# Modelo de Datos: dfh - AWS Device Farm Helper CLI

**Fecha**: 2026-03-09
**Feature**: [spec.md](./spec.md)

## Entidades

### Project

Representa un proyecto de AWS Device Farm. Contenedor principal para uploads, device pools y ejecuciones de tests.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| arn | String | Identificador único de AWS (Amazon Resource Name) |
| name | String | Nombre legible del proyecto |
| created | DateTime | Fecha de creación |

**Relaciones**: Un Project contiene múltiples Uploads, DevicePools y TestRuns.

---

### Upload

Representa un artefacto subido a Device Farm (paquete de app o de tests).

| Campo | Tipo | Descripción |
|-------|------|-------------|
| arn | String | Identificador único de AWS |
| name | String | Nombre del archivo subido |
| type | UploadType | Tipo de upload (ver enum abajo) |
| status | UploadStatus | Estado actual del upload |
| project_arn | String | ARN del proyecto al que pertenece |
| created | DateTime | Fecha de creación |
| url | String (opcional) | URL pre-firmada para subida |

**Enum UploadType**: `AndroidApp`, `IosApp`, `InstrumentationTest`, `XCTest`, `AppiumTestJava`, `AppiumTestPython`, `AppiumTestNode`, `ExternalData`, `ExtraDataZip`

**Enum UploadStatus**: `Initialized`, `Processing`, `Succeeded`, `Failed`

**Transiciones de estado**:
```
Initialized → Processing → Succeeded
                         → Failed
```

---

### DevicePool

Colección nombrada de reglas de selección de dispositivos.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| arn | String | Identificador único de AWS |
| name | String | Nombre del device pool |
| type | PoolType | Curado (AWS) o privado (custom) |
| rules | Vec<Rule> | Reglas de selección de dispositivos |
| device_count | u32 | Cantidad de dispositivos que coinciden |

**Enum PoolType**: `Curated`, `Private`

**Rule**:

| Campo | Tipo | Descripción |
|-------|------|-------------|
| attribute | String | Atributo del dispositivo (ej. `PLATFORM`, `OS_VERSION`, `MANUFACTURER`) |
| operator | String | Operador de comparación (`EQUALS`, `LESS_THAN`, `GREATER_THAN`, `IN`, `NOT_IN`, `CONTAINS`) |
| value | String | Valor a comparar |

---

### Device

Representa un dispositivo físico disponible en Device Farm.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| arn | String | Identificador único de AWS |
| name | String | Nombre del dispositivo (ej. "Google Pixel 7") |
| platform | Platform | Plataforma (Android/iOS) |
| os_version | String | Versión del SO |
| manufacturer | String | Fabricante |
| model | String | Modelo |
| form_factor | FormFactor | Factor de forma |
| availability | Availability | Disponibilidad actual |

**Enum Platform**: `Android`, `Ios`

**Enum FormFactor**: `Phone`, `Tablet`

**Enum Availability**: `Available`, `HighlyAvailable`, `Busy`, `TemporaryNotAvailable`

---

### TestRun

Ejecución de tests contra un conjunto de dispositivos.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| arn | String | Identificador único de AWS |
| name | String | Nombre de la ejecución |
| status | RunStatus | Estado actual |
| result | RunResult (opcional) | Resultado final |
| project_arn | String | ARN del proyecto |
| device_pool_arn | String | ARN del device pool usado |
| app_upload_arn | String | ARN del upload de la app |
| test_upload_arn | String | ARN del upload de tests |
| counters | Counters | Contadores de resultados |
| created | DateTime | Fecha de creación |
| started | DateTime (opcional) | Fecha de inicio |
| stopped | DateTime (opcional) | Fecha de finalización |

**Enum RunStatus**: `Pending`, `PendingConcurrency`, `PendingDevice`, `Processing`, `Scheduling`, `Preparing`, `Running`, `Completed`, `Stopping`

**Enum RunResult**: `Pending`, `Passed`, `Warned`, `Failed`, `Skipped`, `Errored`, `Stopped`

**Counters**:

| Campo | Tipo | Descripción |
|-------|------|-------------|
| total | u32 | Total de tests |
| passed | u32 | Tests exitosos |
| failed | u32 | Tests fallidos |
| warned | u32 | Tests con advertencias |
| errored | u32 | Tests con errores |
| stopped | u32 | Tests detenidos |
| skipped | u32 | Tests omitidos |

**Transiciones de estado**:
```
Pending → PendingConcurrency → PendingDevice → Scheduling → Preparing → Running → Completed
                                                                                 → Stopping → Completed
```

---

### Artifact

Salida generada por una ejecución de tests.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| arn | String | Identificador único de AWS |
| name | String | Nombre del artefacto |
| type | ArtifactType | Tipo de artefacto |
| extension | String | Extensión del archivo |
| url | String | URL de descarga |

**Enum ArtifactType**: `Screenshot`, `Video`, `Log`, `File`, `Unknown`

---

### DfhConfig (local)

Configuración local persistida de dfh. No es una entidad de AWS.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| profile | String (opcional) | Perfil AWS por defecto |
| region | String (opcional) | Región AWS por defecto |
| default_project | String (opcional) | Nombre o ARN del proyecto por defecto |
| output_format | OutputFormat | Formato de salida por defecto |

**Enum OutputFormat**: `Table`, `Json`

**Ubicación del archivo**: `~/.config/dfh/config.toml` (Linux/macOS), `%APPDATA%\dfh\config.toml` (Windows)
