# dfh — AWS Device Farm Helper CLI

CLI en Rust que simplifica la interacción con [AWS Device Farm](https://aws.amazon.com/device-farm/), permitiendo subir apps, ejecutar tests en dispositivos reales, monitorear ejecuciones y descargar artefactos desde la terminal.

## Instalación

### Desde código fuente

```bash
git clone <repo-url>
cd dfh
cargo build --release
```

El binario estará en `target/release/dfh`.

### Requisitos

- Rust 1.75+
- Credenciales AWS configuradas via variables de entorno:

```bash
export AWS_ACCESS_KEY_ID=tu-access-key
export AWS_SECRET_ACCESS_KEY=tu-secret-key
export AWS_SESSION_TOKEN=tu-session-token  # requerido si usás credenciales temporales
```

Alternativamente se pueden configurar en `~/.aws/credentials`.

## Inicio Rápido

```bash
# Configurar proyecto por defecto
dfh projects list
dfh projects set-default --name "Mi Proyecto"

# Ejecutar tests en dispositivos reales
dfh run \
  --app ./app.apk \
  --tests ./tests.zip \
  --device-pool "Top Devices" \
  --wait

# Monitorear una ejecución en vivo
dfh runs watch <run-arn>

# Descargar artefactos (logs, capturas, videos)
dfh artifacts download <run-arn> --output ./resultados
```

## Comandos

| Comando | Descripción |
|---------|-------------|
| `dfh run` | Subir app + tests y ejecutar en Device Farm |
| `dfh runs list` | Listar ejecuciones de tests |
| `dfh runs get <arn>` | Ver detalles de una ejecución |
| `dfh runs watch <arn>` | Monitorear ejecución en vivo |
| `dfh projects list` | Listar proyectos |
| `dfh projects create --name <nombre>` | Crear proyecto |
| `dfh projects set-default --name <nombre>` | Configurar proyecto por defecto |
| `dfh devices list` | Listar dispositivos disponibles |
| `dfh device-pools list` | Listar device pools |
| `dfh device-pools create --name <nombre> --rules <reglas>` | Crear device pool |
| `dfh uploads create --type <tipo> --file <ruta>` | Subir artefacto |
| `dfh uploads list` | Listar uploads |
| `dfh artifacts list <run-arn>` | Listar artefactos de una ejecución |
| `dfh artifacts download <run-arn>` | Descargar artefactos |
| `dfh config set` | Configurar valores por defecto |
| `dfh config get` | Ver configuración actual |

## Opciones Globales

```
--profile <NOMBRE>     Perfil AWS a usar
--region <REGION>      Región AWS
--project <NOMBRE|ARN> Proyecto Device Farm
--output-format <FMT>  Formato de salida: table (default) o json
```

## Configuración

dfh almacena configuración en `~/.config/dfh/config.toml`:

```bash
# Configurar defaults
dfh config set --profile staging --region us-west-2

# Ver configuración actual
dfh config get
```

Los flags de línea de comandos siempre tienen prioridad sobre la configuración almacenada.

## Integración CI/CD

```bash
dfh run \
  --app ./app.apk \
  --tests ./tests.zip \
  --device-pool "CI Pool" \
  --wait \
  --output-format json

# Código de salida: 0 = tests pasaron, 1 = error, 2 = tests fallaron
```

## Desarrollo

```bash
cargo build              # Compilar
cargo test               # Ejecutar tests
cargo clippy             # Linting
cargo fmt                # Formatear código
```

## Licencia

MIT
