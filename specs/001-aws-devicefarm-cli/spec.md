# Especificación de Feature: dfh - AWS Device Farm Helper CLI

**Feature Branch**: `001-aws-devicefarm-cli`
**Creado**: 2026-03-09
**Estado**: Borrador
**Input**: Descripción del usuario: "quiero construir un cli con rust dfh (aws Device Farm Helper) ayudame a definir las funcionalidades"

## Escenarios de Usuario y Testing *(obligatorio)*

### Historia de Usuario 1 - Subir y Ejecutar Tests en Dispositivos Reales (Prioridad: P1)

Como desarrollador mobile, quiero subir mi app (APK/IPA) y paquete de tests a AWS Device Farm e iniciar una ejecución en un conjunto de dispositivos reales, para validar que mi app funciona correctamente en distintos dispositivos sin configuración manual.

**Por qué esta prioridad**: Es la propuesta de valor central de dfh. Sin la capacidad de subir artefactos y ejecutar tests, la herramienta no tiene propósito. Este flujo cubre la razón principal por la que alguien interactúa con Device Farm.

**Test Independiente**: Se puede probar completamente subiendo un APK de ejemplo, seleccionando un device pool y ejecutando un suite de tests. Entrega valor inmediato al reemplazar múltiples clicks en la consola AWS o comandos crudos del AWS CLI con un solo comando simplificado.

**Escenarios de Aceptación**:

1. **Dado** una configuración AWS válida y un nombre de proyecto, **Cuando** el usuario ejecuta `dfh run --project my-project --app ./app.apk --tests ./tests.zip --device-pool "Top Devices"`, **Entonces** el CLI sube ambos artefactos, crea una ejecución de tests y muestra el ARN del run con un enlace de estado.
2. **Dado** una subida en progreso, **Cuando** el usuario observa la terminal, **Entonces** el CLI muestra un indicador de progreso para cada subida.
3. **Dado** credenciales AWS inválidas, **Cuando** el usuario intenta cualquier operación, **Entonces** el CLI muestra un mensaje de error claro indicando el problema de autenticación y cómo solucionarlo.
4. **Dado** que se ha creado una ejecución de tests, **Cuando** la ejecución se completa, **Entonces** el CLI puede opcionalmente esperar y mostrar un resumen de resultados (conteo de éxitos/fallos por dispositivo).

---

### Historia de Usuario 2 - Monitorear Ejecuciones de Tests (Prioridad: P1)

Como ingeniero QA, quiero verificar el estado de ejecuciones de tests en curso y pasadas, para seguir el progreso e identificar fallos rápidamente.

**Por qué esta prioridad**: El monitoreo es inseparable de ejecutar tests. Los usuarios necesitan saber si sus tests pasaron o fallaron, haciendo esto igualmente crítico.

**Test Independiente**: Se puede probar listando ejecuciones de un proyecto y viendo detalles de una ejecución específica. Entrega valor al dar visibilidad rápida de resultados sin navegar la consola AWS.

**Escenarios de Aceptación**:

1. **Dado** un proyecto con ejecuciones existentes, **Cuando** el usuario ejecuta `dfh runs list --project my-project`, **Entonces** el CLI muestra una tabla de ejecuciones recientes con estado, cantidad de dispositivos y resumen de éxitos/fallos.
2. **Dado** un ARN de ejecución específico, **Cuando** el usuario ejecuta `dfh runs get <run-arn>`, **Entonces** el CLI muestra resultados detallados por dispositivo incluyendo resultados del suite de tests.
3. **Dado** una ejecución en progreso, **Cuando** el usuario ejecuta `dfh runs watch <run-arn>`, **Entonces** el CLI hace polling y muestra actualizaciones de estado en vivo hasta que la ejecución se complete.

---

### Historia de Usuario 3 - Gestionar Proyectos (Prioridad: P2)

Como desarrollador, quiero listar, crear y seleccionar proyectos de Device Farm, para organizar mis actividades de testing sin salir de la terminal.

**Por qué esta prioridad**: Los proyectos son el contenedor organizador de todas las actividades de Device Farm. Aunque la mayoría de usuarios ya tendrán proyectos creados, poder gestionarlos desde el CLI evita cambios de contexto.

**Test Independiente**: Se puede probar listando proyectos existentes y creando uno nuevo. Entrega valor al permitir descubrir y gestionar proyectos sin la consola AWS.

**Escenarios de Aceptación**:

