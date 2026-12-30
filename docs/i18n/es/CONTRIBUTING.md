# Contribuir a StrayMark

¡Gracias por tu interés en contribuir a StrayMark! Este documento proporciona guías e información para contribuidores.

**Idiomas**: [English](../../../CONTRIBUTING.md) | Español | [简体中文](../zh-CN/CONTRIBUTING.md)

## Tabla de Contenidos

- [Código de Conducta](#código-de-conducta)
- [Acuerdo de Licencia de Contribuidor (CLA)](#acuerdo-de-licencia-de-contribuidor-cla)
- [¿Cómo Puedo Contribuir?](#cómo-puedo-contribuir)
- [Configuración de Desarrollo](#configuración-de-desarrollo)
- [Proceso de Pull Request](#proceso-de-pull-request)
- [Guías de Estilo](#guías-de-estilo)
- [Estándares de Documentación](#estándares-de-documentación)

---

## Código de Conducta

Este proyecto se rige por nuestro [Código de Conducta del Pacto del Contribuidor](../../../CODE_OF_CONDUCT.md) ([Español](CODE_OF_CONDUCT.md)). Al participar, se espera que cumplas con este código.

En resumen: sé respetuoso, inclusivo y constructivo en todas las interacciones. El acoso, la discriminación y el trolling no son tolerados. Por favor lee el [Código de Conducta completo](CODE_OF_CONDUCT.md) antes de contribuir.

---

## Acuerdo de Licencia de Contribuidor (CLA)

Este proyecto requiere que todos los contribuidores firmen un **Acuerdo de Licencia de Contribuidor (CLA)** antes de que sus pull requests puedan ser fusionados. Usamos [CLA Assistant](https://cla-assistant.io/) para gestionar este proceso.

### Cómo funciona

1. Cuando abras tu primer pull request, CLA Assistant publicará automáticamente un comentario pidiéndote que firmes el CLA.
2. Haz clic en el enlace del comentario para revisar y firmar el acuerdo.
3. El CLA solo necesita firmarse una vez — cubre todas las contribuciones futuras a este proyecto.
4. Una vez firmado, CLA Assistant actualizará el estado del check del PR y tu contribución podrá proceder a revisión.

Si tienes preguntas sobre el CLA, por favor abre una [Discusión](https://github.com/StrangeDaysTech/straymark/discussions).

---

## ¿Cómo Puedo Contribuir?

### Reportar Bugs

Antes de crear un reporte de bug, por favor revisa los issues existentes para evitar duplicados.

**Al reportar un bug, incluye:**

- Un título claro y descriptivo
- Pasos para reproducir el comportamiento
- Comportamiento esperado
- Comportamiento real
- Capturas de pantalla (si aplica)
- Detalles del entorno (SO, plataforma de IA, etc.)

### Sugerir Características

¡Las sugerencias de características son bienvenidas! Por favor incluye:

- Una descripción clara de la característica
- El problema que resuelve
- Posibles enfoques de implementación
- Alternativas que hayas considerado

### Mejorar Documentación

Las mejoras de documentación son muy valoradas:

- Corregir erratas o redacción poco clara
- Agregar ejemplos
- Mejorar explicaciones
- Traducir a otros idiomas

### Enviar Código

Las contribuciones de código deben:

- Corregir un bug o implementar una característica
- Incluir pruebas apropiadas (si aplica)
- Seguir las guías de estilo del proyecto
- Actualizar documentación según sea necesario

---

## Configuración de Desarrollo

### Prerrequisitos

- **Git**
- **Un editor de texto** (VS Code recomendado)
- **Rust toolchain** (para desarrollo del CLI — instalar vía [rustup.rs](https://rustup.rs/))
- **Node.js 20+** (opcional, para markdownlint)

### Pasos de Configuración

1. **Fork del repositorio**

   Haz clic en "Fork" en la [página del repositorio de GitHub](https://github.com/StrangeDaysTech/straymark).

2. **Clonar tu fork**
   ```bash
   git clone https://github.com/tu-usuario/straymark.git
   cd straymark
   ```

3. **Instalar el hook de pre-commit**
   ```bash
   printf '#!/bin/sh\nstraymark validate --staged\n' > .git/hooks/pre-commit
   chmod +x .git/hooks/pre-commit
   ```

4. **Conectar el merge driver de follow-ups**
   ```bash
   straymark followups install-merge-driver
   ```

   Este repo tiene commiteada una línea de `.gitattributes` que asocia
   `.straymark/follow-ups-backlog.md` a un merge driver estructural, porque sin él
   el registro es un conflicto garantizado entre PRs paralelos, cuya resolución
   "obvia" revierte cierres en silencio ([#391](https://github.com/StrangeDaysTech/straymark/issues/391)).

   La otra mitad de la conexión vive en `.git/config`, que nunca se
   commitea — así que **debes ejecutar esto una vez por clon**. Si lo omites, git
   fusiona el registro como texto plano y los conflictos vuelven.

5. **Instalar herramientas de desarrollo (opcional)**
   ```bash
   # Linting de Markdown
   npm install -g markdownlint-cli
   ```

6. **Crear una rama**
   ```bash
   git checkout -b feat/nombre-de-tu-caracteristica
   # o
   git checkout -b fix/tu-correccion-de-bug
   ```

7. **Hacer tus cambios y validar**
   ```bash
   straymark validate
   ```

---

## Proceso de Pull Request

### Antes de Enviar

- [ ] Ejecutar `straymark validate` exitosamente
- [ ] Si cambiaste código Rust, ejecutar `cargo test` en la raíz del repositorio. El CI compila el código pero no ejecuta los tests
- [ ] Actualizar documentación si es necesario
- [ ] Agregarte a CONTRIBUTORS.md (si aplica)
- [ ] Escribir una descripción clara del PR

### Formato de Título del PR

Usa formato de commit convencional:

```
tipo(alcance): descripción

Ejemplos:
feat(templates): agregar plantilla para revisiones de seguridad
fix(validation): corregir regex para nomenclatura de archivos
docs(readme): clarificar pasos de instalación
chore(ci): actualizar flujo de trabajo de GitHub Actions
```

**Tipos:**
- `feat` - Nueva característica
- `fix` - Corrección de bug
- `docs` - Cambios de documentación
- `chore` - Tareas de mantenimiento
- `refactor` - Refactorización de código
- `test` - Adiciones o correcciones de pruebas

### Plantilla de Descripción del PR

```markdown
## Resumen
Breve descripción de los cambios

## Motivación
¿Por qué se necesita este cambio?

## Cambios
- Cambio 1
- Cambio 2

## Pruebas
¿Cómo se probaron estos cambios?

## Lista de Verificación
- [ ] `straymark validate` pasa sin errores
- [ ] Documentación actualizada
- [ ] Sin información sensible incluida
```

### Proceso de Revisión

1. Un mantenedor revisará tu PR
2. Atiende cualquier cambio solicitado
3. Una vez aprobado, un mantenedor hará merge

---

## Guías de Estilo

### Markdown

- Usa encabezados estilo ATX (`#`, `##`, etc.)
- Usa bloques de código cercados con identificadores de lenguaje
- Usa tablas para datos estructurados
- Mantén líneas bajo 120 caracteres cuando sea práctico
- Usa líneas en blanco para separar secciones

### Front-matter YAML

```yaml
---
id: TYPE-YYYY-MM-DD-NNN
title: Título claro y descriptivo
status: draft | accepted | deprecated
created: YYYY-MM-DD
# Campos adicionales según sea necesario
---
```

### Nomenclatura de Archivos

Documentos StrayMark:
```
[TIPO]-[YYYY-MM-DD]-[NNN]-[descripción].md
```

- Usa minúsculas para la descripción
- Usa guiones para separar palabras
- Mantén las descripciones concisas pero claras

### Código en Scripts

- Usa nombres de variables claros
- Agrega comentarios para lógica compleja
- Sigue las mejores prácticas de shell/PowerShell

---

## Estándares de Documentación

### Agregar un Nuevo Tipo de Documento

Si estás proponiendo un nuevo tipo de documento:

1. **Crear la plantilla**
   - Agregar `TEMPLATE-NUEVOTIPO.md` a `dist/.straymark/templates/`
   - Seguir patrones de plantillas existentes

2. **Actualizar docs de gobernanza**
   - `dist/.straymark/00-governance/DOCUMENTATION-POLICY.md`
   - `dist/.straymark/00-governance/AGENT-RULES.md`
   - `dist/.straymark/QUICK-REFERENCE.md`

3. **Actualizar configs de agente**
   - `dist/dist-templates/directives/` (plantillas de distribución)

4. **Actualizar validación**
   - Agregar el tipo a `core/src/document.rs`
   - Agregar sus reglas a `cli/src/validation.rs`
   - `dist/.github/workflows/docs-validation.yml`

5. **Documentar el cambio**
   - Crear un ADR explicando el nuevo tipo
   - Actualizar el README si es necesario

### Escribir Plantillas

Las plantillas deben incluir:

- Front-matter YAML completo con todos los campos
- Encabezados de sección claros
- Texto placeholder explicando qué va en cada sección
- Ejemplos donde sea útil

### Escribir Documentos de Gobernanza

- Sé claro y sin ambigüedades
- Usa tablas para información de referencia
- Incluye ejemplos
- Mantén las reglas accionables

---

## Desarrollo del CLI

El código Rust es un workspace de Cargo con cuatro crates. Ejecuta los comandos desde la raíz del repositorio.

| Carpeta | Crate | Qué es |
|---|---|---|
| `core/` | `straymark-core` | Modelo de documentos y grafo de conocimiento, compartidos por los demás |
| `cli/` | `straymark-cli` | El comando `straymark` |
| `experiment-loom/` | `straymark-loom` | Loom, la vista web (experimental) |
| `experiment-baton/` | `straymark-baton` | Baton, el asesor de routing (experimental) |

### Compilar

```bash
cargo build
```

### Ejecutar Tests

```bash
cargo test --workspace        # todo
cargo test -p straymark-cli   # solo el CLI
```

### Build de Release

```bash
cargo build --release
```

El binario de release está optimizado con LTO y sin símbolos (stripped) para un tamaño mínimo.

### Arquitectura

```
cli/src/
├── main.rs              # Punto de entrada y definición de los comandos
├── commands/            # Un archivo o carpeta por comando
├── validation.rs        # Reglas de `straymark validate`
├── compliance.rs        # Comprobaciones de `straymark compliance`
├── followups.rs         # Registro de follow-ups
├── analysis_engine.rs   # Complejidad del código
├── metrics_engine.rs    # Métricas de gobernanza
├── audit_engine.rs      # Reportes de auditoría
├── config.rs            # Checksums de los archivos instalados
├── download.rs          # API de GitHub Releases
├── inject.rs            # Reglas dentro de CLAUDE.md, AGENTS.md y otros
├── manifest.rs          # dist-manifest.yml
├── self_update.rs       # Actualización del CLI
└── tui/                 # `straymark explore`
```

### Skills

Los skills de `dist/.claude/skills/` son la fuente. Después de editar uno:

1. Regenera las versiones de Codex y Antigravity: `cd cli && cargo run --bin gen_minimal_skills --features dev-tools`. El CI comprueba que coincidan.
2. Copia el archivo sin cambios a `dist/.qoder/skills/` y `dist/.qwen/skills/`.

> **Nota**: Cada componente tiene su propia versión y sus propios tags (`fw-*`, `cli-*`, `loom-*`, `baton-*`). Ver [Referencia CLI](adopters/CLI-REFERENCE.md#versionado) para detalles.

---

## ¿Preguntas?

Si tienes preguntas sobre contribuir:

1. Revisa [Issues](https://github.com/StrangeDaysTech/straymark/issues) existentes
2. Revisa [Discussions](https://github.com/StrangeDaysTech/straymark/discussions)
3. Abre una nueva Discussion para preguntas generales
4. Abre un Issue para bugs o características específicas

### ¿Adoptas StrayMark?

Si usas StrayMark en un proyecto real y quieres enviar telemetría y hallazgos upstream:

1. **Anúncialo** en la [categoría de discusión Adopters](https://github.com/StrangeDaysTech/straymark/discussions/new?category=adopters) — esto registra tu adopción y lo que te comprometes a compartir.
2. **Reporta los hallazgos** como Issues con la plantilla *Adopter feedback / upstream finding*, enlazados a tu discusión de adopción.
3. Consulta la [guía de Feedback de Adoptantes](adopters/ADOPTER-FEEDBACK.md) para el flujo completo y el [registro de adoptantes](../../../ADOPTERS.md).

---

## Reconocimiento

Los contribuidores son reconocidos en:

- Gráfico de contribuidores de GitHub
- Notas de release para contribuciones significativas
- CONTRIBUTORS.md (para contribuidores recurrentes)

¡Gracias por ayudar a mejorar StrayMark!

---

*StrayMark — Porque cada cambio cuenta una historia.*

[Strange Days Tech](https://strangedays.tech)
