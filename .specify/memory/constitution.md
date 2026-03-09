<!--
  Sync Impact Report
  ===================
  Version change: 1.2.0 → 1.3.0
  Modified principles:
    - VII. Seguridad: expandido con permisos de archivos, cargo audit,
      path traversal, sanitización de logs
  Added principles:
    - VIII. Performance Consciente (streaming, concurrencia, paginación,
      no optimizar sin evidencia)
  Templates impact:
    - .specify/templates/plan-template.md ✅ compatible
    - .specify/templates/spec-template.md ✅ compatible
    - .specify/templates/tasks-template.md ✅ compatible
  Follow-up TODOs: ninguno
-->

# dfh Constitution

## Precedencia de Principios

**YAGNI (Principio I) tiene prioridad sobre todos los demás.**
Cuando dos principios entren en conflicto, la solución más simple
gana. SOLID, DRY y demás patrones solo se aplican cuando un problema
concreto los justifica, no de forma preventiva. La complejidad
adicional DEBE justificarse en el Complexity Tracking del plan.

## Principios Fundamentales

### I. Simplicidad y YAGNI

Cada decisión de diseño DEBE favorecer la solución más simple que
resuelva el problema actual. No se implementan abstracciones, features
ni configurabilidad para necesidades futuras hipotéticas.

- Comenzar con la implementación más directa posible.
- Agregar complejidad solo cuando un requerimiento concreto lo justifique.
- Tres líneas similares son preferibles a una abstracción prematura.
- Toda complejidad agregada DEBE estar justificada en el Complexity
  Tracking del plan si excede lo esperado.

### II. Clean Code y Legibilidad

El código DEBE ser su propia documentación. Nombres descriptivos,
funciones cortas con una sola responsabilidad y estructura predecible.

- Los nombres de variables, funciones y tipos DEBEN revelar intención.
- Las funciones DEBEN hacer una sola cosa y hacerla bien.
- Extraer funciones cuando la anidación supera 3 niveles.
- Los comentarios solo se usan cuando el "por qué" no es evidente
  desde el código. No comentar el "qué".
- Código muerto, comentado o sin usar DEBE eliminarse.

### III. SOLID

Los principios SOLID aplican proporcionalmente a la escala del proyecto.
No se fuerzan en código trivial, pero DEBEN respetarse cuando la
complejidad lo amerita. Subordinado a YAGNI: no introducir
abstracciones (traits, inyección) hasta que exista una necesidad
concreta (ej. testabilidad, segundo consumidor, variante real).

- **Single Responsibility**: Cada módulo/struct tiene una razón de
  cambio. Un archivo de comando no gestiona configuración.
- **Open/Closed**: Diseñar para extensión (nuevos comandos, formatos
  de salida) sin modificar código existente.
- **Liskov Substitution**: Las implementaciones de traits DEBEN ser
  intercambiables sin alterar el comportamiento esperado.
- **Interface Segregation**: Los traits DEBEN ser específicos y
  pequeños. No forzar implementaciones de métodos innecesarios.
- **Dependency Inversion**: Los módulos de alto nivel (comandos)
  dependen de abstracciones (traits), no de implementaciones concretas
  (clientes AWS directos).

### IV. DRY (Don't Repeat Yourself)

Cada pieza de conocimiento DEBE tener una representación única y
autoritativa dentro del sistema.

- La lógica duplicada DEBE extraerse cuando aparece por tercera vez
  (regla de tres).
- La configuración y constantes DEBEN vivir en un solo lugar.
- Los tipos compartidos DEBEN definirse una vez y reutilizarse.
- DRY aplica a lógica y conocimiento, NO a código superficialmente
  similar que evoluciona independientemente.

### V. Test-Driven Development (NON-NEGOTIABLE)

El desarrollo sigue estrictamente el ciclo TDD: Red → Green → Refactor.
No se escribe código de producción sin un test que falle primero.

- **Red**: Escribir un test que falle y que describa el comportamiento
  esperado.
- **Green**: Escribir el código mínimo necesario para que el test pase.
- **Refactor**: Limpiar el código manteniendo todos los tests en verde.
- Este ciclo es obligatorio para toda lógica nueva.
- **Exclusiones**: Boilerplate declarativo sin lógica (definiciones de
  structs de clap, re-exports en mod.rs, main.rs) no requiere TDD.
  Si tiene lógica condicional o transformación, sí lo requiere.