1. **Dado** credenciales AWS válidas, **Cuando** el usuario ejecuta `dfh projects list`, **Entonces** el CLI muestra todos los proyectos de Device Farm con sus nombres y ARNs.
2. **Dado** que no existe un proyecto, **Cuando** el usuario ejecuta `dfh projects create --name "New Project"`, **Entonces** se crea un nuevo proyecto de Device Farm y se muestra su ARN.
3. **Dado** que existen múltiples proyectos, **Cuando** el usuario ejecuta `dfh projects set-default --name "My Project"`, **Entonces** los comandos subsiguientes usan este proyecto por defecto sin requerir `--project`.

---

### Historia de Usuario 4 - Gestionar Device Pools (Prioridad: P2)

Como ingeniero QA, quiero listar dispositivos disponibles y crear device pools personalizados, para apuntar a configuraciones de dispositivos específicas en mis tests.

**Por qué esta prioridad**: Los device pools determinan en qué dispositivos se ejecutan los tests. Aunque Device Farm provee pools curados, los equipos frecuentemente necesitan pools personalizados que coincidan con su base de usuarios.

**Test Independiente**: Se puede probar listando dispositivos disponibles y creando un device pool con filtros específicos. Entrega valor al permitir selección de dispositivos dirigida desde la terminal.

**Escenarios de Aceptación**:

1. **Dado** un proyecto válido, **Cuando** el usuario ejecuta `dfh devices list`, **Entonces** el CLI muestra dispositivos disponibles con nombre, SO, versión de SO y factor de forma.
2. **Dado** un proyecto válido, **Cuando** el usuario ejecuta `dfh devices list --os android --min-version 12`, **Entonces** solo se muestran los dispositivos que coinciden.
3. **Dado** un proyecto válido, **Cuando** el usuario ejecuta `dfh device-pools create --name "My Pool" --rules "os=android,version>=12"`, **Entonces** se crea un device pool con las reglas especificadas.
4. **Dado** un proyecto válido, **Cuando** el usuario ejecuta `dfh device-pools list`, **Entonces** el CLI muestra los device pools existentes con su cantidad de dispositivos.

---

### Historia de Usuario 5 - Descargar Artefactos de Tests (Prioridad: P2)

Como desarrollador, quiero descargar artefactos de tests (logs, capturas de pantalla, videos) de ejecuciones completadas, para depurar fallos localmente.

**Por qué esta prioridad**: Cuando los tests fallan, los artefactos son esenciales para la depuración. Sin acceso fácil a logs y capturas, los resultados de tests son solo parcialmente útiles.

**Test Independiente**: Se puede probar descargando artefactos de una ejecución completada. Entrega valor al dar acceso rápido a materiales de depuración.

**Escenarios de Aceptación**:

1. **Dado** una ejecución de tests completada, **Cuando** el usuario ejecuta `dfh artifacts download <run-arn> --output ./results`, **Entonces** todos los artefactos se descargan y organizan por dispositivo y suite de tests.
2. **Dado** una ejecución de tests completada, **Cuando** el usuario ejecuta `dfh artifacts list <run-arn>`, **Entonces** el CLI muestra los artefactos disponibles agrupados por tipo (logs, capturas, videos).
3. **Dado** un conjunto grande de artefactos, **Cuando** se descargan, **Entonces** el CLI muestra progreso y tamaño total de descarga.

---

### Historia de Usuario 6 - Configuración y Perfiles (Prioridad: P3)

Como desarrollador trabajando con múltiples cuentas AWS, quiero configurar dfh con diferentes perfiles y configuraciones por defecto, para cambiar de contexto rápidamente.

**Por qué esta prioridad**: La configuración es una funcionalidad de calidad de vida. El CLI debería funcionar con la cadena de credenciales estándar de AWS por defecto, haciendo que la configuración explícita sea opcional.

**Test Independiente**: Se puede probar configurando un perfil y región por defecto, luego verificando que los comandos usan esos valores. Entrega valor al reducir el uso repetitivo de flags.

**Escenarios de Aceptación**:

1. **Dado** que no hay configuración, **Cuando** el usuario ejecuta cualquier comando, **Entonces** el CLI usa la cadena de credenciales estándar de AWS (variables de entorno, ~/.aws/credentials, instance profile).
2. **Dado** que se necesita un perfil específico, **Cuando** el usuario ejecuta `dfh config set --profile staging --region us-west-2`, **Entonces** los comandos subsiguientes usan estos valores por defecto.
3. **Dado** un valor por defecto configurado, **Cuando** el usuario ejecuta un comando con `--profile production`, **Entonces** el flag sobreescribe el valor almacenado solo para esa invocación.

