# Contratos CLI: dfh - AWS Device Farm Helper CLI

**Fecha**: 2026-03-09

## Opciones Globales

Disponibles en todos los comandos:

| Flag | Tipo | Descripción |
|------|------|-------------|
| `--profile <NAME>` | String | Perfil AWS a usar (sobreescribe config) |
| `--region <REGION>` | String | Región AWS (sobreescribe config) |
| `--project <NAME\|ARN>` | String | Proyecto Device Farm (sobreescribe default) |
| `--output-format <FORMAT>` | `table\|json` | Formato de salida (default: `table`) |
| `--help` | Flag | Muestra ayuda |
| `--version` | Flag | Muestra versión |

---

## Comandos

### `dfh run`

Crea y ejecuta un test run en Device Farm.

```
dfh run --app <FILE|ARN> --tests <FILE|ARN> --device-pool <NAME|ARN> [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--app` | Sí | String | Ruta al APK/IPA o ARN de upload existente |
| `--tests` | Sí | String | Ruta al paquete de tests o ARN de upload existente |
| `--device-pool` | Sí | String | Nombre o ARN del device pool |
| `--test-type` | No | String | Tipo de test (auto-detectado si no se especifica) |
| `--name` | No | String | Nombre del run (auto-generado si no se especifica) |
| `--wait` | No | Flag | Esperar a que el run termine y mostrar resultados |
| `--timeout` | No | u32 | Timeout en minutos para `--wait` (default: 60) |

**Salida (table)**: ARN del run, enlace de estado, resumen de resultados (si `--wait`)
**Salida (json)**: Objeto TestRun completo
**Código de salida**: 0 si éxito (o tests pasaron con `--wait`), 1 si error, 2 si tests fallaron con `--wait`

---

### `dfh runs list`

Lista ejecuciones de tests de un proyecto.

```
dfh runs list [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--limit` | No | u32 | Cantidad máxima de resultados (default: 20) |
| `--status` | No | String | Filtrar por estado |

**Salida (table)**: Tabla con nombre, estado, resultado, dispositivos, fecha

---

### `dfh runs get <ARN>`

Muestra detalles de una ejecución específica.

```
dfh runs get <ARN>
```

**Salida (table)**: Detalles del run + tabla de resultados por dispositivo

---

### `dfh runs watch <ARN>`

Monitorea una ejecución en vivo hasta que termine.

```
dfh runs watch <ARN> [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--interval` | No | u32 | Intervalo de polling en segundos (default: 10) |

**Salida**: Actualizaciones de estado en vivo, resumen final al completar
**Código de salida**: 0 si tests pasaron, 2 si fallaron

---

### `dfh projects list`

Lista todos los proyectos de Device Farm.

```
dfh projects list
```

**Salida (table)**: Tabla con nombre, ARN, fecha de creación

---

### `dfh projects create`

Crea un nuevo proyecto de Device Farm.

```
dfh projects create --name <NAME>
```

**Salida**: ARN y nombre del proyecto creado

---

### `dfh projects set-default`

Establece un proyecto como default para comandos subsiguientes.

```
dfh projects set-default --name <NAME|ARN>
```

**Salida**: Confirmación del proyecto configurado como default

---

### `dfh devices list`

Lista dispositivos disponibles en Device Farm.

```
dfh devices list [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--os` | No | String | Filtrar por SO (`android`, `ios`) |
| `--min-version` | No | String | Versión mínima del SO |
| `--manufacturer` | No | String | Filtrar por fabricante |
| `--form-factor` | No | String | Filtrar por factor de forma (`phone`, `tablet`) |

**Salida (table)**: Tabla con nombre, SO, versión, fabricante, factor de forma, disponibilidad

---

### `dfh device-pools list`

Lista device pools de un proyecto.

```
dfh device-pools list
```

**Salida (table)**: Tabla con nombre, ARN, tipo (curado/privado), cantidad de dispositivos

---

### `dfh device-pools create`

Crea un device pool personalizado.

```
dfh device-pools create --name <NAME> --rules <RULES>
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--name` | Sí | String | Nombre del device pool |
| `--rules` | Sí | String | Reglas en formato `attr=value,attr>=value` |
| `--description` | No | String | Descripción del pool |

**Salida**: ARN y nombre del device pool creado

---

### `dfh device-pools delete <ARN>`

Elimina un device pool.

```
dfh device-pools delete <ARN>
```

**Salida**: Confirmación de eliminación

---

### `dfh uploads create`

Sube un artefacto a Device Farm.

```
dfh uploads create --type <TYPE> --file <PATH>
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--type` | Sí | String | Tipo de upload (`android-app`, `ios-app`, `instrumentation-test`, `xctest`, `appium-java`, `appium-python`, `appium-node`) |
| `--file` | Sí | String | Ruta al archivo a subir |
| `--name` | No | String | Nombre del upload (default: nombre del archivo) |

**Salida**: ARN, nombre, estado del upload con barra de progreso durante subida

---

### `dfh uploads list`

Lista uploads de un proyecto.

```
dfh uploads list [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--type` | No | String | Filtrar por tipo |

**Salida (table)**: Tabla con nombre, tipo, estado, fecha de creación

---

### `dfh artifacts list <RUN-ARN>`

Lista artefactos de una ejecución.

```
dfh artifacts list <RUN-ARN>
```

**Salida (table)**: Tabla con artefactos agrupados por tipo (logs, capturas, videos)

---

### `dfh artifacts download <RUN-ARN>`

Descarga artefactos de una ejecución.

```
dfh artifacts download <RUN-ARN> [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--output` | No | String | Directorio de salida (default: `./dfh-artifacts/<run-name>/`) |
| `--type` | No | String | Filtrar por tipo de artefacto (`log`, `screenshot`, `video`) |

**Salida**: Progreso de descarga, resumen de archivos descargados
**Estructura de salida**:
```
<output>/
├── <device-name>/
│   ├── <test-suite>/
│   │   ├── logs/
│   │   ├── screenshots/
│   │   └── videos/
```

---

### `dfh config set`

Configura valores por defecto.

```
dfh config set [OPTIONS]
```

| Argumento | Requerido | Tipo | Descripción |
|-----------|-----------|------|-------------|
| `--profile` | No | String | Perfil AWS por defecto |
| `--region` | No | String | Región AWS por defecto |
| `--default-project` | No | String | Proyecto por defecto |
| `--output-format` | No | String | Formato de salida por defecto |

**Salida**: Confirmación de valores configurados

---

### `dfh config get`

Muestra la configuración actual.

```
dfh config get
```

**Salida**: Tabla con todos los valores de configuración actuales y su origen (archivo, env, default)
