# Guía de Inicio Rápido: dfh

## Requisitos Previos

- Rust 1.75+ instalado
- Credenciales AWS configuradas (`~/.aws/credentials` o variables de entorno)
- Acceso a AWS Device Farm en la región correspondiente

## Instalación

```bash
cargo install dfh
```

O desde el código fuente:

```bash
git clone <repo-url>
cd dfh
cargo build --release
```

## Configuración Inicial

```bash
# Configurar perfil y región por defecto
dfh config set --profile mi-perfil --region us-west-2

# Configurar proyecto por defecto
dfh projects list
dfh projects set-default --name "Mi Proyecto"
```

## Flujo Típico

### 1. Ejecutar tests en dispositivos reales

```bash
# Comando todo-en-uno: sube app, sube tests, ejecuta y espera resultados
dfh run \
  --app ./app-debug.apk \
  --tests ./tests.zip \
  --device-pool "Top Devices" \
  --wait
```

### 2. Monitorear una ejecución

```bash
# Listar ejecuciones recientes
dfh runs list

# Ver detalles de una ejecución
dfh runs get arn:aws:devicefarm:us-west-2:123:run:abc-123

# Monitorear en vivo
dfh runs watch arn:aws:devicefarm:us-west-2:123:run:abc-123
```

### 3. Descargar artefactos para depuración

```bash
# Descargar logs, capturas y videos
dfh artifacts download arn:aws:devicefarm:us-west-2:123:run:abc-123 --output ./resultados
```

### 4. Gestionar device pools

```bash
# Listar dispositivos disponibles
dfh devices list --os android --min-version 12

# Crear un pool personalizado
dfh device-pools create --name "Android 12+" --rules "os=android,version>=12"
```

## Integración CI/CD

```bash
# Usar salida JSON para scripting
dfh run \
  --app ./app.apk \
  --tests ./tests.zip \
  --device-pool "CI Pool" \
  --wait \
  --output-format json

# Código de salida: 0 = tests pasaron, 2 = tests fallaron
echo $?
```