- Los tests DEBEN verificar comportamiento, no implementación.
- Los tests DEBEN ser independientes entre sí y reproducibles.
- Usar mocks solo en los límites del sistema (APIs externas, I/O).
- La estrategia sigue la pirámide: muchos tests unitarios, tests de
  integración selectivos, tests end-to-end mínimos.
- Los tests DEBEN ejecutarse rápido (< 10 segundos para el suite
  unitario completo).

### VI. Manejo de Errores

Los errores DEBEN ser explícitos, tipados y accionables.
Nunca silenciar errores ni usar mensajes genéricos.

- Usar tipos de error estructurados (enums con variantes específicas)
  en módulos internos.
- Propagar errores con contexto descriptivo en la capa de aplicación.
- Los mensajes de error al usuario DEBEN incluir qué falló, por qué
  y cómo resolverlo.
- No usar `unwrap()` ni `expect()` en código de producción salvo en
  invariantes demostradas.
- Distinguir errores recuperables (reintentar, fallback) de fatales
  (salir con código de error apropiado).

### VII. Seguridad por Defecto

Las credenciales y datos sensibles NUNCA se hardcodean, loguean ni
exponen en salida estándar. La seguridad no es un feature opcional,
es una propiedad del sistema.

- Usar la cadena de credenciales estándar del SDK; nunca aceptar
  credenciales como argumentos CLI.
- No almacenar secretos en archivos de configuración.
- Validar y sanitizar todos los inputs en los límites del sistema
  (argumentos CLI, respuestas de API, nombres de archivo).
- Las URLs pre-firmadas y tokens temporales DEBEN tratarse como
  sensibles.
- Los archivos de configuración local DEBEN crearse con permisos
  restrictivos (solo lectura/escritura del usuario).
- No incluir información sensible en mensajes de error ni en logs.
- Las dependencias DEBEN mantenerse actualizadas; auditar
  periódicamente con `cargo audit`.
- Los paths recibidos como input DEBEN validarse para prevenir
  path traversal (ej. `../../etc/passwd` en nombres de artefactos).

### VIII. Performance Consciente

El CLI DEBE ser rápido y eficiente en el uso de recursos. La
performance se mide, no se asume. Subordinado a YAGNI: no optimizar
sin evidencia de un problema real.

- El tiempo de arranque del CLI DEBE ser imperceptible (< 200ms
  antes de la primera llamada de red).
- Las operaciones de I/O (uploads, downloads) DEBEN usar streaming;
  no cargar archivos completos en memoria.
- Las llamadas a la API de AWS DEBEN ejecutarse de forma concurrente
  cuando sean independientes (ej. descargar artefactos en paralelo).
- Las listas largas DEBEN paginarse; no traer todos los resultados
  si el usuario solo necesita los primeros.
- No optimizar prematuramente: primero medir con datos reales,
  luego optimizar el cuello de botella demostrado.
- Los reintentos con backoff exponencial DEBEN tener un límite
  máximo para no bloquear al usuario indefinidamente.
- La memoria DEBE mantenerse proporcional al tamaño de la operación,
  no al volumen total de datos (ej. no acumular todos los artefactos
  en memoria antes de escribirlos a disco).

## Estándares de Código

- Formateo automático con `rustfmt` (configuración estándar).
- Linting con `clippy` en modo pedantic; warnings tratados como errores
  en CI.
- Documentación en español para archivos de especificación y docs.
- Código fuente, comentarios en código y mensajes de commit en inglés.
- Los nombres de archivos usan snake_case.
- Los commits siguen Conventional Commits (`feat:`, `fix:`, `docs:`,
  `refactor:`, `test:`, `chore:`).

## Flujo de Desarrollo

- Cada feature tiene su branch derivada de `main`.
- Los cambios se dividen en commits atómicos y coherentes.
- Antes de merge: todos los tests pasan, clippy limpio, rustfmt
  aplicado.
- El ciclo TDD DEBE respetarse: test que falla → implementación
  mínima → refactor. Los tres pasos en ese orden.
- Refactoring se hace en commits separados de cambios funcionales.

## Governance

Esta constitución rige todas las decisiones de desarrollo del proyecto
dfh. Todo código nuevo y refactoring DEBE cumplir estos principios.

- Enmiendas requieren documentación explícita del cambio, justificación
  y actualización de versión.
- Las violaciones DEBEN justificarse en la tabla de Complexity Tracking
  del plan de implementación.
- El versionado de la constitución sigue semver: MAJOR para cambios
  incompatibles en principios, MINOR para adiciones, PATCH para
  clarificaciones.

**Version**: 1.3.0 | **Ratified**: 2026-03-09 | **Last Amended**: 2026-03-09
