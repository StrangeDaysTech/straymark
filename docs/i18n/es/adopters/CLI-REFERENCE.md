# StrayMark - Referencia CLI

**Referencia completa de la herramienta de línea de comandos `straymark`.**


---

## Tabla de Contenidos

1. [Instalación](#instalación)
2. [Versionado](#versionado)
3. [Comandos](#comandos) — init, update, remove, status, repair, install-skills, validate, approve, new, charter, followups, compliance, metrics, analyze, audit, explore, about, architecture, loom
4. [Skills](#skills)
5. [Variables de Entorno](#variables-de-entorno)
6. [Códigos de Salida](#códigos-de-salida)

---

## Instalación

Instala el CLI de StrayMark usando uno de los métodos a continuación. Para instrucciones completas de configuración, consulta el [README](https://github.com/StrangeDaysTech/straymark/blob/main/docs/i18n/es/README.md#inicio-rápido).

**Instalación rápida (binario precompilado):**

```bash
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/StrangeDaysTech/straymark/main/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/StrangeDaysTech/straymark/main/install.ps1 | iex
```

**Desde el código fuente:**

```bash
cargo install straymark-cli
```

---

## Versionado

StrayMark usa **tags de versión independientes** para cada componente:

| Componente | Prefijo de tag | Ejemplo | Qué incluye |
|------------|---------------|---------|-------------|
| Framework | `fw-` | `fw-4.45.1` | Plantillas (12 tipos + 4 para China), docs de gobernanza, directivas, plantilla y schema de Charter |
| CLI | `cli-` | `cli-3.50.0` | El binario `straymark` |
| Loom (EXPERIMENTAL) | `loom-` | `loom-0.7.2` | El servidor de visualización `straymark-loom`, descargado bajo demanda por `straymark loom serve` |

Framework y CLI se publican de forma independiente. Una actualización del framework no requiere actualización del CLI, y viceversa.

**Verificar versiones instaladas:**

```bash
straymark about    # Muestra versión CLI + versión framework (si está instalado)
straymark status   # Muestra estado completo de la instalación incluyendo versiones
```

---

## Comandos

### `straymark init [path] [--hooks] [--merge-driver | --no-merge-driver]`

Inicializa StrayMark en un directorio de proyecto.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `path` | `.` (directorio actual) | Directorio del proyecto destino |
| `--hooks` *(cli-3.7.0+)* | off | Tras `init`, instala el hook pre-PR del framework (`.straymark/hooks/pre-pr.sh`) como `.git/hooks/pre-push`. Ejecuta `straymark charter drift` automáticamente antes de cada push. Opt-in por principio #6 (disciplina cognitiva > productividad cruda). Se rehúsa a sobrescribir un hook `pre-push` ya existente. Fuera de un repositorio git avisa y no instala nada. |
| `--merge-driver` *(cli-3.44.0+)* | pregunta | Conecta el [merge driver de follow-ups](#straymark-followups-merge-driver-base-ours-theirs-cli-3410) sin preguntar. Sin este flag, una terminal interactiva pregunta y cualquier otra ejecución lo omite. |
| `--no-merge-driver` *(cli-3.44.0+)* | off | Nunca pregunta por el merge driver. Para instalaciones con scripts. |

**Qué hace:**

1. Descarga el último release del framework (`fw-*`) desde GitHub
2. Crea la estructura de directorios `.straymark/`
3. Crea `STRAYMARK.md` con las reglas de gobernanza
4. Configura los archivos de directivas de los agentes de IA (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`, `.cursorrules`, etc.)
5. Copia los skills de los agentes y el workflow de CI (`.github/workflows/docs-validation.yml`)
6. *(`--hooks`)* instala el hook pre-PR

**Ejemplo:**

```bash
$ straymark init .
Initializing StrayMark in /home/user/my-project
→ Fetching latest release...
  Found version: fw-4.45.1
→ Downloading...
→ Extracting files...
→ Configuring AI agent directives...
✓ Configured AGENTS.md
✓ Configured CLAUDE.md
...

✓ StrayMark initialized successfully!

  Next steps:
    1. Review .straymark/config.yml for language settings
    2. Check STRAYMARK.md for governance rules
    3. Run straymark validate to validate your setup
    4. Commit: git add .straymark/ STRAYMARK.md && git commit -m "chore: adopt StrayMark"
```

Ese último comando no incluye los archivos de los agentes. Añade también `AGENTS.md`, `CLAUDE.md` y las carpetas de skills si tu equipo los comparte.

---

### `straymark update [--method <auto|github|cargo>]`

Actualiza **ambos**, framework y CLI, a sus últimas versiones. Equivale a ejecutar `update-framework` seguido de `update-cli`.

Si `.straymark/` no existe en el directorio actual, la actualización del framework se omite con una advertencia.

`--method` se aplica a la parte del CLI, igual que en `update-cli`.

**Código de salida:** `0` aunque falle una de las dos actualizaciones; el fallo se imprime como advertencia. En un script, ejecuta `update-framework` y `update-cli` por separado y comprueba cada uno.

---

### `straymark update-framework`

Actualiza solo los archivos del framework. Busca el último release `fw-*` en GitHub.

**Archivos que editaste.** Por cada archivo del framework en `.straymark/` o `STRAYMARK.md` que hayas cambiado desde la instalación, el comando pregunta qué hacer:

| Opción | Resultado |
|---|---|
| Keep my version *(default)* | Tu archivo se queda. El reporte final lo lista |
| Use new version | El archivo del release reemplaza al tuyo |
| Backup mine + use new | El tuyo se guarda como `*.md.bak` y se instala el archivo del release |

La pregunta necesita una terminal interactiva. En CI, el comando se detiene con un error en el primer archivo editado.

**Por lo que no pregunta:** los skills de los agentes y `.github/workflows/docs-validation.yml` se reemplazan sin preguntar. Guarda tus propios skills con un nombre que no empiece por `straymark-`.

**Archivos de los agentes** (`CLAUDE.md`, `AGENTS.md`…). El bloque entre los marcadores de StrayMark siempre se renueva. Desde cli-3.51.0 también se renuevan las reglas que lo rodean, siempre que nadie las haya editado. Si editaste un archivo, todo lo que está fuera del bloque se queda como lo dejaste.

> **¿Vienes de un CLI anterior?** Ejecuta `straymark update-cli` antes de `straymark update-framework`. `straymark update` lo hace en el orden contrario, así que el CLI antiguo dejaría esas reglas como estaban.

**Ejemplo:**

```bash
$ straymark update-framework
→ Current version: fw-4.45.1
→ Checking for updates...
  Latest version: fw-4.45.1
✓ Framework is already at the latest version (fw-4.45.1)
```

---

### `straymark update-cli`

Auto-actualiza el binario `straymark`. Detecta automáticamente el método de instalación y usa el mecanismo de actualización apropiado:

- **Binario precompilado** (instalado vía `install.sh` / `install.ps1`): Descarga el último binario de GitHub Releases
- **Cargo** (instalado vía `cargo install`): Pide confirmación y ejecuta `cargo install --force straymark-cli`

Usa `--method` para forzar el método: `--method=github` o `--method=cargo`.

---

### `straymark remove [--full]`

Elimina StrayMark del proyecto actual.

**Flags:**

| Flag | Descripción |
|------|-------------|
| `--full` | Elimina también los documentos de `.straymark/`. Pide confirmación dos veces, así que necesita una terminal interactiva. |

**Sin `--full`** *(comportamiento desde cli-3.51.0)*, elimina solo lo que instala StrayMark: los archivos del framework, los skills, `docs-validation.yml` y los archivos de los agentes (`CLAUDE.md`, `AGENTS.md`…). Conserva todo lo demás y lo lista: tus documentos, Charters, auditorías, follow-ups y cualquier skill propio.

- **Los archivos del framework que editaste también se eliminan.** Haz commit o cópialos antes si quieres conservar los cambios.
- **Un archivo de agente con texto tuyo se queda.** Solo se quita el bloque entre los marcadores de StrayMark. Si el resto todavía menciona StrayMark, el comando nombra el archivo: borra las reglas que ya no quieras, porque tus agentes de IA las siguen leyendo.

> **Antes de cli-3.51.0**, `remove` borraba algunas carpetas enteras. Con ellas se iban tus propios skills, las excepciones de gobernanza y las guías que hubieras añadido a `03-implementation/` ([issue #454](https://github.com/StrangeDaysTech/straymark/issues/454)). Actualiza el CLI antes de ejecutarlo.

**Ejemplo:**

```bash
$ straymark remove
Removing StrayMark...
→ Cleaning AI agent directives...
✓ Deleted AGENTS.md
✓ Cleaned CLAUDE.md
...
→ Removing framework files...

✓ StrayMark removed successfully.

  Note: kept files that StrayMark did not install:
    - .straymark/07-ai-audit/ (1)
    - .straymark/audits/ (1)
    - .straymark/charters/ (2)

  Note: these files have text of your own and still mention StrayMark.
  Your AI agents keep reading them. Delete the rules you no longer want:
    - CLAUDE.md

  Use straymark remove --full to delete the documents in .straymark/ as well.
```

---

### `straymark status [path]`

Muestra el estado de la instalación y estadísticas de documentación.

**Argumentos:**

| Argumento | Default | Descripción |
|-----------|-------------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto destino |

**La salida incluye:**

- Ruta del proyecto
- Versión del framework
- Versión del CLI
- Idioma configurado
- Integridad de la estructura de directorios
- Estadísticas de documentos: conteo de cada uno de los 12 tipos core. Los 4 tipos de China no se cuentan
- Charters y follow-ups: un resumen breve, o cómo empezar si no hay ninguno

**Ejemplo:**

```
$ straymark status

  StrayMark Status

  Project
  ┌───────────┬───────────────────────┐
  │ Path      │ /home/user/my-project │
  │ Framework │ fw-4.45.1             │
  │ CLI       │ cli-3.50.0            │
  │ Language  │ en                    │
  └───────────┴───────────────────────┘

  Structure
  ✓ All 17 items present

  Directory / File             │ Status
  ─────────────────────────────┼───────
  00-governance/               │ ✓ OK
  ...

  Documentation

  Type                             │ Count
  ─────────────────────────────────┼──────
  ADR   Architecture Decisions     │     7
  AILOG AI Action Logs             │    12
  ...
  TOTAL                            │    30

  Charters
  · No Charters yet — run `straymark charter new` to declare one (see STRAYMARK.md §15).

  Follow-ups
  · No follow-ups registry yet — adopt the pattern at ~20+ AILOGs (see STRAYMARK.md §16).
```

#### `straymark status --where [path] [--out <dir>]` *(cli-3.25.0+, EXPERIMENTAL)*

El acompañante textual del **"estás aquí"** de la vista del Plan de Arquitectura de Loom (la mitad en terminal del dashboard). Carga `architecture/model.yml` y proyecta el estado de cada componente a partir de tus señales de gobernanza en vivo, de modo que puedas responder *"¿dónde estamos?"* sin abrir un navegador.

> ⚠️ **EXPERIMENTAL (Loom v0).** Requiere un `architecture/model.yml` (ver `straymark architecture generate`). La forma de la salida puede cambiar sin ciclo de deprecación.

| Flag | Default | Descripción |
|---|---|---|
| `--where` | off | Cambia `status` a la vista de proyección de arquitectura |
| `--out <dir>` | `.straymark/architecture` | Directorio que contiene `model.yml` (apúntalo a otro sitio para proyectar un modelo mantenido fuera de `.straymark/`) |

Cada componente se etiqueta con uno o más estados, derivados puramente de la gobernanza (sin nuevo frontmatter):

- **`active`** — un Charter `in-progress` declara archivos que coinciden con el componente (← *estás aquí*);
- **`in-progress`** — dentro de un componente activo, archivos declarados ya tocados (declarados ∩ modificados-en-git);
- **`implemented`** — un Charter cerrado (y sus AILOGs) tocó el componente;
- **`has-debt`** — un `TDE` abierto se relaciona con el componente;
- **`uncharted`** — archivos en disco que ningún Charter o documento referencia.

La vista termina con un **resumen "Where are we"**: el Charter activo, el progreso declarados-vs-modificados, los AILOGs recientes y la deuda abierta. Los flags `active`/`implemented` se alinean con `straymark charter list --status in-progress`/`--status closed` + `charter drift` por construcción (una sola proyección compartida).

```
$ straymark status --where

  Where are we

  Tooling (Rust workspace)
    ▸ straymark-cli   [active] [in-progress]  ← you are here
    · straymark-core  [implemented]

  Visualization
    · Loom            [has-debt]

  Summary
    Active Charter: A1.4 — status --where
    Progress: 1/2 declared files touched (50%)
    Debt: 1 component with open debt, 0 uncharted
```

---

### `straymark repair [path]`

Repara una instalación de StrayMark rota restaurando los directorios y archivos del framework que falten.

**Argumentos:**

| Argumento | Default | Descripción |
|-----------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |

**Qué hace:**

1. Crea los directorios que falten
2. Si faltan archivos del framework, descarga el **último** release del framework y los restaura. Desde cli-3.51.0 también detecta un único archivo faltante; antes, un archivo solo se restauraba si faltaba toda su carpeta
3. Restaura cada archivo de agente que falte (`CLAUDE.md`, `AGENTS.md`…). Desde cli-3.51.0 también reescribe el bloque de StrayMark cuando sus marcadores están dañados, y conserva el resto del archivo
4. Actualiza los checksums guardados solo para los archivos restaurados, así que `update-framework` sigue preguntando por los archivos que editaste *(cli-3.51.0+)*

No toca tus documentos ni los archivos del framework que existen. Para deshacer tus ediciones en un archivo del framework, bórralo y ejecuta `repair`.

Si tu proyecto usa una versión anterior del framework, los archivos restaurados son más nuevos que el resto. Ejecuta `update-framework` para llevar todo a la misma versión.

**Ejemplo:**

```bash
$ straymark repair
Repairing StrayMark in /home/user/my-project
  → Found 1 issue(s) to repair
→ Downloading framework to restore missing files...
  Using version: fw-4.45.1
✓ Restored .straymark/templates/TEMPLATE-ADR.md
→ Restored 1 file(s) from framework
→ Updating checksums...

✓ StrayMark repaired successfully!
```

---

### `straymark install-skills --agent <codex|qoder|qwen|claude|agy> [--path .] [--dry-run] [--symlink]` *(cli-3.16.0+)*

Instala skills de StrayMark en el directorio **a nivel de usuario** de skills del agente IA. `--agent codex` copia cada skill `straymark-*` desde `<path>/.codex/skills/` (materializado por `straymark init` o `straymark update`) hacia `$CODEX_HOME/skills/` (o `$HOME/.codex/skills/` si `CODEX_HOME` no está definida). `--agent qoder` hace lo mismo desde `<path>/.qoder/skills/` hacia `$QODER_CONFIG_DIR/skills/` (o `$HOME/.qoder/skills/` si `QODER_CONFIG_DIR` no está definida). `--agent qwen` *(cli-3.42.0+)* hace lo mismo desde `<path>/.qwen/skills/` hacia `$QWEN_HOME/skills/` (o `$HOME/.qwen/skills/` si `QWEN_HOME` no está definida) — el directorio que resuelve el propio `Storage.getGlobalQwenDir()` de Qwen Code.

**Solo Codex requiere este paso.** Qoder y Qwen Code también resuelven un directorio de skills a nivel de proyecto (`<proyecto>/.qoder/skills/`, `<proyecto>/.qwen/skills/`), así que para esos dos la instalación a nivel de usuario es una conveniencia: deja los skills de StrayMark disponibles en cualquier proyecto, no solo en los que tienen el framework instalado.

Para `--agent claude` y `--agent agy` el comando termina con un error explicativo: esos agentes leen los skills exclusivamente del árbol del proyecto (`.claude/skills/`, `.agent/skills/`), por lo que no admiten instalación a nivel de usuario.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `--agent` | requerido | Uno de `codex`, `qoder`, `qwen`, `claude`, `agy`. Solo `codex`, `qoder` y `qwen` ejecutan trabajo; los demás muestran guía y salen. |
| `--path` | `.` | Directorio del proyecto cuyo `.codex/skills/` (o `.qoder/skills/`, `.qwen/skills/`) es el origen. |
| `--dry-run` | off | Imprime qué se instalaría sin escribir nada. |
| `--symlink` | off | Enlaza simbólicamente cada skill en lugar de copiarlo (solo Unix; útil para devs del framework iterando sobre los skills). |

**Ejemplo:**

```bash
$ straymark install-skills --agent codex --dry-run
  StrayMark Install Skills
  agent: codex
  from:  /work/project/.codex/skills
  to:    /home/me/.codex/skills
  mode:  dry-run

  → would replace straymark-adr (copy)
  → would install straymark-architecture (copy)
  ...

  → 15 skill(s) would be installed (12 replacing existing). Re-run without --dry-run to apply.
```

Volver a ejecutar el comando reemplaza cada skill del mismo nombre en el destino. Copia **todas** las carpetas que encuentra en el origen, así que un skill propio en `<path>/.codex/skills/` también se instala. Los demás skills del destino (por ejemplo el bundle `.system/` de Codex) no se tocan.

---
### `straymark validate [path] [--fix] [--staged] [--commit-msg <FILE>] [--agent <codex|qoder|qwen>] [--include-charters] [--check-pending-reviews [--max-pending-days N]]`

Valida documentos StrayMark verificando cumplimiento y corrección.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |
| `--fix` | — | Corrige automáticamente problemas simples (p. ej., falta `review_required: true` en documentos de riesgo alto). Se ignora con `--staged` |
| `--staged` | — | Valida solo los archivos staged (añadidos con git add). Ideal para hooks pre-commit. `--fix`, `--include-charters` y `--check-pending-reviews` no tienen efecto con él |
| `--commit-msg <FILE>` *(cli-3.46.0+)* | — | Valida referencias con forma de id en un archivo de mensaje de commit en lugar de documentos: cada token `AILOG-*` / `FU-*` / `CHARTER-*` (etc.) debe resolver a un documento, charter o follow-up en `.straymark/`; si no, exit 1 (`COMMIT-REF-001`). Diseñado para hooks `commit-msg` del mismo modo que `--staged` lo está para pre-commit — `straymark validate --commit-msg "$1"`. Bloqueante desde el primer día: las formas de id pertenecen al framework, así que un token no resoluble es una referencia fantasma, no una diferencia de estilo (#419). |
| `--agent` *(cli-3.16.0+)* | — | Cambia a modo agente y revisa una instalación a nivel de usuario de skills en lugar de documentos del proyecto. Uno de `codex`, `qoder`, `qwen` *(estos dos últimos desde cli-3.42.0)* — verifica `~/.codex/skills/straymark-*`, `~/.qoder/skills/straymark-*` o `~/.qwen/skills/straymark-*` para presencia, frontmatter YAML parseable y `name`/`description` requeridos. Para `codex` además señala claves Claude-only como `allowed-tools` (cuya presencia indica que alguien copió skills desde `.claude/` por error); Qoder y Qwen Code parsean el frontmatter completo de Claude, así que ahí `allowed-tools` es lo esperado. |
| `--include-charters` | — | Valida también los Charters en `.straymark/charters/` contra el JSON Schema de Charter y la integridad referencial (los IDs de los AILOGs de origen resuelven, los paths de los specs de origen existen). Incluye **`CHARTER-FILES-EXIST`** *(cli-3.17.0+)*: avisa cuando una fila de `## Files to modify` (`## Archivos a modificar`) nombra un path que no existe en disco y no está marcado como "New" — atrapa Charters redactados contra código asumido, no leído (hallazgo #210). También incluye **`CHARTER-FILES-ROW`** *(cli-3.50.0+)*: avisa, con el número de línea, cuando una celda de la tabla nombra varios paths, porque solo se comprueba el primero (#443). Ambas son solo-aviso y distintas de `charter drift` (que compara lo declarado contra los archivos modificados en git). Es opt-in para no afectar a los proyectos que aún no usan el patrón Charter. |
| `--check-pending-reviews` *(cli-3.7.0+)* | off | Lista los documentos con `review_required: true` y sin `review_outcome` cuya antigüedad supere `--max-pending-days`. **Solo aviso** — nunca hace fallar el código de salida de validate; útil para dashboards de CI sobre el backlog de aprobaciones. |
| `--max-pending-days` *(cli-3.7.0+)* | `14` | Umbral en días para `--check-pending-reviews` |

**Qué verifica:**

- Convención de nombres (`TYPE-YYYY-MM-DD-NNN-description.md`)
- Campos de metadatos obligatorios (id, title, status, created, agent, confidence, review_required, risk_level)
- Coherencia entre campos (p. ej., un riesgo alto debe llevar review_required)
- Campos específicos del tipo (p. ej., un INC necesita `severity`)
- Detección de información sensible (API keys, contraseñas)
- Existencia de los documentos relacionados (`REF-001`). **Error desde cli-3.46.0** (#419): una referencia `related:` que no resuelve hace fallar la validación — es una cita fantasma, no un problema de estilo.
- Citas de id sin resolver en el cuerpo de los documentos (`REF-003`, *cli-3.46.0+, #419*): los cuerpos de los documentos fechados — y de los Charters, bajo `--include-charters` — se escanean en busca de tokens con forma de id (`AILOG-YYYY-MM-DD-NNN`, `FU-NNN`, `CHARTER-NN`, …) que no resuelven a ningún documento, charter o follow-up. **Warn-first**: el contenido legacy y las citas fantasma intencionales (fixtures de prueba, ejemplos) disparan la regla, así que solo aconseja hasta que los adoptantes midan una línea base. Los tokens FU en cuerpos de AILOG están exentos — `FOLLOWUP-UNTRACKED-ID` es dueño de esa clase.
- Ids de follow-up sin registrar *(cli-3.41.0+, #392)*: un AILOG cuyo cuerpo menciona un id `FU-NNN` / `FU-NNN-NNN` fuera de su propia sección `## Follow-ups` — donde el extractor no puede verlo — y ese id **no aparece en ninguna parte del registro**, emite un aviso `FOLLOWUP-UNTRACKED-ID`. La pregunta es «¿pudo el extractor haberlo visto alguna vez?», así que tres formas no emiten nada *(cli-3.41.1+)*: ids que el registro conoce como entradas; ids que el registro menciona de cualquier otra forma — un alias de id de autor dentro del título de una entrada (`### FU-335 — FU-058-022 — …`), una referencia en `Notes`, una entrada cerrada y podada por triage; e ids que el propio documento declara en su `## Follow-ups`, esté donde esté la mención en prosa. **Solo aviso**; se omite por completo si el proyecto no tiene registro.
- Clasificación declarada del trabajo *(fw-4.38.0+, Baton #332)*: `work_verb` y `design_provenance` en los Charters (con `--include-charters`), y `Work verb` y `Design provenance` en los follow-ups, se comparan con el vocabulario: `design | implement | audit | operate` y `new | upstream`. **Solo aviso**: un valor fuera de él nunca bloquea, y un campo ausente no reporta nada.

Cuando `regional_scope` incluye `china`, se activan doce reglas adicionales (`CROSS-004` a `CROSS-011`, `TYPE-003` a `TYPE-006`) que cubren el escalado de revisión TC260, el vínculo a una PIPIA desde documentos con `pipl_sensitive_data: true`, las referencias cruzadas de CACFILE / AILABEL, la coherencia entre severidad y plazo de la CSL, y la retención de 3 años de la PIPIA. Sin `china` en el scope, estas reglas se omiten.

**Reglas por id.** Los errores hacen que el comando salga con 1; los avisos no.

| Regla | Nivel | Qué reporta |
|---|---|---|
| `PARSE-001` | error | No se puede leer el frontmatter |
| `NAMING-001` | error | El nombre del archivo no es `TYPE-YYYY-MM-DD-NNN-description.md` |
| `NAMING-002`, `NAMING-003` | aviso | Falta la descripción, o tiene caracteres que no son minúsculas, dígitos o guiones. Desde cli-3.51.0 se aceptan letras de cualquier escritura |
| `META-001` | error | Falta un campo obligatorio |
| `META-002` | error | `id` no coincide con el inicio del nombre del archivo |
| `META-003` | error | `status`, `risk_level` o `confidence` tiene un valor inválido |
| `META-004` | aviso | `created` no coincide con la fecha del nombre del archivo |
| `CROSS-001`, `CROSS-002`, `CROSS-003` | error | Falta `review_required: true` en un riesgo high o critical, en `eu_ai_act_risk: high`, o en un SEC, MCARD o DPIA |
| `TYPE-001` | error | Un INC no tiene `severity` |
| `TYPE-002` | aviso | Un ETH sobre privacidad de datos no tiene `gdpr_legal_basis` |
| `REF-001` | error | Un id de `related` no existe |
| `REF-002`, `REF-003` | aviso | El documento no tiene enlaces, o su cuerpo cita un id que no existe |
| `SEC-001` | error o aviso | Un posible secreto. Es aviso cuando parece documentación |
| `OBS-001` | aviso | Tiene el tag `observabilidad`, pero el texto no menciona instrumentación |
| `GUARD-001` | aviso | Un AILOG con `trigger:` no dice qué impide que el problema vuelva |
| `FOLLOWUP-DUPLICATE-ID` | error | Dos entradas del registro comparten un id |
| `FOLLOWUP-UNTRACKED-ID`, `FOLLOWUP-WORK-VERB`, `FOLLOWUP-DESIGN-PROVENANCE` | aviso | Un id que el registro no conoce, o un valor fuera del vocabulario |
| `host-marker-health` | aviso | Los marcadores de StrayMark en `CLAUDE.md`, `AGENTS.md` u otro archivo de agente están dañados. `repair` los arregla *(cli-3.51.0+)* |
| `REVIEW-PENDING` | aviso | Solo con `--check-pending-reviews` |
| `CHARTER-*`, `TELEMETRY-*` | error o aviso | Solo con `--include-charters` |

**Ejemplo:**

```bash
$ straymark validate
  StrayMark Validate
  /home/user/my-project

  ✓ All 15 document(s) passed validation

$ straymark validate --fix
  StrayMark Validate
  /home/user/my-project

  ✓ Fixed: AILOG-2026-12-29-001-implement-jwt-authentication.md

  → 1 file(s) fixed automatically

  ✓ All 15 document(s) passed validation
```

---

### `straymark approve <doc-id> --outcome <outcome> --reviewer <id> [--at YYYY-MM-DD] [--notes "..."] [--force] [--quiet] [--path <dir>]`

*Disponible desde **cli-3.7.0** + **fw-4.6.0**. `--quiet` y el aviso de alto riesgo se añadieron en cli-3.8.0.*

Registra una aprobación humana formal sobre un documento con `review_required: true`. Escribe los tres campos de aprobación en el frontmatter (`reviewed_by`, `reviewed_at`, `review_outcome`) **y** añade al cuerpo la sección canónica `## Approval`, todo en una edición atómica. Implementa la señal de cierre canonizada en `DOCUMENTATION-POLICY.md §3.5`.

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `<doc-id>` | — | ID del documento. Acepta solo el prefijo (`AIDEC-2026-05-02-001`) o el ID completo con slug (`AIDEC-2026-05-02-001-foo`). |
| `--outcome` | — | Uno de `approved`, `revisions_requested`, `rejected`. Si falta, lo pregunta en una TTY. |
| `--reviewer` | — | Identidad del revisor: email, handle de GitHub o DID. Si falta, la pregunta en una TTY. |
| `--at` | hoy | Fecha de aprobación (`YYYY-MM-DD`) |
| `--notes` | — | Notas opcionales del revisor (se añaden en la sección del cuerpo) |
| `--force` | off | Registra un resultado nuevo en un documento que ya tiene uno. Sin él, el comando no cambia nada, lo dice y sale con 0. |
| `--quiet` | off | Imprime solo avisos y errores. Para ejecuciones masivas. |
| `--path` | `.` | Directorio del proyecto |

**Comportamiento:**

- Avisa (no falla) si el documento no tiene `review_required: true` — el sign-off retroactivo es un caso de uso real.
- **`approved` también pone `status: accepted`** *(cli-3.40.0+)*. Los otros dos resultados dejan `status` como estaba.
- **Mutación del frontmatter** (gana el último): con `--force`, reemplaza los `reviewed_by/_at/outcome` existentes; si no, los inserta tras `review_required:`. Implementa la convención multi-revisor de §3.5: el frontmatter guarda la *última* aprobación.
- **Mutación del cuerpo** (cronológica): añade un nuevo bloque `## Approval` antes de cualquier firma de plantilla al final. Volver a ejecutar `approve --force` preserva los bloques anteriores, así el cuerpo muestra el historial completo de revisiones.
- `review_required: true` **no** se cambia a `false` tras la aprobación — permanece como registro histórico de por qué hizo falta la revisión.

**Ejemplos:**

```bash
# Con flags (CI / scripts)
$ straymark approve AIDEC-2026-05-02-001 \
    --outcome approved \
    --reviewer pepe@example.com \
    --notes "Revisado contra ADR-007. LGTM."

  ✔ AIDEC-2026-05-02-001 marked as approved.
    Reviewer: pepe@example.com
    Date:     2026-05-02
    File:     .straymark/07-ai-audit/decisions/AIDEC-2026-05-02-001-foo.md

# Ciclo iterativo: revisions_requested → re-aprobación
$ straymark approve AIDEC-... --outcome revisions_requested --reviewer reviewer@x.io
# (el autor itera)
$ straymark approve AIDEC-... --outcome approved --reviewer reviewer@x.io --force
# El frontmatter muestra la última (approved); el cuerpo muestra AMBOS bloques en orden cronológico.

# Visibilidad del backlog
$ straymark validate --check-pending-reviews --max-pending-days 14
```

> Ver `.straymark/00-governance/DOCUMENTATION-POLICY.md` §3.5 "Recording Approval" para la definición canónica del flujo (semántica de cierre, formato del cuerpo, convención multi-revisor).

---

### `straymark new [path] [-t <tipo>] [--title <título>]`

Crea un nuevo documento StrayMark a partir de una plantilla.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |
| `--doc-type`, `-t` | — | Tipo de documento. Core (12): `ailog`, `aidec`, `adr`, `eth`, `req`, `tes`, `inc`, `tde`, `sec`, `mcard`, `sbom`, `dpia`. China (4, opt-in): `pipia`, `cacfile`, `tc260ra`, `ailabel`. |
| `--title` | — | Título del documento |

Si no se especifica `--doc-type` o `--title`, se solicitan de forma interactiva. Los tipos chinos se filtran del prompt (y se rechazan en `-t`) cuando `regional_scope` no incluye `china`.

**Ejemplos:**

```bash
# Creación interactiva
$ straymark new

# Crear un AILOG con título (no-interactivo)
$ straymark new -t ailog --title "Implementar autenticación JWT"

# Crear un ADR
$ straymark new --doc-type adr --title "Elegir PostgreSQL como base de datos"
```

**Ejemplo de salida:**

```
$ straymark new -t ailog --title "Implementar autenticación JWT"

  ✔ Created: .straymark/07-ai-audit/agent-logs/AILOG-2026-04-01-001-implementar-autenticación-jwt.md

  Next steps:
    1. Edit the document to fill in details
    2. Commit: git add .straymark/07-ai-audit/agent-logs/AILOG-2026-04-01-001-implementar-autenticación-jwt.md
```

---
### `straymark charter <subcomando>`

Gestiona **Charters**: unidades acotadas y auditables de trabajo, declaradas ex-ante y validadas ex-post. Un Charter empareja scope declarativo (archivos a tocar, riesgos, verificación ejecutable) con el ancla de auditoría ex-post (detección de drift, auditoría multi-modelo). Los Charters viven en `.straymark/charters/NN-slug.md`.

> **Historia del nombre.** En el experimento Sentinel `/plan-audit` que cristalizó este patrón (abril de 2026, 6 ciclos), los Charters se llamaban *Plans*. El CLI de StrayMark usa **Charter** de ahí en adelante para distinguirlo del `plan.md` de GitHub SpecKit. Los archivos históricos de Sentinel conservan "Plan" deliberadamente. El alcance conceptual completo vive en [`WHAT-IS-A-CHARTER.md`](https://github.com/StrangeDaysTech/straymark/blob/main/docs/i18n/es/contributors/WHAT-IS-A-CHARTER.md).

**Subcomandos:**

- `straymark charter new` — crea un nuevo Charter desde la plantilla del framework
- `straymark charter list` — enumera Charters con filtros opcionales
- `straymark charter status` — muestra el detalle de un Charter, o los 5 más recientes
- `straymark charter close` — registra la telemetría post-ejecución y mueve el status a `closed` *(Fase 2, fw-4.6.0+)*
- `straymark charter drift` — detecta drift archivo-vs-commit con supresión AILOG-aware y gate de Batch Ledger *(Fase 2, fw-4.6.0+; gate de Batch Ledger cli-3.13.0+)*
- `straymark charter batch-complete` — marca un batch del Charter como completado en la `## Batch Ledger` del AILOG *(cli-3.13.0+, fw-4.14.0+)*
- `straymark charter audit` — orquesta una revisión externa multi-modelo en dos pasos, preparar y fusionar reports *(Fase 3, fw-4.9.0+)*
- `straymark charter refresh-suggest` — recomendación heurística de un refresh de SpecKit previo a la declaración en un módulo con varios Charters *(cli-3.14.0+, fw-4.16.0+)*
- `straymark charter amend` — prepara una enmienda post-close Batch N.4 (remediación dirigida por auditoría sobre la misma rama de ejecución) *(cli-3.14.0+, fw-4.16.0+)*

#### `straymark charter new [-t XS|S|M|L] [--from-ailog <id> | --from-spec <path>] [--title <título>] [--slug <slug>] [path]`

Crea un Charter desde la plantilla del framework en `.straymark/charters/NN-slug.md`. Si no se pasa el título, se solicita interactivamente. Los dos flags de origen son mutuamente excluyentes a nivel de clap.

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |
| `--type`, `-t` | `M` | Estimación de esfuerzo. Uno de `XS`, `S`, `M`, `L`. |
| `--title` | — | Título del Charter. Se usa para construir el slug y el nombre de archivo. Si falta, se pregunta. |
| `--slug` *(cli-3.7.2+)* | del título | Slug para el nombre de archivo y el id, cuando el que se deriva del título pierde significado. |
| `--from-ailog` | — | ID del AILOG de origen (p. ej. `AILOG-2026-04-28-021`). Pre-llena `originating_ailogs` en el frontmatter. **Mutuamente excluyente con `--from-spec`.** |
| `--from-spec` | — | Path a un spec.md de SpecKit (p. ej. `specs/001-feature/spec.md`). Pre-llena `originating_spec` en el frontmatter. El path se verifica al crear. **Mutuamente excluyente con `--from-ailog`.** |

Cuando no se pasa ningún flag de origen, `originating_ailogs` y `originating_spec` quedan comentados en el frontmatter generado — el Charter se crea "sin origen explícito" y el usuario lo completa antes de mover el status a `in-progress`.

El frontmatter generado también incluye dos campos opcionales de **clasificación declarada de trabajo** *(fw-4.38.0+, Baton #332)*: `work_verb: design | implement | audit | operate` y `design_provenance: new | upstream`. Declararlos cuesta ≈ 0 en autoría y son la señal autoritativa para el routing de modelos consciente de costo; un Charter sin declarar es inclasificable y se rutea conservadoramente al tier frontier. Dos reglas de determinación: definir un contrato fundacional acotado es `implement`, NO `design`; e `implement` + `design_provenance: upstream` (solo instrumenta diseño previo) degrada a trabajo mecánico.

**Ejemplos:**

```bash
# Standalone (sin origen) — prompt interactivo de título
$ straymark charter new --type M

# Modo mantenimiento / post-MVP — Charter que parte de un AILOG existente
$ straymark charter new -t S --from-ailog AILOG-2026-04-28-021 --title "umbrales por servicio"

# Modo greenfield — Charter que implementa un spec de SpecKit
$ straymark charter new -t L --from-spec specs/001-pagos/spec.md --title "integrar proveedor de pagos"
```

**Ejemplo de salida:**

```
$ straymark charter new -t M --title "Harden session tokens"

✓ Created: .straymark/charters/01-harden-session-tokens.md

  Next steps:
    1. Reconnaissance first: READ every file before you list it in `## Files to modify` ...
    2. Edit the Charter to fill in Context, Scope, Files to modify, Verification, Risks, Tasks.
    3. Set the trigger field in frontmatter to a concrete observable signal.
    4. Set originating_ailogs or originating_spec in frontmatter (or leave both absent if standalone).
    5. When you start executing: change frontmatter status from `declared` to `in-progress`.
```

#### `straymark charter list [--status declared|in-progress|closed|all] [--origin ailog|spec|any] [path]`

Enumera Charters como tabla.

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` | Directorio del proyecto |
| `--status` | `all` | Filtra por status del ciclo de vida |
| `--origin` | `any` (sin filtro) | Filtra por tipo de origen: `ailog`, `spec`, o `any` |

Los archivos que no parsean se reportan como warnings en stderr sin abortar el comando — la tabla muestra lo que puede.

**Ejemplo:**

```bash
$ straymark charter list
  NN  STATUS       EFFORT  ORIGIN                 TITLE
  01  declared     M       AILOG-2026-04-28-021   Per-service anomaly thresholds
  02  in-progress  XS      —                      Baseline recompute
  03  closed       L       specs/001/spec.md      Wire payment provider
```

#### `straymark charter status [CHARTER-ID] [--path <dir>]`

Con un ID: imprime el detalle completo del Charter (frontmatter, ubicación del archivo, lista de secciones del cuerpo). Sin ID: imprime los 5 Charters más recientes por NN descendente.

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `CHARTER-ID` | — | Identificador del Charter. Acepta el `charter_id` completo (`CHARTER-01-test`), el prefijo `CHARTER-NN` (`CHARTER-01`), o solo el NN numérico (`01` o `1`). El match numérico es permisivo respecto al zero-padding. |
| `--path` | `.` | Directorio del proyecto. Es flag (no positional) para evitar colisión con el positional opcional `CHARTER-ID`. |

**Ejemplos:**

```bash
# Los 5 más recientes
$ straymark charter status

# Detalle de un Charter concreto (cualquiera de estos resuelve a CHARTER-02-baseline-recompute)
$ straymark charter status CHARTER-02-baseline-recompute
$ straymark charter status CHARTER-02
$ straymark charter status 2
```

#### `straymark charter close <CHARTER-ID> [--from-template] [--non-interactive] [--path <dir>]`

Registra la telemetría post-ejecución y mueve el status del Charter a `closed`. La telemetría se escribe en `.straymark/charters/CHARTER-NN.telemetry.yaml` (archivo lateral, **no** embebido en el frontmatter del Charter — el frontmatter es declarativo ex-ante; la telemetría es voluminosa ex-post). El shape se valida contra `.straymark/schemas/charter-telemetry.schema.v0.json`.

Tres formas de ejecutarlo:

| Modo | Combinación de flags | Cuándo usar |
|---|---|---|
| **Interactivo** (default) | (ninguno) | Recorre el schema campo por campo con prompts. Tiempo objetivo: 5–10 min. |
| **From template** | `--from-template` | Copia el esqueleto YAML junto al Charter para edición manual. Pre-llena `charter_id`, título, `closed_at`. |
| **From template, scripted** | `--from-template --non-interactive` | Uso CI / batch. Omite todos los prompts; idempotente al re-ejecutar. |

**Con `--from-template` el status pasa a `closed` de inmediato**, antes de que completes el YAML. La plantilla trae valores de ejemplo que no pasan el schema. Edítala y ejecuta el mismo comando otra vez para validarla. También trae una entrada `external_audit:` de ejemplo: bórrala antes de `charter audit --merge-into`, que se niega a tocar una lista que ya tiene entradas.

`charter close` no ejecuta el chequeo de drift. Ejecuta antes `straymark charter drift`.

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `CHARTER-ID` | — | Mismas reglas de resolución que `charter status`. |
| `--from-template` | false | Copia el esqueleto del template en lugar de correr el flujo interactivo. |
| `--non-interactive` | false | Omite todos los prompts. Requiere `--from-template`. |
| `--path` | `.` | Directorio del proyecto. |

**Ejemplo:**

```bash
$ straymark charter close CHARTER-01

  Closing CHARTER-01-test-charter
    Title: Test charter
  Press Enter to accept defaults; type to override.

  ── Trigger ──
  Declared trigger kind › event_trigger
  Declared trigger description › first false-positive ticket
  Fired at (YYYY-MM-DD) [2026-05-02]:
  ...

  ✔ Charter CHARTER-01 closed.
    Telemetry: .straymark/charters/CHARTER-01.telemetry.yaml
    Status updated: in-progress/declared → closed

  ── Follow-ups ──
  ✔ Extracted 2 follow-ups from 1 AILOG(s) into the registry (`## Bucket: ready`).
    Review against the TDE-promotion criteria (AGENT-RULES.md §3): ...
  Promote FU-078 — wire the retry budget into the sync loop to a TDE? [y/N]
```

**Reconciliación de follow-ups** *(cli-3.22.0+, RFC #135 Tier 3)*. Tras un cierre **interactivo**, el comando ejecuta el escaneo por defecto de `followups drift` (rango git commiteado ∪ working tree) sobre los AILOGs recién escritos, extrae a `## Bucket: ready` el contenido `§Follow-ups` / `R<N> (new)` **que aún no está en el registro**, y luego ofrece **promoción a TDE por entrada** contra los cuatro criterios de §3 (herencia de un Charter previo, alcance multi-módulo/multi-Charter, Charter dedicado, priorización humana). Declinar un prompt deja el follow-up extraído (capturado en el registro, solo que no promovido); aceptar ejecuta el flujo `followups promote` (crea el TDE con trazabilidad `promoted_from_followup`). Es un **no-op** cuando el proyecto no tiene registro de follow-ups o cuando no hay nada sin extraer, y se **omite en las rutas `--from-template`** (sin contexto de prompt interactivo) — ahí ejecuta `straymark followups drift --apply`.

#### `straymark charter drift <CHARTER-ID> [--range <REV..REV>] [--no-ailog-suppress] [--no-batch-ledger-check] [--path <dir>]`

Detecta drift archivo-vs-commit al cierre del Charter. **Nativo en Rust desde cli-3.23.0** (#237) — ya no delega en el (ahora deprecado) `.straymark/scripts/check-charter-drift.sh`, así que corre en Windows nativo (sin WSL, sin Git Bash). La propiedad de cero falsos positivos (PLAN-05 retrospectivo + PLAN-06 prospectivo en Sentinel) se preserva mediante la suite de tests de equivalencia con el script. El valor agregado del CLI sobre el script crudo es la **AILOG-awareness**: los paths reportados como "declarados pero no modificados" se silencian cuando aparecen en la sección `## Risk` / `## Riesgos` / `## 风险` de cualquier AILOG que el Charter liste en `originating_ailogs` o `execution_ailogs` *(el segundo desde cli-3.51.0)*. Usa `--no-ailog-suppress` para deshabilitarlo.

**Gate de Batch Ledger** *(cli-3.13.0+)*. Cuando el Charter está en estado `in-progress` o `closed`, el comando también revisa cada uno de esos AILOGs en busca de entradas de `## Batch Ledger` que sigan en `(pending)` y falla con un diagnóstico claro que lista los batches faltantes. Los AILOGs sin ledger no aportan nada — la sección es opt-in. Usa `--no-batch-ledger-check` para saltarlo (pensado para adoptantes que consolidan la ledger después del close).

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `CHARTER-ID` | — | Mismas reglas de resolución que `charter status`. |
| `--range` | `HEAD~1..HEAD` | Rango de revisiones git a chequear. |
| `--no-ailog-suppress` *(cli-3.10.0+ siempre emite una línea INFO de confirmación)* | false | Deshabilita la supresión AILOG-aware (muestra todo path declarado-omitido). Cuando se pasa el flag, el CLI siempre imprime una línea `INFO: AILOG-aware suppression bypassed (would have suppressed: N path(s)…)` — incluso cuando N=0 — para que el modo diagnóstico sea visible en la salida aun en una corrida limpia. |
| `--no-batch-ledger-check` *(cli-3.13.0+)* | false | Deshabilita el gate de Batch Ledger. Usar cuando el AILOG del Charter optó por no usar el patrón al momento del close. |
| `--path` | `.` | Directorio del proyecto. |

**Códigos de salida:**

- `0`: sin drift, o solo drift explicado en un AILOG, y sin batches pendientes.
- `1`: un archivo declarado no se modificó, un `### Batch N` sigue en `(pending)`, o el comando falló (por ejemplo, el Charter no existe).
- `2`: argumentos incorrectos.

Los archivos modificados pero no declarados se listan y no cambian el código de salida.

**Ejemplo:**

```bash
$ straymark charter drift CHARTER-01 --range origin/main..HEAD
=== Charter drift check ===
  Charter: .straymark/charters/01-test.md
  Range:   origin/main..HEAD
  Declared: 5 files
  Modified: 3 files

WARNING: Declared in Charter but NOT modified (1 files):
  - src/services/policy/repository.go

AILOG-suppressed: 1 path(s)
  - src/services/policy/repository.go [documented in AILOG-2026-05-02-001]

OK all declared-omitted paths are documented in AILOGs — drift accepted.
```

#### Qué cuenta como declaración *(cli-3.50.0+)*

Cuando `## Archivos a modificar` tiene una tabla, **solo la tabla declara archivos**. El texto que la rodea es comentario, sea prosa, una viñeta o un comentario HTML. Por eso se puede escribir sin riesgo una nota como «no se modifica `AGENTS.md`».

Antes de cli-3.50.0 esa nota declaraba `AGENTS.md`: drift se quejaba mientras nadie tocaba el archivo y daba el Charter por sincronizado en cuanto alguien lo cambiaba ([issue #447](https://github.com/StrangeDaysTech/straymark/issues/447)).

Una sección sin tabla se sigue leyendo línea a línea, y todos los paths entre comillas invertidas quedan declarados. Si un Charter combina una tabla con viñetas que declaran más archivos, pasa esos archivos a la tabla, porque las viñetas ya no se comprueban. `validate --include-charters` y `status --where` usan la misma lectura.

#### Soporte de wildcards en paths declarados *(fw-4.9.0+)*

El chequeo de drift resuelve tres formas de patrón en `## Files to modify`:

| Forma | Ejemplo | Caso de uso |
|---|---|---|
| Elipsis | `` `.straymark/07-ai-audit/agent-logs/AILOG-...md` `` | Cualquier path modificado con ese prefijo satisface el wildcard. Usado históricamente cuando un número desconocido de AILOGs serían creados durante la ejecución. |
| Glob | `` `AILOG-*.md` `` o `` `src/services/foo-*.rs` `` | Cualquier path modificado que matchee el glob (`*` → `.*`) satisface el wildcard. Usado para declaraciones bulk de Charter donde un set parametrizado es tocado. Añadido en fw-4.9.0 tras la fricción surgida en Sentinel CHARTER-04 ([issue #81](https://github.com/StrangeDaysTech/straymark/issues/81)). |
| Directorio *(cli-3.50.0+)* | `` `docs/evidence/` `` | La barra final cubre todo lo que hay bajo el directorio, como `docs/evidence/*`. Antes de cli-3.50.0 la fila no casaba con nada: se reportaba como no modificada, y cada archivo bajo ella como no declarado ([issue #441](https://github.com/StrangeDaysTech/straymark/issues/441)). Sin la barra, el path se lee literalmente. |

Las tres se manejan en ambas direcciones: un wildcard declarado suprime tanto warnings de "declarado pero no modificado" (cuando al menos un archivo matching fue modificado) como warnings de "modificado pero no declarado" (cuando un path modificado matchea un wildcard declarado).

#### Un path o patrón por fila *(cli-3.50.0+)*

Una fila de la tabla declara el **primer** path de su primera columna. Los paths de la columna Cambio nunca se leen como declaraciones.

Si la primera columna nombra varios paths, como `` `src/a.rs` y `src/b.rs` ``, los demás no se comprueban. `charter drift` los lista como `NOT checked` con su número de línea y no da el Charter por sincronizado; `validate --include-charters` reporta `CHARTER-FILES-ROW`. El código de salida no cambia. Para corregirlo, separa la fila:

- Escribe cada path completo desde la raíz del proyecto. Una abreviatura como `` `cmd/app/wire.go` + `wire_gen.go` `` no se puede resolver.
- Pon a cada path su propia etiqueta de exención. `(new)`, `(external)` y `(removed)` se aplican solo al path al que siguen.
- Para un renombrado, conserva una sola fila y etiqueta el path antiguo: `` `old.rs` (relocated: new.rs) ``. El destino es metadato, no otro path declarado.

Las listas con viñetas se leen como antes: todos los paths de la línea quedan declarados.

#### Por diseño: rutas de gobernanza siempre están en scope

Los paths bajo `.straymark/charters/*` y `.straymark/07-ai-audit/*` **nunca** se reportan como "modificado pero no declarado". Es opinionated por diseño — esos paths son siempre legítimos cuando el Charter mismo o el AILOG de ejecución son tocados. Validado empíricamente en Sentinel CHARTER-04: un `git add -A` accidental stageó archivos no-tracked del usuario (`.claude/skills/`, `cmd/sentinel/sentinel`); la regla suprimió correctamente el ruido de gobernanza sin esconder la expansión genuina de archivos del proyecto ([issue #81 W2](https://github.com/StrangeDaysTech/straymark/issues/81#issuecomment-update)).

Si corres un Charter cuyo scope explícito es churn de gobernanza (p.ej. un Charter de aprobación bulk que toca solo `.straymark/07-ai-audit/`), el chequeo reportará 0 archivos modificados y necesitarás verificar el scope leyendo el AILOG. Un flag `--strict-scope` que deshabilite la regla "siempre en scope" está sobre la mesa para una minor futura si un adopter real reporta la asimetría como fricción.

#### `straymark charter batch-complete <CHARTER-ID> <N> [--note <body>] [--non-interactive] [--path <dir>]`

*Disponible desde **cli-3.13.0** + **fw-4.14.0**.*

Marca un batch del Charter como completado en la `## Batch Ledger` del AILOG del Charter. El comando sustituye el placeholder `(pending)` bajo `### Batch <N>` por las notas del batch, capturadas interactivamente (por defecto) o vía `--note` (one-shot / scripted). El gate de drift al cierre (`straymark charter drift`) rechaza cualquier `### Batch N` que quede como `(pending)`: así la actualización por batch es una obligación real y no un simple recordatorio de disciplina.

**Cuándo usarlo.** Solo para Charters multi-batch que abarquen 3+ batches o más de 1 día de ejecución. Los AILOGs de un solo batch documentan todo en `## Actions Performed` (`## Acciones Realizadas`) y omiten la ledger por completo. La sección §Tasks de la plantilla de Charter recuerda al autor mantener la ledger cuando aplica.

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `CHARTER-ID` | — | Mismas reglas de resolución que `charter status`. |
| `N` | — | Número de batch (1-based) — coincide con el heading `### Batch <N>` en `## Batch Ledger` del AILOG. |
| `--note <body>` | — | Cuerpo de la nota pre-llenado. Con este flag, el comando escribe la nota no-interactivamente y salta los prompts. Diseñado para agentes y scripts. |
| `--non-interactive` | false | Deshabilita prompts. Requiere `--note` (la ausencia de `--note` aborta en lugar de colgarse). |
| `--path` | `.` | Directorio del proyecto. |

El comando busca en los AILOGs listados en `execution_ailogs` y `originating_ailogs`, y escribe en aquel donde ese batch está pendiente *(cli-3.51.0+; antes usaba siempre el primero)*. Rechaza con un error claro cuando:

- el Charter no lista ningún AILOG en ninguno de los dos campos;
- el archivo AILOG no existe en `.straymark/07-ai-audit/agent-logs/`;
- ningún AILOG tiene una sección `## Batch Ledger` con un heading `### Batch <N>` (añádelo primero, u omite el comando si el Charter es de un solo batch);
- el batch destino ya está completado (rehúsa sobrescribir — edita el AILOG a mano para corregirlo).

**Flujo interactivo.** Tres prompts: archivos tocados (una línea), tests añadidos o su estado (una línea) y una nota de diseño multilínea (termina con `.` solo en una línea o con Ctrl-D). Los campos vacíos se omiten en la salida. El cuerpo resultante se escribe bajo el heading `### Batch <N>`; el placeholder `(pending)` se reemplaza.

**Ejemplos:**

```bash
# Interactivo — una persona pega las notas del batch
$ straymark charter batch-complete CHARTER-17 5
✔ AILOG: .straymark/07-ai-audit/agent-logs/AILOG-2026-05-13-048-charter-17.md
✔ ### Batch 5 — Migration 022 + handlers
Files touched: migrations/022_dedup.sql, services/handler_x.go
Tests added or status: handler_x_test.go +12 -0, passing
note (multiline; finish with `.` on a line):
> Used existing processed_events table; saw R8 (CHECK constraint missing ARCHIVED).
> .

OK `### Batch 5` written.
Reminder: `git add .straymark/07-ai-audit/agent-logs/AILOG-2026-05-13-048-charter-17.md` before pushing.

# One-shot — agentes / scripts
$ straymark charter batch-complete CHARTER-17 5 \
    --note "Migration 022 + handlers. Files: migrations/022_dedup.sql, services/handler_x.go. Tests passing. R8 surfaced (CHECK constraint missing ARCHIVED), fixed atomically."
OK `### Batch 5` written.
```

**Integración con el workflow.** Según la guía de `Charter §Tasks` en la plantilla, ejecuta `batch-complete` *inmediatamente después* de que aterrice el commit del batch pero *antes* de hacer push. Así la actualización del AILOG y el trabajo que documenta viajan en el mismo push. El gate de drift al cierre (`straymark charter drift CHARTER-NN`) rechaza cualquier batch pendiente e imprime la lista — "olvidé actualizar la ledger" pasa a ser un fallo duro en lugar de una erosión silenciosa del audit trail.

#### `straymark charter audit <CHARTER-ID> [--range <REV..REV>] [--prepare | --merge-reports] [--merge-into <PATH>] [--round <LABEL>] [--include-audit-artifacts] [--path <dir>]` {#straymark-charter-audit}

*Disponible desde **cli-3.8.0** + **fw-4.7.0**. El flujo unificado v1 llegó en **cli-3.10.0** + **fw-4.9.0** — reemplaza los tres pasos de v0 (PREPARE/CALIBRATE/FINALIZE) por dos (PREPARE/MERGE-REPORTS), unifica la plantilla del auditor y mueve los paths canónicos a `.straymark/audits/`.*

Orquesta una revisión externa multi-modelo de la ejecución de un Charter. **Orchestration-only** — el CLI prepara el prompt unificado de auditoría, valida los reports de los auditores contra el schema y emite/fusiona el bloque YAML `external_audit`. **NO invoca APIs de LLM.** El operador ejecuta N CLIs auditoras (agy, claude-cli, copilot-cli, codex-cli — las que tenga) configuradas con acceso de solo lectura al filesystem; cada una invoca el skill `/straymark-audit-execute` para leer el prompt, auditar con tool use citando `path:line`, y escribir el report.

Dos pasos, cada uno invocable por separado:

| Paso | Flag | Qué pasa |
|---|---|---|
| 1. PREPARE | `--prepare` (default) | Resuelve el prompt unificado de auditoría contra el Charter + git diff + sus AILOGs (`originating_ailogs`, y `execution_ailogs` desde cli-3.51.0). Lo escribe en `.straymark/audits/<CHARTER-ID>/audit-prompt.md`. |
| 2. MERGE-REPORTS | `--merge-reports` | Lee todos los archivos `report-*.md` en `.straymark/audits/<CHARTER-ID>/` (uno por auditor que terminó). Valida cada uno contra `audit-output.schema.v0.json`. Emite el array `external_audit` en formato YAML — combínalo con `--merge-into <PATH>` para anexarlo directamente al YAML de telemetría del Charter. |

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `<CHARTER-ID>` | — | Mismas reglas de resolución que `charter status` |
| `--range` | `origin/main..HEAD` (con fallback a `origin/master..HEAD`, luego `HEAD~1..HEAD` con aviso) | Rango git que revisan los auditores. El default captura la implementación completa de la feature branch; un `--range <REV..REV>` explícito lo reemplaza sin probar upstream. **Trampa multi-batch:** en una auditoría por fases de un Charter cuyas fases anteriores ya se fusionaron a la rama base, el default `origin/main..HEAD` *excluye* los commits fusionados y deja la fase cubierta a medias sin avisar — pasa un `--range <primer-commit-del-charter>..HEAD` explícito para abarcarla. `--prepare` imprime un aviso cuando detecta batches completados y ningún rango explícito. |
| `--prepare` | off (acción por defecto cuando no hay otro flag) | Ejecuta el paso 1. Mutuamente excluyente con `--merge-reports`. |
| `--merge-reports` | off | Ejecuta el paso 2. Mutuamente excluyente con `--prepare`. |
| `--merge-into <PATH>` | — | Con `--merge-reports`: anexa el array `external_audit:` directamente al YAML de telemetría en `<PATH>` en lugar de imprimirlo en stdout. Si el array ya tiene entradas, el CLI se niega salvo que pases un `--round` nuevo. |
| `--round <LABEL>` | — | Mantiene una ronda de auditoría aparte en `.straymark/audits/<CHARTER-ID>/<LABEL>/`, para un Charter auditado más de una vez. La fusión añade esta ronda a la telemetría. |
| `--include-audit-artifacts` | off | Incrusta `.straymark/audits/**` en el diff que se envía a los auditores. Apagado por defecto desde **cli-3.38.0** — ver §Aislamiento de auditores más abajo. Pásalo solo cuando lo que quieras auditar sea el propio rastro de auditoría. |
| `--path` | `.` | Directorio del proyecto |

**Flags v0 deprecados (ocultos en `--help`):**

- `--calibrate` — emite un aviso y sale con error. El paso calibrate de v0 se reemplaza por el skill `/straymark-audit-review`, que reconcilia N reports inline con acceso al filesystem (sin un prompt aparte para copiar y pegar).
- `--finalize` — alias deprecado de `--merge-reports` con comportamiento retrocompatible. Emite un aviso y sigue la ruta nueva.

##### Aislamiento de auditores — los artefactos de auditoría se excluyen del diff *(cli-3.38.0+)*

`--prepare` embebe el git diff del rango auditado en el prompt. Como el flujo indica que los reportes y reviews vivan bajo `.straymark/audits/`, un commit que los aterriza mete **los reportes y el review consolidado de la ronda anterior dentro del mismísimo diff que la siguiente ronda debe auditar**. El auditor lee entonces la opinión de sus pares antes de formar la propia — y N reportes que heredaron un mismo encuadre son un solo dato con N sombreros, no N datos. La convergencia entre modelos solo es señal si cada auditor llegó a ella de forma independiente.

Desde **cli-3.38.0** el diff embebido excluye `.straymark/audits/**` por default (un pathspec `:(exclude)` sobre el `git diff`). Los reportes de auditoría nunca son el objeto de una auditoría; son subproducto de gobernanza que casualmente vive en el árbol versionado. Cuando el rango sí los toca, `--prepare` lo dice y lista lo que descartó:

```text
  ℹ Excluded 2 audit artifact(s) from the embedded diff (prior-round reports/reviews) — auditor isolation preserved.
      .straymark/audits/CHARTER-55/ronda-1/report-gemini-3-pro.md
      .straymark/audits/CHARTER-55/ronda-1/review.md
```

`--include-audit-artifacts` reactiva la inclusión y advierte que la convergencia de esa ronda no es evidencia independiente.

> **Por qué prevención y no detección.** La skill `/straymark-audit-review` tiene un guard de contaminación que marca reportes con señales de haber leído a sus pares. Ese guard se queda — pero solo puede *marcar* un reporte contaminado, nunca descontaminarlo, y un reporte marcado es una auditoría desperdiciada. Una regla en el prompt o un README que diga "no leas esto" tampoco es aislamiento: un modelo puede racionalizar los reportes previos como contexto útil. El lugar más barato para hacer valer la independencia es el momento en que se construye el prompt. (Reportado por el adoptante Sentinel en un ciclo de 4 rondas donde 1,092 de 1,581 líneas del diff embebido eran prosa de auditoría de la ronda anterior — issue #372.)

##### Recomendación de heterogeneidad (no obligatoria)

El par de auditores debería ser de **familias de modelo distintas**: uno Anthropic + uno Google + uno OpenAI, en cualquier combinación, nunca dos de la misma familia. La heterogeneidad entre familias es lo que hace que la convergencia en hallazgos sea de alta señal — los auditores de una misma familia comparten puntos ciegos.

v1 soporta **N≥2 auditores** (ya no fijo en 2). El operador puede optar por 3 o 4 auditores para Charters de alto riesgo, incluyendo modelos especializados (enfocados en seguridad, afinados para code review, etc.). El skill `/straymark-audit-review` itera sobre todos los archivos `report-*.md` del directorio de auditoría.

El rol de calibrador pasa de una plantilla de copiar y pegar (v0) al agente principal en la conversación vía el skill `/straymark-audit-review` — su tarea es definicional (reconciliar veredictos ya producidos), así que NO se requiere heterogeneidad respecto al implementador.

##### Layout canónico producido (v1)

```
.straymark/audits/CHARTER-NN/
├── audit-prompt.md                          # resuelto por --prepare (un único prompt unificado)
├── report-claude-sonnet-4-6.md              # escrito por /straymark-audit-execute en claude-cli
├── report-gemini-2-5-pro.md                 # escrito por /straymark-audit-execute en agy
├── report-gpt-5-3-codex.md                  # 3er auditor opcional
├── review.md                                # escrito por /straymark-audit-review (análisis consolidado de 7 secciones)
└── external-audit-pending.yaml              # escrito por /straymark-audit-review cuando la telemetría aún no existe (Branch B)
```

El directorio vive bajo `.straymark/` para evitar colisiones con carpetas `audit/` que el adoptante haya definido. La forma `<UNIT-TYPE>-<UNIT-ID>` deja espacio para futuras categorías de unidad de auditoría más allá de Charter (p. ej. `MODULE-payments/`, `RELEASE-v2.0/`) sin reestructurar.

Los adoptantes pueden hacer `git add` del directorio `.straymark/audits/` completo para tener un audit trail totalmente versionado, o ponerlo en `.gitignore` si prefieren un ciclo efímero.

**Ejemplo (v1, con los wrappers de skills — recomendado para flujos desde el IDE):**

```bash
# En el IDE principal (Claude Code, Antigravity, Cursor, ...):
> /straymark-audit-prompt CHARTER-05
  → ejecuta `straymark charter audit CHARTER-05 --prepare`
  → escribe .straymark/audits/CHARTER-05/audit-prompt.md
  → indica al operador que abra las CLIs auditoras

# En claude-cli (con acceso de lectura al repo):
> /straymark-audit-execute CHARTER-05
  → lee .straymark/audits/CHARTER-05/audit-prompt.md
  → audita con tool use, citando path:line
  → escribe .straymark/audits/CHARTER-05/report-claude-sonnet-4-6.md
  → recuerda al operador esperar a TODAS las auditorías antes del review

# En agy:
> /straymark-audit-execute CHARTER-05
  → escribe .straymark/audits/CHARTER-05/report-gemini-2-5-pro.md

# De vuelta en el IDE principal, cuando TODAS las auditorías terminen:
> /straymark-audit-review CHARTER-05
  → lee N reports, verifica cada hallazgo contra el código
  → escribe .straymark/audits/CHARTER-05/review.md (consolidado de 7 secciones)
  → ejecuta `straymark charter audit CHARTER-05 --merge-reports --merge-into <telemetría>`
  → YAML external_audit fusionado en la telemetría del Charter
```

**Ejemplo (CLI directo, sin skills — para CI / batch / uso sin IDE):**

```bash
$ straymark charter audit CHARTER-05 --prepare
  PREPARE audit prompt (CHARTER-05)
  ✔ Wrote .straymark/audits/CHARTER-05/audit-prompt.md

  Next:
    1. Open one or more auditor CLIs ... and invoke /straymark-audit-execute CHARTER-05.
    2. Each auditor reads the prompt above and writes report-<model-slug>.md.
    3. When ALL audits complete, run: /straymark-audit-review CHARTER-05

# (el operador ejecuta los auditores en las CLIs que elija; los reports llegan a los paths canónicos)

$ straymark charter audit CHARTER-05 --merge-reports \
    --merge-into .straymark/charters/CHARTER-05.telemetry.yaml
  MERGE-REPORTS audit cycle (CHARTER-05)
  ✔ Validated .straymark/audits/CHARTER-05/report-claude-sonnet-4-6.md (5 findings)
  ✔ Validated .straymark/audits/CHARTER-05/report-gemini-2-5-pro.md (4 findings)
  ✔ Validated .straymark/audits/CHARTER-05/report-gpt-5-3-codex.md (3 findings)

  Audit cycle merge complete.

  ✔ Merged external_audit array into .straymark/charters/CHARTER-05.telemetry.yaml

  Run `git diff` on the telemetry file to review the merge before commit.
```

> **¿Por qué orchestration-only?** Implementar 3 clientes HTTP (OpenAI / Google / Anthropic) son 1-2 semanas + mantenimiento perpetuo cuando cambian las APIs. Los audit-skills de v1 extienden la postura orchestration-only a un segundo modo (CLI del lado del auditor con tool use obligatorio) donde el operador ejecuta sus propias CLIs auditoras y los prompts de StrayMark imponen la disciplina (`cite path:line of files actually opened`). StrayMark sigue sin gestionar API keys, sin invocar APIs y sin mantener clientes HTTP.

> **Alternativa con skills *(fw-4.9.0+)*.** Tres skills envuelven el CLI para flujos desde el IDE: `/straymark-audit-prompt CHARTER-ID` (llama a `--prepare`), `/straymark-audit-execute CHARTER-ID` (corre en las CLIs auditoras para leer el prompt y escribir un report) y `/straymark-audit-review CHARTER-ID` (consolida N reports en `review.md` y fusiona el YAML). Con estos skills el operador nunca copia y pega prompts ni reports — el intercambio de archivos ocurre vía los paths canónicos bajo `.straymark/audits/`. Ver la sección [Skills](#skills) más abajo. El CLI sigue siendo la única fuente de verdad — los skills solo añaden UX inline.

> **Fusión que reconoce el placeholder *(fw-4.16.0+, Issue #156).*** Desde `fw-4.16.0`, un `straymark charter close` interactivo escribe un placeholder `external_audit: []` bajo `charter_telemetry:`. `--merge-into` ahora REEMPLAZA ese placeholder en su sitio; solo un array `external_audit:` no vacío sigue activando la protección contra re-auditoría (anti-duplicados). El ciclo de auditoría post-close (`/straymark-audit-review`) no requiere editar YAML a mano.

#### `straymark charter refresh-suggest <módulo> [--threshold N] [--path <dir>]`

*Disponible desde **cli-3.14.0** + **fw-4.16.0**. Hace operativo el Patrón 1 de `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` (Issue [#156](https://github.com/StrangeDaysTech/straymark/issues/156)).*

Heurística de solo lectura que recomienda un PR de refresh de SpecKit previo a la declaración del siguiente Charter de un módulo con varios Charters. Lee los archivos `.telemetry.yaml` de los Charters cerrados cuyo `charter_id` contiene el nombre del módulo (subcadena, sin distinguir mayúsculas), toma los 3 más recientes por `closed_at`, calcula la media móvil de `agent_quality.r_n_plus_one_emergent_count` y la compara con un umbral (6 por defecto).

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `<módulo>` | — | Nombre del módulo a buscar (p. ej. `commshub` coincide con `CHARTER-18-commshub-us5-...`). Obligatorio. |
| `--threshold N` | `6` | Reemplaza el umbral de la media móvil que dispara la recomendación. **El flag es la única vía para cambiarlo en v0.2** — aún no hay un campo en `config.yml` para este umbral (la heurística viene de Sentinel; el ajuste se hace en cada invocación hasta que un segundo adoptante valide un default para todo el proyecto). |
| `--path <dir>` | `.` | Directorio del proyecto |

**El código de salida es 0** sea cual sea la recomendación: es informativo, nunca un gate de CI. Solo es 1 cuando el comando no puede ejecutarse, por ejemplo porque StrayMark no está instalado. La salida es una tabla de los Charters encontrados (con los 3 de la ventana móvil resaltados) y una recomendación: refresh-now, refresh-not-needed o insufficient-data.

**Ejemplo:**

```bash
$ straymark charter refresh-suggest commshub

  Closed Charters matched (window: top 3 by closed_at)

    charter_id                              closed_at      R<N+1>  telemetry
    ----------                              ----------     ------  ---------
  ● CHARTER-18-commshub-us5-cloud-tasks…    2026-05-15          9  18-commshub-us5-….telemetry.yaml
  ● CHARTER-17-commshub-us4-templating      2026-05-10          8  17-commshub-us4-….telemetry.yaml
  ● CHARTER-16-commshub-us3-routing         2026-05-04          7  16-commshub-us3-….telemetry.yaml
    CHARTER-13-commshub-us1-foundation      2026-04-18          5  13-commshub-us1-….telemetry.yaml

  Heuristic
    Chain length (closed Charters in window): 3
    Threshold for rolling mean:               > 6
    Rolling mean of agent_quality.r_n_plus_one_emergent_count: 8.00

  ▶ Recommend a pre-declare SpecKit refresh for `commshub` before the next Charter.
    See .straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md Pattern 1 for mechanics.
    Telemetry slot: `charter_telemetry.pre_declare_refresh` in the next Charter.
```

#### `straymark charter amend <CHARTER-ID> --trigger <kind> --ailog-title <título> [--findings-closed N] [--merge-into <PATH>] [--path <dir>]`

*Disponible desde **cli-3.14.0** + **fw-4.16.0**. Hace operativo el Patrón 2 de `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` (Issue [#156](https://github.com/StrangeDaysTech/straymark/issues/156)).*

Prepara una enmienda post-close Batch N.4 para un Charter ya cerrado cuando los hallazgos de una auditoría externa, un incidente de producción o una implementación diferida justifican una corrección de código acotada en la misma rama de ejecución (sin Charter nuevo, sin rama desde `main`).

El comando **NO** toca git. Prepara tres artefactos para que el operador haga commit cuando quiera:

1. **Un AILOG nuevo (stub)** en `.straymark/07-ai-audit/agent-logs/AILOG-YYYY-MM-DD-NNN-<slug>.md` con `risk_level: high`, `review_required: true` y un campo `amends:` que enlaza al AILOG previo más reciente que menciona el Charter.
2. **Una subsección `## Historical correction (YYYY-MM-DD)`** añadida a ese AILOG previo, que apunta al id nuevo y registra el disparador.
3. **Un bloque YAML `post_close_amendment:` ya generado**, impreso en stdout para pegarlo a mano o fusionado directamente en el YAML de telemetría del Charter con `--merge-into`.

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `<CHARTER-ID>` | — | Mismas reglas de resolución que `charter status`. El Charter DEBE estar en `status: closed`. |
| `--trigger <kind>` | — | Obligatorio. Uno de `external_audit`, `production_incident`, `deferred_implementation`. |
| `--ailog-title <título>` | — | Obligatorio. Define el slug del nombre de archivo del AILOG nuevo y su encabezado en el cuerpo. |
| `--findings-closed N` | `0` | Número de hallazgos de auditoría que cierra la enmienda. Llena el campo `post_close_amendment.findings_closed`. |
| `--merge-into <PATH>` | — | Opcional. Escribe el bloque `post_close_amendment:` directamente en el YAML de telemetría en `<PATH>` en lugar de imprimirlo. Se niega a sobrescribir un bloque que ya tiene datos. |
| `--path <dir>` | `.` | Directorio del proyecto |

**Límite de uso:** el patrón de enmienda aplica solo cuando (a) la corrección cabe en **un único PR cohesivo** (~< 25 archivos, sin reabrir la arquitectura), (b) el disparador sin remediar deja sin cumplir, de forma material, el criterio de cierre del Charter, y (c) los hallazgos son Critical o High (para `external_audit`). Las correcciones mayores justifican un Charter nuevo — el CLI no impone estos límites, pero el Patrón 2 de `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` los hace explícitos.

**Ejemplo:**

```bash
$ straymark charter amend CHARTER-18 \
    --trigger external_audit \
    --findings-closed 5 \
    --ailog-title "post-close DI wiring + retry header" \
    --merge-into .straymark/charters/18-commshub-us5.telemetry.yaml

  ✔ Appended `## Historical correction (2026-05-15)` to .straymark/07-ai-audit/agent-logs/AILOG-2026-05-14-049-original.md
  ✔ Created new AILOG at .straymark/07-ai-audit/agent-logs/AILOG-2026-05-15-050-post-close-di-wiring-retry-header.md
  ✔ Merged `post_close_amendment:` block into .straymark/charters/18-commshub-us5.telemetry.yaml

  Next: review the new AILOG, edit it with concrete details, then commit
  on the original execute branch (do NOT branch off main).
```

---
### `straymark followups <subcommand>` *(cli-3.19.0+)*

Gestiona el **registro del backlog de follow-ups** (`.straymark/follow-ups-backlog.md`) — el artefacto de primera clase que agrega las entradas `§Follow-ups` y `R<N> (new, not in Charter)` a través de los AILOGs. Schema: `.straymark/schemas/follow-ups-backlog.schema.v1.json` (v1 experimental). Convención: `FOLLOW-UPS-BACKLOG-PATTERN.md` y `STRAYMARK.md §16`; directivas de agente distribuidas en `AGENT-RULES.md §13`.

El parsing es **tolerante**: los registros v0 (pre-fw-4.21.0) se leen sin errores; el primer comando de escritura (`drift --apply` — incluso sin nada que extraer, cli-3.20.0+ —, `recount` o `promote`) los actualiza a v1 in place, de forma no destructiva. Los contadores `total_*` del frontmatter son **propiedad del CLI** — se recalculan en cada escritura; nunca los edites a mano.

- `straymark followups list` — enumera las entradas *(cli-3.19.0+)*
- `straymark followups status` — pulso del registro / detalle de una entrada *(cli-3.19.0+)*
- `straymark followups drift` — sincroniza el registro con los AILOGs (reemplazo nativo del `check-followups-drift.sh` adopter-side, ya deprecado) *(cli-3.19.0+)*
- `straymark followups recount` — recalcula los contadores propiedad del CLI tras una sesión de triage manual *(cli-3.20.0+)*
- `straymark followups promote` — eleva una entrada a un documento TDE *(cli-3.19.0+)*
- `straymark followups verify` — re-verifica la premisa de una hipótesis fechada en tiempo de ejecución *(cli-3.37.0+)*
- `straymark followups note` — añade una anotación fechada a los `Notes` de una entrada *(cli-3.39.0+)*
- `straymark followups set-status` — cambia el status de una entrada y recalcula los contadores en un solo paso *(cli-3.39.0+)*
- `straymark followups new` — crea una entrada declarada **ex-ante**, en el momento de declarar el Charter *(cli-3.39.0+)*
- `straymark followups declare` — declara la clasificación de trabajo de una entrada (`Work verb` / `Design provenance`, Baton #332) *(cli-3.49.0+)*
- `straymark followups merge-driver` — merge driver de git que resuelve los conflictos del registro de forma estructural (#391) *(cli-3.41.0+)*
- `straymark followups install-merge-driver` — conecta ese driver en este clon *(cli-3.44.0+)*

#### `straymark followups list [--bucket <name>] [--status <s>] [--severity <s>] [--label <tag>] [path]`

Tabla de entradas: id FU, status, severidad, bucket, destino, descripción. Las advertencias de parsing (encabezados `### FU-` malformados) van a stderr sin hacer fallar el comando.

| Flag | Default | Descripción |
|------|---------|-------------|
| `--bucket <name>` | — | Filtra por bucket: `ready`, `time-triggered`, `charter-triggered`, `phase-blocked`, `operational` |
| `--status <s>` | — | Filtra por status: `open`, `in-progress`, `suspected-closed`, `closed`, `superseded`, `promoted` |
| `--severity <s>` | — | Filtra por severidad: `normal`, `blocking` |
| `--label <tag>` | — | Filtra por etiqueta (match exacto case-insensitive sobre una sola etiqueta) |

Un bucket o status que no existe da una tabla vacía, no un error. Revisa la ortografía si esperabas resultados.

```bash
$ straymark followups list --severity blocking
  FU      STATUS  SEV       BUCKET  DEST          DESCRIPTION
  FU-010  open    blocking  ready   mini-charter  Harden staging probe
```

#### `straymark followups status [FU-NNN] [--path <dir>]`

Sin un id: el pulso del registro — contadores **recalculados al vuelo** a partir de los status reales de las entradas (fiables incluso cuando el frontmatter del archivo está obsoleto; la divergencia se señala), desglose de entradas `open` por bucket, alertas de `blocking` y `suspected-closed`, validación de schema advisory. Con un id: el detalle completo de los campos de la entrada.

#### `straymark followups drift [--apply] [--scan-all] [--range <REV..REV>] [--path <dir>]`

Detecta los AILOGs cuyo contenido de follow-ups aún no se ha extraído al registro. El drift se detecta **por follow-up**: cada AILOG del escaneo se vuelve a leer y cada entrada se compara con el registro por su contenido. También se encuentran los follow-ups añadidos más tarde a un AILOG que ya se había extraído.

| Flag | Default | Descripción |
|------|---------|-------------|
| *(default)* | — | Escanea los AILOGs cambiados en el working tree o en `origin/main..HEAD` (fallback `origin/master..HEAD`, luego `HEAD~1..HEAD` con una advertencia). Avisa + **exit 1** ante drift. |
| `--apply` | off | Extrae las entradas faltantes a `## Bucket: ready` con ids `FU-NNN` auto-numerados, añade los ids de los AILOGs a `fully_extracted_ailogs`, **recalcula los contadores**, y actualiza los registros v0 a v1 in place. Siembra el registro desde el template del framework cuando no existe. Desde cli-3.20.0 los contadores se recalculan **incluso cuando no hay nada que extraer** (#222 Finding 1). Las entradas cuyo **título** ya existe en el registro se omiten (#391) — los ids son posicionales y se renumeran al regenerar, así que el título es la identidad estable; esto evita que una declaración que cambió de sección genere una entrada duplicada `open` que opaque el status del operador. Los títulos conservan literalmente los code spans y los guiones bajos dentro de una palabra (`delivery_log`, `COMMSHUB_*`); una negrita inicial de un solo token, como un id local (`**FU-SWEEP-006** — …`), se lee como etiqueta y no como título; y las entradas cuyo título queda reducido a un id se listan como aviso en lugar de un `✓ Extracted` limpio *(cli-3.49.1+, #433)*. |
| `--scan-all` | off | Barre cada AILOG del proyecto en lugar del rango de git. |
| `--range <REV..REV>` | — | Rango de git explícito para el escaneo por defecto. |

**Refinamiento anti-ruido** (issue #214 Signal 1): los bullets cuyo texto del AILOG lleva un marcador de cierre explícito — `closed in-Charter`, `fixed in batch N`, un hash de commit entre backticks, o *(cli-3.20.0+, #222 Finding 2)* un modismo born-resolved (un verbo de cierre `updated`/`corrected`/`remediated`/`resolved`/`fixed`/`closed` seguido de `in this PR` / `in this commit`, p. ej. `updated atomically in this PR`) — se extraen como **`suspected-closed`** en lugar de `open`, así el trabajo ya resuelto deja de contaminar el bucket `ready` como ruido TBD. El operador confirma (→ `closed`) o reabre en el siguiente triage. El vocabulario canónico de modismos está documentado en `FOLLOW-UPS-BACKLOG-PATTERN.md`.

```bash
$ straymark followups drift --scan-all --apply
✓ Extracted 4 entries from 1 AILOG(s) into `## Bucket: ready`.
  ! 1 extracted as suspected-closed (closure marker in source AILOG) — confirm at the next triage.
  Counters recomputed: 3 open / 1 suspected-closed / 0 promoted (total 4).
```

#### `straymark followups recount [--path <dir>]` *(cli-3.20.0+)*

Recalcula los contadores `total_*` propiedad del CLI desde los estados reales de las entradas y reescribe el frontmatter — sin escanear AILOGs, sin extraer y sin tocar entradas. La vía conforme al §13 para reconciliar contadores tras una **sesión de triage manual** (estados cambiados a mano según el ciclo de vida sancionado de Triage/Consumo, sin nada que extraer ni promover — #222 Finding 1, primer adopter externo). Idempotente: una segunda corrida reporta los contadores ya en sync. Actualiza registros v0 a v1 in situ, como todo comando de escritura.

```bash
$ straymark followups recount
✓ Counters recomputed: 0 open / 0 suspected-closed / 2 promoted (total 2).
```

#### `straymark followups promote <FU-NNN> [--title <title>] [--premise-verified] [--path <dir>]`

Automatiza la elevación FU → TDE (`FOLLOW-UPS-BACKLOG-PATTERN.md` §Promotion to TDE): crea el documento TDE desde el template del framework con trazabilidad `promoted_from_followup: FU-NNN`, cambia la entrada a `Status: promoted` con `Destination`/`Promoted to` apuntando al id del TDE, y recalcula los contadores. No interactivo (agent-friendly); la descripción del FU se vuelve el título del TDE salvo que `--title` lo sobreescriba. La priorización y la asignación siguen siendo humanas (`AGENT-RULES.md §3`).

Desde **cli-3.37.0** el comando muestra el `Premise` de la entrada (o los `Notes` si falta) con un recordatorio de re-verificación — un follow-up es una *hipótesis fechada* (§Estatus epistémico), así que vuelve a comprobar su premisa contra el código antes de construir sobre ella. `--premise-verified` registra que lo hiciste, sellando `Verified-at: <hoy>`. El recordatorio es informativo — la promoción procede de cualquier forma.

```bash
$ straymark followups promote FU-010 --premise-verified
✓ FU-010 promoted → TDE-2026-06-04-001
  TDE created: .straymark/06-evolution/technical-debt/TDE-2026-06-04-001-harden-staging-probe.md
  Premise re-verification recorded: Verified-at → 2026-06-04.
```

#### `straymark followups verify [FU-NNN] [--claims] [--premise "..."] [--verified] [--at <YYYY-MM-DD>] [--path <dir>]` *(cli-3.37.0+; `--claims` desde cli-3.47.0)*

Re-verifica la premisa de un follow-up **en tiempo de ejecución** y la registra. Una entrada del registro es una **hipótesis fechada que decae** (`AIDEC-2026-07-18-001`, de #365): su premisa pudo ser falsa en la captura o haberse vuelto obsoleta, y el único bug real es actuar sobre una sin volver a comprobar su premisa. El registro es un buffer especulativo — la captura barata es su valor — así que la verificación pertenece al momento barato (actuar sobre la entrada), no a la captura. Este verbo cubre el caso común de una entrada que se resuelve como una tarea menor y nunca se promueve.

| Flag | Default | Descripción |
|------|---------|-------------|
| `--premise <texto>` | — | Registra o actualiza el `Premise` de la entrada (la suposición a comprobar). Omitido → se muestra la premisa existente. |
| `--verified` | off | Sella `Verified-at`, confirmando que la premisa se volvió a comprobar contra el código. |
| `--at <YYYY-MM-DD>` | hoy | Fecha de verificación. |
| `--claims` *(cli-3.47.0+)* | off | Modo batch (en conflicto con los flags por-entrada): re-deriva contra el árbol las afirmaciones mecánicas de las entradas `open`/`in-progress` — rutas en backticks que ya no existen (`CLAIM-PATH-GONE`), símbolos en backticks ausentes fuera de `.straymark/` (`CLAIM-SYMBOL-GONE`), y afirmaciones «no callers / not wired / unused» cuyo símbolo ahora aparece en ≥2 archivos (`CLAIM-STALE-DEAD`). Con un `FU-NNN` explícito el batch se filtra a esa entrada. **Warn-first** (#419): los hallazgos se imprimen, el exit code queda en 0. |

Sin `--premise`/`--verified` es de **solo lectura** — muestra la premisa y da un recordatorio. El juicio humano queda fuera del CLI: muestra y sella, nunca decide la verdad. `--claims` es grep-tier por diseño (sin AST, cross-stack): alto recall, precisión modesta — de ahí el warn-first.

```bash
$ straymark followups verify FU-016 --premise "yrs tiene una referencia independiente (Yjs)" --verified
✓ FU-016 premise recorded.
✓ FU-016 verified — Verified-at → 2026-06-04.
```

#### `straymark followups note <FU-NNN> "<texto>" [--source <ID>] [--path <dir>]` *(cli-3.39.0+)*

Anexa una anotación fechada a los `Notes` de una entrada en una sola edición validada. Antes de este verbo (#355), registrar que una entrada recibió una mitigación *parcial* — sin cambiar su status — implicaba editar a mano un archivo parseado por el CLI: una edición que puede malformar la entrada y romper `list`/`status`/`drift`, sin nada que registre cuándo se hizo la nota ni qué la motivó.

| Flag | Default | Descripción |
|------|---------|-------------|
| `--source <ID>` | — | El Charter o AILOG que motivó la nota (ej. `CHARTER-04`), registrado junto a la fecha para que la anotación siga siendo atribuible. |

`Notes` es un campo de una sola línea por contrato del parser, así que las anotaciones se **componen** sobre el valor existente en vez de apilarse como bullets nuevos.

```bash
$ straymark followups note FU-002 "Part-a shipped (size cap in the codec); part-b deferred." --source CHARTER-04
✓ FU-002 annotated.
  Notes: Extracted 2026-07-20. · [2026-07-26 · CHARTER-04] Part-a shipped (size cap in the codec); part-b deferred.
```

#### `straymark followups set-status <FU-NNN> <status> [--path <dir>]` *(cli-3.39.0+)*

Cambia el status de una entrada **y** recomputa los contadores CLI-owned en el mismo paso. Cierra la ventana de desincronización que `recount` existe para limpiar (#355): el dos-pasos que reemplaza — editar el bullet `Status` y luego acordarse de `recount` — se desincroniza en cuanto olvidas la segunda mitad, dejando a los contadores mintiendo en silencio sobre el backlog.

Statuses válidos: `open` · `in-progress` · `suspected-closed` · `closed` · `superseded`. Un valor fuera de ese vocabulario se **rechaza**, no se escribe — el parser es indulgente, así que un typo no fallaría: sacaría la entrada de todos los contadores en silencio. `promoted` redirige a `followups promote`, que además escribe el TDE que le da a ese status algo a lo que apuntar.

```bash
$ straymark followups set-status FU-002 closed
✓ FU-002: open → closed
  Counters: 2 open / 0 in-progress / 0 suspected-closed / 1 closed (was 3 / 0 / 0 / 0).
```

#### `straymark followups merge-driver <base> <ours> <theirs>` *(cli-3.41.0+)*

Merge driver de git para `.straymark/follow-ups-backlog.md` (#391). El registro es CLI-owned, así que todo PR paralelo que toca follow-ups genera conflicto en él — y resolverlo tomando un lado y re-ejecutando `drift --apply` **revertía en silencio los cierres del otro lado** (los statuses viven solo en el archivo, y una re-extracción renumera los ids, por lo que ni comparando ids se detecta la pérdida). Conectado como merge driver, el conflicto desaparece: git entrega las tres versiones del archivo a la CLI y el resultado se escribe de vuelta en `ours`.

El merge es **estructural, no textual**: las entradas se emparejan entre lados **por título** (los ids son posicionales y no sobreviven a una regeneración; los títulos sí), y se reconcilian así:

| Situación | Resolución |
|---|---|
| Misma entrada, distinto status | Gana el status de mayor rango (`open` < `in-progress` < `suspected-closed` < `closed`/`superseded`/`promoted`) — un cierre hecho en cualquier lado sobrevive. Desacuerdos del mismo rango conservan `ours` y se reportan por stderr. |
| Entrada solo en `theirs` | Se añade (renumerada si su id colisiona con una entrada de `ours`). |
| Entrada eliminada por `theirs` | Se quita de `ours` salvo que `ours` haya cambiado su status (modificar/eliminar → se conserva + se reporta). |
| `Notes` | Gana `theirs` cuando es una extensión append-only de `ours` (la forma de `followups note`). |
| Frontmatter | `fully_extracted_ailogs` unido, `last_scan` más reciente, contadores recomputados del cuerpo ya mergeado. |

El exit code sigue el contrato de merge-driver de git: `0` = mergeado (conflictos suaves reportados por stderr), distinto de cero = sin resolver (git marca el archivo en conflicto).

**Configuración (una vez por clon) — `straymark followups install-merge-driver [path]` *(cli-3.44.0+)*:**

```bash
straymark followups install-merge-driver
```

Escribe las dos mitades: la línea de `.gitattributes` (commiteable, para que el equipo la herede) y `merge.straymark-followups.driver` en la config git del clon. Es idempotente; si ya hay un binding o un driver configurado de otra forma, no lo toca y lo reporta. `straymark init` ofrece lo mismo como prompt, o acepta `--merge-driver` / `--no-merge-driver` para instalaciones desatendidas.

> **Hace falta en cada clon.** `.git/config` nunca se commitea. Quien reciba la línea de `.gitattributes` sin ejecutar el comando obtiene un conflicto de texto normal, y resolverlo a mano puede revertir cierres. Si git dice `fatal: custom merge driver straymark-followups lacks command line`, el driver está configurado a medias en `.git/config`: ejecuta el comando de nuevo.

El equivalente a mano:

```bash
echo '.straymark/follow-ups-backlog.md merge=straymark-followups' >> .gitattributes
git config merge.straymark-followups.driver 'straymark followups merge-driver %O %A %B'
```

#### `straymark followups new --title <título> --origin <origen> [--bucket <name>] [--status <s>] [--trigger <t>] [--destination <d>] [--cost <c>] [--work-verb <v> [--design-provenance <p>]] [--premise <p>] [--path <dir>]` *(cli-3.39.0+; flags de declaración cli-3.49.0+)*

Crea una entrada cuyo origen es una **declaración de Charter** (ex-ante), antes de que exista ejecución alguna (#360). Las dos rutas de poblado anteriores asumen un origen ex-post: `drift --apply` extrae de los AILOGs, y un diferimiento decidido *en el momento de declarar* — "el job de CI de Redis queda fuera de alcance; registra el hueco de cobertura para que quede diferido, no silenciado" — precede a cualquier AILOG por diseño.

El riesgo que cierra es de corrección, no de ergonomía. A falta de un verbo de creación, el adoptante que lo reportó citó `FU-011` por adelantado en el cuerpo del Charter sin nada que lo reservara; como los ids se acuñan `max(existing) + 1` al extraer, el siguiente `drift --apply` no relacionado le daría `FU-011` a otra entrada, y las citas del Charter apuntarían en silencio al follow-up equivocado. `new` asigna el id de forma atómica y lo imprime, así que cuando el Charter lo cita la entrada ya existe.

| Flag | Default | Descripción |
|------|---------|-------------|
| `--title <título>` | *(obligatorio)* | Título de la entrada — lo primero que ve todo lector posterior. |
| `--origin <origen>` | *(obligatorio)* | El documento que decidió el diferimiento, p. ej. `"CHARTER-06 §Scope"`. Es obligatorio porque el schema v1 exige un origen en cada entrada. |
| `--bucket <name>` | `charter-triggered` | Uno de los cinco buckets canónicos. |
| `--status <s>` | `open` | Status inicial. |
| `--trigger` / `--destination` / `--cost` | `TBD` | Los campos habituales de la entrada; los que no se pasan se escriben como `TBD`, según la convención de la plantilla. |
| `--premise <p>` | — | La suposición sobre la que descansa la entrada, para que actuar sobre ella más tarde requiera solo una comprobación de segundos. |
| `--work-verb <v>` *(cli-3.49.0+)* | — | Clasificación de trabajo declarada: `design` · `implement` · `audit` · `operate`. Omítelo para dejar la entrada sin declarar. Ver `followups declare` más abajo. |
| `--design-provenance <p>` *(cli-3.49.0+)* | — | `new` · `upstream`, solo con `--work-verb implement`. |

La entrada se escribe con `Origin-class: ex-ante-planning` y **sin `Source-hash`**: no hay AILOG que hashear, e inventar uno haría que un `drift --apply` posterior creyera haber extraído algo que nunca vio.

```bash
$ straymark followups new --title "Redis CI job deferred" --origin "CHARTER-06 §Scope" --cost S
✓ FU-012 created in bucket `charter-triggered` (open).
  Counters: 3 open / 0 in-progress / 0 suspected-closed (total 3).

  Next: the id is assigned and written — cite FU-012 in the Charter body now, not a reserved guess.
```

#### `straymark followups declare <FU-NNN> --work-verb <v> [--design-provenance <p>] [--path <dir>]` *(cli-3.49.0+)*

Escribe la **clasificación de trabajo declarada** de una entrada existente: las líneas `Work verb` / `Design provenance` que lee el router de Baton (#332). Antes ningún verbo podía escribirlas. `new` no tenía flags para ellas, `note` solo añade a `Notes` (que Baton no lee) y `drift --apply` extrae sin ellas. Un adoptante que respetaba "nunca edites una entrada a mano" no tenía, por tanto, una vía soportada para declarar un follow-up (#432).

- **Vocabulario validado.** `--work-verb` acepta `design` · `implement` · `audit` · `operate`. `--design-provenance` acepta `new` · `upstream` y solo se admite con `implement`: indica si el diseño que se implementa es nuevo o ya se decidió aguas arriba, y `upstream` se rutea como trabajo mecánico. Una entrada inválida se rechaza y no se escribe nada.
- **Se escribe como unidad.** Ambas líneas se reemplazan juntas, donde estaban o, si no, justo después de `Cost`, como en la plantilla. Omitir `--design-provenance` **elimina** una procedencia anterior, para que nunca quede una obsoleta emparejada con un verbo nuevo. Volver a declarar el mismo valor no hace nada.
- Los contadores no cambian, pero la escritura pasa por la misma ruta de recálculo que los demás verbos.

```bash
$ straymark followups declare FU-012 --work-verb implement --design-provenance new
✓ FU-012: undeclared → implement / new
```

`straymark followups status FU-NNN` muestra la declaración. `straymark validate` sigue avisando (de forma consultiva) ante un valor fuera del vocabulario. Desde cli-3.49.0 ignora el ejemplo de formato comentado del registro (#431).

> **`note`, `set-status`, `new` y `declare` se niegan a escribir un registro con avisos de parseo.** Una edición quirúrgica contra una estructura mal leída puede corromper entradas vecinas, así que primero hay que arreglar la entrada malformada. `recount` sigue siendo la vía de escape para una sesión de triage manual masivo — y la comprobación idempotente de que estos verbos hicieron bien la aritmética.

---

### `straymark compliance [path] [--standard <nombre>] [--region <nombre>] [--all] [--output <formato>]`

Verifica el cumplimiento regulatorio. Por defecto evalúa los estándares cuya región esté en `regional_scope` de `.straymark/config.yml` (default `[global, eu]`). Se añaden seis frameworks chinos cuando `china` está en `regional_scope`. `--standard`, `--region` y `--all` ejecutan lo que pidas, sea cual sea el scope.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |
| `--standard` | — | Verificar estándar específico: `eu-ai-act`, `iso-42001`, `nist-ai-rmf`, `china-tc260`, `china-pipl`, `china-gb45438`, `china-cac`, `china-gb45652`, `china-csl` |
| `--region` | — | Ejecutar todos los estándares de una región: `global`, `eu`, `china`, o `all` |
| `--all` | — | Verificar todos los estándares, sin importar `regional_scope` |
| `--output` | `text` | Formato de salida: `text`, `markdown`, o `json` |

Precedencia: `--standard` > `--all` > `--region` > el `regional_scope` del proyecto.

**Qué verifica:**

Global / UE:

- **EU AI Act**: clasificación de riesgo, vínculo con la revisión ética, existencia de DPIA, reporte de incidentes
- **ISO/IEC 42001**: política de gobernanza, planificación de riesgos (ETH), documentación de operaciones (AILOG/AIDEC), cobertura del Anexo A
- **NIST AI RMF**: MAP (AILOG), MEASURE (TES), MANAGE (ETH/INC), GOVERN (política + ADR), cobertura de riesgos de GenAI (12 categorías de NIST 600-1)

China:

- **TC260 v2.0**: existe un TC260RA; los niveles high/very-high/extremely-severe requieren revisión; los tres criterios de graduación (escenario × inteligencia × escala) están completos
- **PIPL**: existe una PIPIA cuando `pipl_applicable`; los documentos con datos sensibles la enlazan; la transferencia transfronteriza está documentada; retención ≥ 3 años según el Art. 56
- **GB 45438**: existe un AILABEL para contenido generativo; las dos vías de etiquetado, explícita e implícita, están declaradas; los campos de metadatos obligatorios están completos
- **CAC Algorithm Filing**: existe un CACFILE cuando es requerido; `cac_filing_status` explícito; `cac_filing_number` completo cuando el estado es `*_approved`
- **GB/T 45652**: SBOM y MCARD declaran el cumplimiento de seguridad de los datos de entrenamiento
- **CSL 2026**: cada INC tiene `csl_severity_level`; las horas de plazo son coherentes con la severidad (1h ↔ particularly_serious, 4h ↔ relatively_major); post-mortem de 30 días documentado para incidentes major+

**Ejemplos:**

```bash
# Default: solo los estándares cuya región esté en regional_scope
$ straymark compliance
  StrayMark Compliance
  /home/user/my-project
  12 document(s) analyzed

  ■ EU AI Act 88%
    ✓ [EU-001] AI systems have EU AI Act risk classification
    ~ [EU-002] High-risk AI systems have ethical review (ETH) linked
    ✓ [EU-003] Data Protection Impact Assessment (DPIA) exists where required
    ✓ [EU-004] Incident reporting compliant with EU AI Act Art. 73

  ■ ISO/IEC 42001 100%
    ✓ [ISO-001] AI Governance Policy exists (Clauses 4-5)
    ...

  ■ NIST AI RMF 90%
    ...
    ~ [NIST-GENAI-001] GenAI risk coverage — NIST AI 600-1 (4/12 categories)

  Overall compliance: 93%

# Solo los seis frameworks chinos
$ straymark compliance --region china
  ■ China TC260 v2.0 50%
    ✓ [TC260-001] At least one TC260 Risk Assessment (TC260RA) is present
    ~ [TC260-002] High / very-high / extremely-severe TC260 levels mandate review
    ✗ [TC260-003] TC260RA documents specify scenario × intelligence × scale

  ■ China PIPL 100%
    ✓ [PIPL-001] PIPIA exists when pipl_applicable is true
    ✓ [PIPL-002] Documents handling sensitive personal info link to a PIPIA
    ✓ [PIPL-003] Cross-border personal info transfer is documented in a PIPIA
    ✓ [PIPL-004] PIPIA retention is ≥ 3 years per PIPL Art. 56

  ■ China GB 45438 ...
  ■ China CAC Algorithm Filing ...
  ■ China GB/T 45652 ...
  ■ China CSL 2026 ...

# Un solo framework chino
$ straymark compliance --standard china-pipl --output json
[{"standard":"ChinaPipl","standard_label":"China PIPL","checks":[...],"score":100.0}]

# Forzar todos los estándares, ignorando regional_scope
$ straymark compliance --all
```

> **Nota de activación**: un `straymark compliance` a secas evalúa los frameworks chinos solo cuando `china` está en el scope. Añádelo en `.straymark/config.yml`:
>
> ```yaml
> regional_scope:
>   - global
>   - eu
>   - china
> ```
>
> Usa `--standard china-*` o `--region china` para ejecutarlos puntualmente aunque no estén en el scope. Consulta la guía `CHINA-REGULATORY-FRAMEWORK.md`, instalada en `.straymark/00-governance/`.

---

### `straymark metrics [path] [--period <periodo>] [--output <formato>]`

Muestra métricas de gobernanza y estadísticas de documentación.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |
| `--period` | `last-30-days` | Período: `last-7-days`, `last-30-days`, `last-90-days`, o `all` |
| `--output` | `text` | Formato de salida: `text`, `markdown`, o `json` |

**Métricas incluidas:**

- Conteo de documentos por tipo dentro del período
- Tasa de cumplimiento de revisiones: % de documentos `review_required` con un `review_outcome` registrado *(desde cli-3.50.0; antes era la cifra por estado de más abajo)*
- Resultados registrados *(cli-3.50.0+)*: cuántos de esos documentos llevan cada `review_outcome`
- Los mismos documentos **por estado**: % que llegó a `accepted`/`superseded`
- Distribución de riesgo (low/medium/high/critical)
- Actividad por agente (documentos por agente)
- Tendencias vs período anterior (↑/↓/→)

**Ejemplo:**

```bash
$ straymark metrics --period last-30-days
  StrayMark Metrics
  /home/user/my-project
  Period: Last 30 days — 2026-02-25 to 2026-03-27

  Documents by Type
     AILOG   8 ████████
       ETH   3 ███
       ADR   2 ██
       INC   1 █

  Summary
    → Total documents: 14
    → Review compliance: 60% (3/5 with a recorded review outcome)
    → Recorded outcomes: 2 approved, 0 revisions requested, 1 rejected, 2 missing
    → By document status: 80% (4/5 accepted or superseded)

  Risk Distribution
          low 8
       medium 4
         high 2

  Agent Activity
    claude-code 10
    antigravity 4

  Trends
    ↑ Total documents 14 (was 9)
    ↑ Reviews completed (by status) 4 (was 2)
    → High/critical risk 2 (was 2)
    ↑ Reviews with a recorded outcome 3 (was 1)
```

**Cómo leer las cifras de revisión** *(cli-3.50.0+, #444)*:

- **La tasa cuenta revisiones registradas.** Mira el último `review_outcome` del frontmatter, que es la señal de cierre que define `DOCUMENTATION-POLICY.md` y la que usa `validate --check-pending-reviews`. Cuenta cualquiera de los tres resultados, no solo `approved`.
- **La cifra por estado responde a otra pregunta.** Un documento puede estar `accepted` sin ninguna revisión registrada: los AILOG y AIDEC nacen en `accepted`. Esta cifra era la principal hasta cli-3.50.0, así que la tasa bajará al actualizar si hubo revisiones que no se registraron. `straymark approve` las registra.
- **Los resultados son un resumen de metadatos.** No verifican quién firmó. Cada documento cuenta una vez, por su resultado actual; las rondas anteriores que conserva `## Approval` no se cuentan.
- **No tener nada que revisar no es un 100 %.** Cuando ningún documento del período requiere revisión, las salidas de texto y Markdown muestran `N/A — no reviews required`. Un `0%` significa que hay revisiones requeridas y ninguna está registrada.

**En JSON no cambia nada de lo existente.** `review_compliance.reviewed`, `review_compliance.rate` y la tendencia «Reviews completed» siguen siendo las cifras **por estado**. Se añaden tres cosas:

- `review_compliance.outcomes`: `approved`, `revisions_requested`, `rejected`, `missing` y `unrecognized` (un valor fuera de los tres permitidos, que no cuenta como revisión). Los cinco suman `total_requiring_review`.
- `review_compliance.outcome_rate`: la tasa principal, o `null` cuando nada requiere revisión. **`rate` sigue siendo `100.0` en ese caso**, así que comprueba el denominador antes de mostrarlo.
- Una última entrada en `trends`, «Reviews with a recorded outcome».

---

### `straymark analyze [path]... [--threshold <N>] [--output <formato>] [--top <N>]`

Analiza la complejidad del código fuente usando métricas cognitivas y ciclomáticas, impulsado por [arborist-metrics](https://crates.io/crates/arborist-metrics).

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Archivos o directorios a analizar, uno o más *(varios paths, y archivos sueltos, desde cli-3.51.0)* |
| `--threshold` | `8` (o desde config) | Umbral de complejidad cognitiva |
| `--output` | `text` | Formato de salida: `text`, `json` o `markdown` |
| `--top` | — | Mostrar solo las N funciones más complejas |

**Lenguajes soportados:** Rust, Python, JavaScript, TypeScript, Java, Go, C, C++, C#, PHP, Kotlin, Swift

**Paths** *(cli-3.51.0+)*. Los archivos que no son código fuente se omiten con un aviso. Un path que no existe es un error, así que deja los archivos borrados fuera de la lista. Antes de cli-3.51.0, un archivo suelto daba siempre 0 funciones, sin aviso ([issue #456](https://github.com/StrangeDaysTech/straymark/issues/456)).

**Código de salida:** `0` aunque haya funciones por encima del umbral. Para hacer fallar un job de CI, lee `summary.above_threshold` del JSON.

**Resolución del umbral:** flag CLI → `.straymark/config.yml` → default (8)

**Configuración** (opcional, en `.straymark/config.yml`):

```yaml
complexity:
  threshold: 8
```

**Ejemplos:**

```bash
# Analizar directorio actual
$ straymark analyze

# Umbral personalizado y top 10
$ straymark analyze --threshold 5 --top 10

# Solo lo que cambiaste, como JSON
$ straymark analyze $(git diff --name-only --diff-filter=d HEAD) --output json

# Analizar un proyecto específico
$ straymark analyze /ruta/al/proyecto
```

**Ejemplo de salida:**

```
  StrayMark Analyze
  /home/user/project
  Threshold: cognitive complexity > 8

  Functions exceeding threshold (3 of 42 total)

    FILE                                     FUNCTION                  LINE  COGN  CYCL  SLOC
    src/parser.rs                            parse_expression            42    18    12    45
    src/compiler.rs                          Compiler::emit             128    15     9    38
    src/eval.rs                              evaluate                    67    12     8    29

  Summary
    → Files analyzed: 12
    → Total functions: 42
    → Above threshold: 3 (7.1%)
    → Max cognitive complexity: 18 (src/parser.rs:parse_expression)
    → Average cognitive complexity: 3.8
```

> **Nota:** Este comando funciona sin `straymark init`. Opera sobre archivos fuente, no documentos StrayMark. La feature `analyze` se puede desactivar en compilación con `--no-default-features`.

> **Trigger de documentación:** los agentes de IA usan `straymark analyze <changed-files> --output json` como método primario para determinar cuándo crear documentos AILOG. Si `summary.above_threshold > 0` en la salida JSON, el agente debe crear un AILOG. Cuando el CLI no está disponible, los agentes recurren a la heurística de >20 líneas de lógica de negocio.

> **Impulsado por arborist-metrics:** el cálculo del factor de complejidad cognitiva y ciclomática se realiza mediante [`arborist-metrics`](https://github.com/StrangeDaysTech/arborist-metrics/) — nuestra librería Rust open source para métricas de código multi-lenguaje, desarrollada también por StrangeDaysTech S.A.S. de C.V. Disponible también de forma standalone en [crates.io](https://crates.io/crates/arborist-metrics).

---

### `straymark analyze declared-vs-wired [path] [--profile <nombre> | --declared-glob … --wired-glob … --declared-pattern … --wired-pattern …] [--show-orphans] [--output <formato>]` *(cli-3.18.0+)*

Marca símbolos declarados que **no tienen contraparte de cableado** del lado de la implementación — el anti-patrón *"declaración de superficie sin cableado"*, subclase 5 (método proxy IPC/RPC client-side vs interfaz del servidor). Cristalizado a partir de la validación N=2 de LNXDrive (hallazgos [#209](https://github.com/StrangeDaysTech/straymark/issues/209)/[#210](https://github.com/StrangeDaysTech/straymark/issues/210)); ver `.straymark/00-governance/POLISH-CHARTER-PATTERN.md`.

Es un **set-difference dirigido por config**, agnóstico de lenguaje/IPC por construcción: provees un lado *declarado* y un lado *cableado* como pares `(glob, regex)`; el **grupo de captura 1** de cada regex es el nombre del símbolo. El comando reporta **D \ W** (declarado pero no cableado) y, con `--show-orphans`, **W \ D** (cableado pero nunca declarado).

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|---------------|---------|-------------|
| `path` | `.` | Directorio objetivo |
| `--profile` | — | Perfil con nombre desde `.straymark/config.yml` (`declared_vs_wired.profiles`). Alternativa a los cuatro flags inline. |
| `--declared-glob` | — | Glob (relativo a `path`) de archivos con declaraciones (proxy/stub/cliente). |
| `--wired-glob` | — | Glob (relativo a `path`) de archivos con implementaciones (interfaz del daemon/servidor). |
| `--declared-pattern` | — | Regex sobre archivos declarados; **grupo de captura 1** = nombre del símbolo. |
| `--wired-pattern` | — | Regex sobre archivos cableados; **grupo de captura 1** = nombre del símbolo. |
| `--show-orphans` | off | Reporta también símbolos cableados pero nunca declarados (`W \ D`). |
| `--output` | `text` | `text`, `json`, o `markdown`. |

Debes pasar **o** `--profile` **o** los cuatro globs/patterns inline.

**Códigos de salida:** `0` limpio (cada símbolo declarado está cableado); `1` al menos un símbolo declarado sin contraparte de cableado (un hallazgo) — apto como compuerta de CI.

**Configuración** (opcional, en `.straymark/config.yml`):

```yaml
declared_vs_wired:
  profiles:
    - name: dbus
      declared_glob: "client/**/*.rs"     # el proxy D-Bus del cliente GTK
      declared_pattern: "fn (\\w+)"
      wired_glob: "daemon/src/interface.rs" # la interfaz implementada del daemon
      wired_pattern: "fn (\\w+)"
```

**Ejemplos:**

```bash
# Inline (puntual)
$ straymark analyze declared-vs-wired \
    --declared-glob "client/**/*.rs" --declared-pattern 'fn (\w+)' \
    --wired-glob "daemon/**/*.rs"    --wired-pattern 'fn (\w+)'

# Perfil con nombre (commiteado una vez), JSON para CI
$ straymark analyze declared-vs-wired --profile dbus --output json
```

**Ejemplo de salida:**

```
  StrayMark Analyze — declared-vs-wired
  /home/user/project
  Profile: dbus   Symbols: 12 declared / 11 wired

  ✗ 1 declared symbol(s) with NO wiring counterpart:
    - complete_auth_with_tokens  (client/src/proxy.rs)

  → a declared surface with no implementation is the "surface declaration
    without wiring" anti-pattern (POLISH-CHARTER-PATTERN.md sub-class 5).
```

> **Alcance v0:** esta es la verificación cross-stack mecánicamente tratable (subclase 5). Las variantes basadas en AST de las subclases 1–4 (docs de env-var, instrumentos métricos, embeds HTML, marcadores de ruta pública) y las verificaciones runtime dinámicas siguen siendo project-local — ver las Preguntas abiertas del doc del patrón.

---

### `straymark audit [path] [--from <fecha>] [--to <fecha>] [--system <nombre>] [--output <formato>]`

Genera reportes de trazas de auditoría con línea temporal, mapa de trazabilidad y resumen de cumplimiento.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|----------------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |
| `--from` | — | Fecha de inicio del período (YYYY-MM-DD) |
| `--to` | — | Fecha de fin del período (YYYY-MM-DD) |
| `--system` | — | Filtrar por nombre de sistema/componente (busca en tags y título) |
| `--output` | `text` | Formato de salida: `text`, `markdown`, `json`, o `html` |

**El reporte incluye:**

- Línea temporal cronológica de todos los documentos con tipo, título, agente y nivel de riesgo
- Mapa de trazabilidad con las cadenas de relaciones entre documentos (p. ej., REQ → ADR → AILOG → TES)
- Distribución de riesgo (low/medium/high/critical)
- Resumen de cumplimiento (puntuaciones de EU AI Act, ISO 42001, NIST AI RMF)

**Formatos de salida:**

| Formato | Caso de uso |
|---------|------------|
| `text` | Revisión en terminal (coloreado, formateado) |
| `markdown` | Incluir en PRs, wikis o reportes |
| `json` | Integración con herramientas externas |
| `html` | Reportes independientes con tablas estilizadas y gráfico SVG de riesgo |

**Ejemplos:**

```bash
# Reporte de auditoría completo
$ straymark audit

# Auditoría del Q1 de 2026
$ straymark audit --from 2026-01-01 --to 2026-03-31

# Auditoría filtrada por sistema
$ straymark audit --system auth-service

# Generar un reporte HTML
$ straymark audit --from 2026-01-01 --to 2026-03-31 --output html > audit-q1.html

# Generar Markdown para un PR
$ straymark audit --output markdown
```

---

### `straymark explore [path]`

Explora y lee la documentación de StrayMark interactivamente en una interfaz de terminal (TUI).

**Argumentos:**

| Argumento | Default | Descripción |
|-----------|---------|-------------|
| `path` | `.` (directorio actual) | Directorio del proyecto |

**Flags:**

| Flag | Default | Descripción |
|------|---------|-------------|
| `--lang <código>` | resuelto desde el proyecto (ver abajo) | Idioma del shell del TUI y los docs de gobernanza del framework (`en`, `es`, `zh-CN`). Cae silenciosamente al inglés si falta la traducción. |

**Orden de resolución del idioma** (desde cli-3.5.2):

1. Flag `--lang <código>`, cuando se especifica
2. Campo `language` en `.straymark/config.yml`, cuando el archivo existe (un valor explícito — incluso `language: en` — se respeta como una decisión deliberada del usuario)
3. Variables de entorno `$LC_ALL` / `$LANG`, mapeadas a un idioma soportado (p.ej., `zh_CN.UTF-8` → `zh-CN`, `es_MX.UTF-8` → `es`). Chino tradicional (`zh_TW` / `zh_HK`) y otros locales no soportados pasan al siguiente fallback.
4. `en`

**Características:**

- Layout de dos paneles: árbol de navegación + visor de documentos
- Panel de metadatos con estado, confianza, riesgo, tags y enlaces relacionados
- Renderizado de Markdown con colores, tablas, bloques de código e indentación por niveles
- Navegación entre documentos relacionados mediante hipervínculos
- Búsqueda por nombre de archivo, título, tags o fecha
- Modo pantalla completa, con `j` / `k` como teclas alternas para `↓` / `↑`
- Consciente de localización: los docs del framework (`QUICK-REFERENCE`, `AGENT-RULES`, guías regulatorias de China, etc.) se sirven en el idioma definido por `language` en `.straymark/config.yml` o por `--lang`

**Atajos de teclado:**

| Tecla | Acción |
|-------|--------|
| `↑↓` / `j/k` | Navegar / Scroll |
| `Enter` | Expandir grupo / Abrir documento |
| `Tab` | Ciclar paneles: Navegación → Metadatos → Documento |
| `f` | Pantalla completa del documento |
| `/` | Buscar |
| `L` | Cambiar idioma de la interfaz (`en → es → zh-CN`) |
| `Esc` | Volver / Colapsar / Limpiar búsqueda |
| `?` | Popup de ayuda con todos los atajos |
| `q` | Salir |

**Ejemplos:**

```bash
$ straymark explore                       # usa config.language (default en)
$ straymark explore --lang zh-CN          # navegar docs del framework en chino simplificado
$ straymark explore --lang es             # override de sesión a español
```

> **Nota:** El comando `explore` requiere la feature `tui` (habilitada por defecto). Para compilar sin ella: `cargo build --no-default-features`.

---

### `straymark about`

Muestra información de versión, autoría y licencia.

**Ejemplo:**

```bash
$ straymark about
  StrayMark CLI cli-3.50.0
  Framework: fw-4.45.1
  Install: prebuilt binary (GitHub Releases)
  CLI for StrayMark — the cognitive discipline your AI-assisted projects need

  Author:  Strange Days Tech, S.A.S.
  License: MIT
  Repo:    https://github.com/StrangeDaysTech/straymark
  Web:     https://strangedays.tech
```

---

### `straymark architecture <generate|sync|validate>` *(cli-3.25.0+, EXPERIMENTAL)*

Crea y mantén el **modelo de arquitectura** que alimenta la vista del Plan de Arquitectura de Loom (Spec 002): un `model.yml` semántico (componentes → globs de archivos + capas + enlaces) emparejado con un plano `plan.drawio`, vinculados por un `component_id` estable (la separación BIM "modelo vs dibujo"). La proyección textual sobre este modelo es `straymark status --where`; la superposición visual es Loom (A2).

> ⚠️ **EXPERIMENTAL (Loom v0).** El esquema del modelo, las convenciones de DrawIO y la superficie de comandos pueden cambiar sin ciclo de deprecación. Los tres subcomandos operan sobre `.straymark/architecture/` por defecto; `--out <dir>` lo sobrescribe.

**`straymark architecture generate [path] [--force] [--out <dir>]`** — escribe un primer borrador de `model.yml` + `plan.drawio` minando la estructura de tu base de código (un componente por directorio de fuentes, glob `dir/**`) enriquecido con señal de ADRs (los diagramas C4 Mermaid + las tablas "Affected Components" mejoran las etiquetas y añaden enlaces). El minador desciende por directorios *contenedores* (`internal/`, `src/`, `pkg/`, `lib/`, `app/`, `modules/`, …) para que un árbol como `internal/modules/<x>` se desglose en componentes reales en vez de un solo bloque, y omite el *andamiaje* de build (`src/main/java`, `src/main/kotlin`, …) para que un módulo Maven/Gradle se atribuya a su directorio de módulo en lugar de colapsar en un único cajón `main`. Los componentes aterrizan en una capa `unassigned` de relleno y las etapas 00–09 de `.straymark` siembran la lista de capas — luego refinas a mano (reasignar/renombrar capas, ajustar globs, añadir enlaces). `--force` sobrescribe los artefactos existentes.

> **Ajustar el escaneo a tu stack (`config.yml`).** El seed es consciente de lenguaje y estructura de fábrica, pero puedes extenderlo para ecosistemas no predeterminados mediante una sección `architecture:` en `.straymark/config.yml`. Las listas son **aditivas** — extienden los valores por defecto integrados, nunca los reemplazan:
>
> ```yaml
> architecture:
>   source_extensions:   [rb, ex, exs, gleam]   # añade lenguajes que el seed debe contar
>   container_dirs:      [services, domains]     # dirs extra por los que descender
>   scaffolding_prefixes: [src/main/java]        # andamiaje de build extra a omitir (defaults Maven/Gradle incluidos)
>   excluded_dirs:       [generated]             # dirs extra a omitir
> ```
>
> El overlay de estado en sí (matching glob → archivo) ya es agnóstico al lenguaje; esto solo da forma al seed generado.

**`straymark architecture sync [path] [--out <dir>] [--apply]`** — reconciliación **append-only** (solo-añadir): detecta nuevos directorios de fuentes de nivel superior / componentes de ADRs todavía no cubiertos por el modelo y los añade a `model.yml` + `plan.drawio`, sin **nunca** pisar las ediciones humanas ni la geometría de DrawIO. Dry-run por defecto; `--apply` escribe.

**`straymark architecture validate [path] [--out <dir>] [--output <text|json|markdown>]`** — reporta señales de integridad modelo↔plan: **undrawn** (componente sin celda de DrawIO), **unmodeled** (una celda de DrawIO ausente del modelo), **empty** (globs que no coinciden con ningún archivo en disco). **Sale con 1** cuando se encuentra cualquier señal (gestionable en CI). Degrada a solo-cobertura-de-globs cuando `plan.drawio` está ausente.

| Subcomando | Flags clave | ¿Escribe? |
|---|---|---|
| `generate` | `--force`, `--out` | Sí (rehúsa sobrescribir sin `--force`) |
| `sync` | `--apply`, `--out` | Solo con `--apply` (append-only) |
| `validate` | `--output`, `--out` | No (solo-lectura; sale con 1 ante cualquier señal) |

**Ejemplo:**

```bash
$ straymark architecture generate
✓ Wrote .straymark/architecture/model.yml (4 components, 9 layers)
✓ Wrote .straymark/architecture/plan.drawio
→ Mined 3 ADRs: 2 labels improved, 1 link added.
→ Refine by hand: reassign components from `unassigned` to real layers, then open the plan in DrawIO.

$ straymark architecture validate
✓ Architecture model is consistent (4 components).
```

---

### `straymark loom serve [path] [--port <puerto>] [--no-open]` *(cli-3.24.0+, EXPERIMENTAL)*

Lanza **Loom**, el servidor EXPERIMENTAL de visualización del grafo de conocimiento: un dashboard web solo-loopback y de solo lectura que renderiza los documentos StrayMark del proyecto como un grafo de fuerzas en vivo (nodos coloreados por comunidad de Louvain y dimensionados por conectividad; paneles de nodo y de estadísticas del corpus; filtros de metadatos y fechas del lado del servidor; seleccionar un nodo ilumina todo su hilo de relaciones; las ediciones a los archivos `.md` vigilados actualizan el navegador abierto en menos de un segundo).

> ⚠️ **Loom es EXPERIMENTAL (v0).** Su API, su superficie de CLI y su propia existencia pueden cambiar o eliminarse sin ciclo de deprecación. El binario `straymark-loom` **no** viene incluido en el CLI — se descarga bajo demanda de los releases `loom-*` de GitHub en el primer uso y se cachea en `~/.straymark/bin/`. Cada arranque consulta GitHub y descarga una versión más nueva si la hay. Sin conexión, usa la cacheada.

**Argumentos y flags:**

| Argumento/Flag | Default | Descripción |
|---|---|---|
| `path` | `.` (directorio actual) | Directorio del proyecto. Loom vigila su subdirectorio `.straymark/` si existe; si no, el directorio mismo |
| `--port` | `7700` | Puerto en `127.0.0.1` donde servir |
| `--no-open` | off | No abrir el navegador automáticamente |

**Postura de seguridad:** liga exclusivamente a `127.0.0.1` (rehúsa arrancar de otro modo), rechaza headers `Host` no-loopback (anti DNS-rebinding) y nunca escribe en el directorio vigilado.

**Ejemplo:**

```bash
$ straymark loom serve

  ⚠  LOOM IS EXPERIMENTAL (v0)
     Unstable: API, CLI surface, and on-disk layout may change or be
     removed without a deprecation cycle. Loopback-only. Read-only.

ℹ Downloading Loom 0.7.2 (x86_64-unknown-linux-gnu) — first use is opt-in by download
✔ Loom 0.7.2 cached at ~/.straymark/bin/straymark-loom
loom: watching /project/.straymark (142 docs, 318 links)
loom: serving http://127.0.0.1:7700
```

---

## Skills

StrayMark incluye un conjunto de skills (slash commands) para usar dentro de un asistente IA (Claude Code, Antigravity CLI, Codex CLI, Qoder, Qwen Code, Cursor, runtimes de agente genérico). Cada skill se instala en 5 formas paralelas durante `straymark init`:

- `.claude/skills/<skill>/SKILL.md` (Claude — frontmatter con `allowed-tools`)
- `.codex/skills/<skill>/SKILL.md` *(fw-4.19.0+)* (Codex — frontmatter mínimo, solo `name`+`description`; generado desde la variante Claude)
- `.qoder/skills/<skill>/SKILL.md` (Qoder — mismo frontmatter completo que la variante Claude)
- `.qwen/skills/<skill>/SKILL.md` *(fw-4.41.0+)* (Qwen Code — mismo frontmatter completo que la variante Claude)
- `.agent/skills/<skill>/SKILL.md` *(fw-4.42.0+)* (Antigravity CLI `agy` — frontmatter mínimo, generado desde la variante Claude; `.agent/` es una de las raíces de customización de Antigravity)

Claude, Antigravity, Qoder y Qwen Code descubren los skills directamente del árbol del proyecto. **Codex es la excepción: lee los skills solo desde `~/.codex/skills/` (a nivel de usuario)** — ejecuta `straymark install-skills --agent codex` una vez después de `straymark init` (y después de cada actualización del framework) para poblar ese directorio desde `.codex/skills/`. Para Qoder y Qwen Code el comando equivalente (`--agent qoder`, `--agent qwen`) es opcional: copia los skills a `~/.qoder/skills/` o `~/.qwen/skills/` para tenerlos también fuera de este proyecto.

| Skill | Propósito | Archivos producidos |
|---|---|---|
| `/straymark-status` | Verificar cumplimiento de documentación para cambios recientes. | ninguno (read-only) |
| `/straymark-new` | Crear cualquier tipo de documento interactivamente. Sugiere el más adecuado al contexto. | `.straymark/<dir-tipo>/<TIPO>-YYYY-MM-DD-NNN-*.md` |
| `/straymark-ailog` | Atajo de creación rápida de AILOG. | `.straymark/07-ai-audit/agent-logs/AILOG-*.md` |
| `/straymark-aidec` | Atajo de creación rápida de AIDEC. | `.straymark/07-ai-audit/decisions/AIDEC-*.md` |
| `/straymark-adr` | Atajo de creación rápida de ADR. | `.straymark/02-design/decisions/ADR-*.md` |
| `/straymark-mcard` | Flujo interactivo de creación de Model Card. | `.straymark/09-ai-models/MCARD-*.md` |
| `/straymark-sec` | Flujo interactivo SEC (security assessment). | `.straymark/08-security/SEC-*.md` |
| `/straymark-charter-new` *(fw-4.12.0+)* | Andamiar un Charter — unidad de trabajo declarativa ex-ante. Envuelve `straymark charter new` (derivación de slug, numeración secuencial, sustitución de plantilla); el skill conduce la selección de origen/esfuerzo y la disciplina de reconocimiento-antes-de-declarar. | `.straymark/charters/NN-slug.md` |
| `/straymark-followups` *(fw-4.22.0+)* | Mantener el registry de follow-ups (`AGENT-RULES.md §13`): al inicio de sesión responder "¿qué está pendiente?" desde el registry canónico, `followups drift --apply` pre-commit viajando en el mismo commit que el AILOG, triage post-cierre de Charter y `promote` aprobado por el operador. Wrapper delgado sobre `straymark followups` — nunca edita los counters CLI-owned. | ninguno directamente (las escrituras pasan por `straymark followups drift --apply` / `promote` → `.straymark/follow-ups-backlog.md`, TDE al promover) |
| `/straymark-audit-prompt CHARTER-ID` *(fw-4.9.0+)* | Genera el prompt unificado de auditoría para un Charter en el path canónico. Envuelve `straymark charter audit --prepare`. El operador abre entonces N CLIs auditoras en el mismo repo e invoca `/straymark-audit-execute` en cada una — sin copiar y pegar. | `.straymark/audits/<CHARTER-ID>/audit-prompt.md` |
| `/straymark-audit-execute [CHARTER-ID]` *(fw-4.9.0+)* | **Corre dentro de una CLI auditora** (agy, claude-cli, copilot-cli, codex-cli, ...). Lee del disco el prompt preparado, audita con tool use citando `path:line`, y escribe un report identificado por el id de modelo del auditor. El argumento CHARTER-ID es opcional — auto-descubre los prompts que aún no tienen report de este modelo. | `.straymark/audits/<CHARTER-ID>/report-<sluggified-model-id>.md` |
| `/straymark-audit-review CHARTER-ID` *(fw-4.9.0+)* | Contraparte de `/straymark-audit-prompt`. Lee N reports en `.straymark/audits/<CHARTER-ID>/`, verifica cada hallazgo contra el código real (agentes Explore en paralelo), produce un `review.md` consolidado en siete secciones (Resumen ejecutivo, Alcance, Evaluación por auditor, Plan de remediación P0-P4, Hallazgos descartados, Calificación de auditores, Crédito) y ejecuta `straymark charter audit --merge-reports --merge-into` para anexar `external_audit:` a la telemetría del Charter. Si la telemetría aún no existe (Charter sin cerrar), escribe `external-audit-pending.yaml` como registro. Cierra el Charter y después fusiona. | `.straymark/audits/<CHARTER-ID>/review.md`, array `external_audit:` fusionado en la telemetría (o YAML pendiente) |
| `/straymark-architecture` *(fw-4.29.0+, EXPERIMENTAL)* | Genera el modelo de arquitectura y lo refina contigo: capas, enlaces, dibujo y validación. | `.straymark/architecture/model.yml`, `plan.drawio` |
| `/straymark-architecture-sync` *(fw-4.29.0+, EXPERIMENTAL)* | Añade al modelo las carpetas de fuentes y los componentes de ADR nuevos sin tocar tus ediciones. | los mismos archivos |
| `/straymark-loom` *(fw-4.29.0+, EXPERIMENTAL)* | Arranca, detiene o consulta el servidor Loom desde el agente. | ninguno |

### Skill vs CLI

Los tres skills de auditoría son **wrappers** sobre los comandos del CLI y la disciplina del flujo. Los paths canónicos bajo `.straymark/audits/`, la plantilla unificada del prompt, la validación contra el schema y la forma de `external_audit` viven en el CLI + framework — los skills se ocupan de la parte UX inline: llevan al operador por el ciclo de auditoría sin gestión manual de archivos. **El operador nunca copia y pega prompts ni reports** — los skills intercambian artefactos vía los paths canónicos del filesystem.

Los adoptantes que usen StrayMark sin un asistente de IA pueden llevar el mismo flujo directamente con `straymark charter audit` (`--prepare` / `--merge-reports [--merge-into <path>]`). El prompt de auditoría en `.straymark/audits/<id>/audit-prompt.md` funciona igual de bien pegado en un LLM de chat si no hay una CLI auditora disponible — el skill solo automatiza el intercambio de archivos.

### Checkpoint de auditoría *(fw-4.8.0+)*

La §12 de `.straymark/00-governance/AGENT-RULES.md` codifica un checkpoint del flujo donde el agente ofrece la auditoría de forma proactiva en un momento específico — cuando la implementación del Charter está lista, el drift está limpio y `charter close` aún no se ha invocado. La recomendación es SÍ/NO según heurísticas (superficie de seguridad, componentes nuevos, riesgos en los AILOGs, complejidad). La auditoría externa es **completamente opcional**; el checkpoint es **suave** — nunca bloquea `charter close`, nunca se impone (decisión de diseño permanente de v0+v1).

---

## Variables de Entorno

| Variable | Descripción |
|----------|-------------|
| `GITHUB_TOKEN` | Token de acceso personal de GitHub para solicitudes autenticadas a la API. Útil para evitar límites de tasa al descargar releases. |
| `CODEX_HOME`, `QODER_CONFIG_DIR`, `QWEN_HOME` | Carpeta base de Codex, Qoder y Qwen Code. Las usan `install-skills` y `validate --agent`. |
| `LC_ALL`, `LANG` | Idioma de `explore` cuando ni `--lang` ni `config.yml` lo definen. |

---

## Códigos de Salida

| Código | Significado |
|--------|-------------|
| `0` | Éxito |
| `1` | El comando falló, o una comprobación encontró problemas |
| `2` | Argumentos incorrectos |

Los fallos se imprimen en stderr. Los hallazgos de `validate`, `charter drift` y las demás comprobaciones van a stdout, porque son el resultado.

**Estos comandos salen con 1 cuando encuentran algo**, así que sirven como gates de CI: `validate` (errores, no avisos), `charter drift`, `followups drift`, `analyze declared-vs-wired` y `architecture validate`.

**Estos salen con 0 aunque podrías esperar un fallo:**

- `status`, `validate`, `metrics`, `compliance` y `audit` en un proyecto sin StrayMark. Imprimen "StrayMark is not installed".
- `compliance` con una puntuación baja, y `analyze` con funciones por encima del umbral.
- `update` cuando falla una de las dos actualizaciones.