---

### Historia de Usuario 7 - Gestión de Uploads (Prioridad: P3)

Como desarrollador, quiero gestionar mis uploads (paquetes de app, paquetes de tests) por separado de las ejecuciones, para reutilizar uploads en múltiples ejecuciones.

**Por qué esta prioridad**: La reutilización de uploads ahorra tiempo y ancho de banda al ejecutar la misma app contra diferentes device pools o configuraciones de tests. Sin embargo, la mayoría de usuarios usarán el comando integrado de la Historia de Usuario 1.

**Test Independiente**: Se puede probar subiendo un artefacto y listando uploads existentes. Entrega valor al permitir reutilización y gestión de uploads.

**Escenarios de Aceptación**:

1. **Dado** un proyecto válido, **Cuando** el usuario ejecuta `dfh uploads create --project my-project --type android-app --file ./app.apk`, **Entonces** el archivo se sube y se muestra el ARN del upload.
2. **Dado** uploads existentes, **Cuando** el usuario ejecuta `dfh uploads list --project my-project`, **Entonces** se muestran los uploads con nombre, tipo, estado y fecha de creación.
3. **Dado** un ARN de upload existente, **Cuando** el usuario ejecuta `dfh run --app-arn <arn> --tests-arn <arn> --device-pool "Top Devices"`, **Entonces** la ejecución inicia usando los artefactos pre-subidos sin re-subirlos.

---

### Casos Borde

- ¿Qué pasa cuando el usuario especifica un nombre de proyecto que no existe? El CLI muestra un error sugiriendo el nombre de proyecto más cercano o listando los proyectos disponibles.
- ¿Qué pasa cuando una subida falla a mitad de transferencia? El CLI reintenta hasta 3 veces con backoff exponencial, luego muestra un error claro con la razón del fallo.
- ¿Qué pasa cuando se alcanzan los límites de rate del API de AWS? El CLI implementa reintentos estándar con backoff e informa al usuario si el límite persiste.
- ¿Qué pasa cuando un device pool no tiene dispositivos disponibles? El CLI advierte al usuario antes de iniciar la ejecución y sugiere alternativas.
- ¿Qué pasa cuando el usuario ejecuta comandos sin credenciales AWS configuradas? El CLI muestra un error útil explicando cómo configurar credenciales (variables de entorno, configuración AWS CLI, o `dfh config`).
- ¿Qué pasa cuando un artefacto descargado tiene un nombre con caracteres de path traversal (ej. `../../malicious.txt`)? El CLI sanitiza el nombre y lo escribe de forma segura dentro del directorio de salida, sin permitir escritura fuera de él.

## Requerimientos *(obligatorio)*

### Requerimientos Funcionales

- **FR-001**: El CLI DEBE autenticarse con AWS usando la cadena de credenciales estándar (variables de entorno, archivo de credenciales compartido, instance profile).
- **FR-002**: El CLI DEBE listar ejecuciones de tests con su estado y resumen de resultados.
- **FR-003**: El CLI DEBE soportar la subida de paquetes de aplicaciones Android (APK) e iOS (IPA) a Device Farm.
- **FR-004**: El CLI DEBE soportar la subida de paquetes de tests (ej. tests de instrumentación, XCTest, Appium) a Device Farm.
- **FR-005**: El CLI DEBE permitir crear ejecuciones de tests especificando una app, paquete de tests y device pool.
- **FR-006**: El CLI DEBE mostrar progreso de subida y descarga con indicadores.
- **FR-007**: El CLI DEBE listar, crear y gestionar proyectos de Device Farm.
- **FR-008**: El CLI DEBE listar dispositivos disponibles con capacidades de filtrado (SO, versión, factor de forma).
- **FR-009**: El CLI DEBE listar, crear y eliminar device pools.
- **FR-010**: El CLI DEBE mostrar resultados detallados de tests por dispositivo para una ejecución específica.
- **FR-011**: El CLI DEBE soportar un modo watch que haga polling de una ejecución hasta su completitud.
- **FR-012**: El CLI DEBE descargar artefactos de tests (logs, capturas de pantalla, videos) de ejecuciones completadas.
- **FR-013**: El CLI DEBE organizar los artefactos descargados por dispositivo y suite de tests.
- **FR-014**: El CLI DEBE soportar un archivo de configuración local para almacenar valores por defecto (perfil, región, proyecto por defecto).
- **FR-015**: El CLI DEBE permitir que flags de línea de comandos sobreescriban la configuración almacenada.
- **FR-016**: El CLI DEBE proveer mensajes de error claros y accionables para todos los escenarios de fallo.
- **FR-017**: El CLI DEBE soportar el flag `--output-format` para salida legible por máquinas (JSON) junto con salida en tabla legible por humanos.
- **FR-018**: El CLI DEBE implementar reintentos con backoff exponencial para errores transitorios del API de AWS.
- **FR-019**: El CLI DEBE soportar el flag `--help` en cada nivel de comando y subcomando.
- **FR-020**: El CLI DEBE crear archivos de configuración local con permisos restrictivos (solo lectura/escritura del usuario propietario).
- **FR-021**: El CLI DEBE sanitizar los nombres de artefactos descargados para prevenir path traversal (ej. nombres con `../` provenientes de la API).
- **FR-022**: El CLI DEBE usar streaming para subidas y descargas de archivos, sin cargar archivos completos en memoria.
- **FR-023**: El CLI DEBE descargar artefactos de forma concurrente cuando se descargan múltiples archivos de una ejecución.

### Entidades Clave

- **Proyecto**: Un proyecto de AWS Device Farm que agrupa uploads, device pools y ejecuciones de tests. Identificado por nombre o ARN.
- **Upload**: Un paquete de aplicación (APK/IPA) o paquete de tests subido a Device Farm. Tiene un tipo, estado y proyecto asociado.
- **Device Pool**: Una colección nombrada de reglas de selección de dispositivos que determinan en qué dispositivos reales se ejecuta un test. Puede ser curado (provisto por AWS) o personalizado.
- **Ejecución de Tests (Test Run)**: Una ejecución de tests contra un conjunto de dispositivos. Contiene resultados por dispositivo, estado y artefactos generados.
- **Artefacto**: Salida de una ejecución de tests incluyendo logs, capturas de pantalla y videos. Organizado por dispositivo y suite de tests.
- **Configuración**: Valores por defecto almacenados localmente incluyendo perfil AWS, región y proyecto por defecto. Persiste entre sesiones.

## Criterios de Éxito *(obligatorio)*

### Resultados Medibles

- **SC-001**: Un usuario puede ir de tener un APK y paquete de tests a una ejecución corriendo en Device Farm en menos de 2 minutos usando un solo comando.
- **SC-002**: Un usuario puede verificar el estado y resultados de una ejecución de tests en menos de 10 segundos.
- **SC-003**: Un usuario puede descargar todos los artefactos de una ejecución completada con un solo comando.
- **SC-004**: El CLI provee salida legible por humanos por defecto y salida legible por máquinas (JSON) para scripting e integración CI/CD.
- **SC-005**: Todos los mensajes de error incluyen guía accionable para su resolución, reduciendo la necesidad de consultar documentación externa.
- **SC-006**: Los usuarios recurrentes pueden ejecutar flujos de trabajo comunes sin especificar flags de proyecto o perfil, gracias a los valores por defecto almacenados.
- **SC-007**: El CLI maneja problemas intermitentes de red o API de forma transparente mediante reintentos automáticos sin intervención del usuario.
- **SC-008**: La subida y descarga de archivos grandes (>100MB) no consume más memoria que la necesaria para el buffer de streaming.
- **SC-009**: La descarga de múltiples artefactos se realiza de forma concurrente, reduciendo el tiempo total respecto a descarga secuencial.

## Supuestos

- Los usuarios tienen el AWS CLI instalado o credenciales AWS configuradas a través de mecanismos estándar (variables de entorno o `~/.aws/credentials`).
- La herramienta apunta a testing de dispositivos móviles (no testing de navegadores via Device Farm Desktop Browser Testing, salvo que se especifique después).
- El archivo de configuración se almacenará en una ubicación apropiada para la plataforma (ej. `~/.config/dfh/` en Linux/macOS).
- El formato de salida por defecto es una tabla legible por humanos; JSON está disponible via flag.
- El CLI sigue convenciones estándar de CLI (código de salida 0 para éxito, no-cero para errores, stderr para errores, stdout para salida).
