# StrayMark - Quick Reference

> One-page reference for AI agents and developers.
>
> **This is a simplified reference** — see `00-governance/QUICK-REFERENCE.md` for the complete version,
> or `00-governance/DOCUMENTATION-POLICY.md` for the authoritative source.

---

## Language Configuration

**File**: `.straymark/config.yml`

```yaml
language: en  # Options: en, es, zh-CN (default: en)
```

| Language | Template Path |
|----------|---------------|
| `en` | `.straymark/templates/TEMPLATE-*.md` |
| `es` | `.straymark/templates/i18n/es/TEMPLATE-*.md` |
| `zh-CN` | `.straymark/templates/i18n/zh-CN/TEMPLATE-*.md` |

---

## Naming Convention

```
[TYPE]-[YYYY-MM-DD]-[NNN]-[description].md
```

**Example**: `AILOG-2025-01-27-001-implement-oauth.md`

---

## Document Types

| Type | Name | Location | Agent Autonomy |
|------|------|----------|----------------|
| `AILOG` | AI Action Log | `07-ai-audit/agent-logs/` | Create freely |
| `AIDEC` | AI Decision | `07-ai-audit/decisions/` | Create freely |
| `ETH` | Ethical Review | `07-ai-audit/ethical-reviews/` | Draft only |
| `ADR` | Architecture Decision | `02-design/decisions/` | Requires review |
| `REQ` | Requirement | `01-requirements/` | Propose |
| `TES` | Test Plan | `04-testing/` | Propose |
| `INC` | Incident Post-mortem | `05-operations/incidents/` | Contribute |
| `TDE` | Technical Debt | `06-evolution/technical-debt/` | Identify |
| `SEC` | Security Assessment | `08-security/` | Draft only |
| `MCARD` | Model/System Card | `09-ai-models/` | Draft only |
| `SBOM` | AI Software Bill of Materials | `07-ai-audit/` | Create freely |
| `DPIA` | Data Protection Impact Assessment | `07-ai-audit/ethical-reviews/` | Draft only |

With `china` in `regional_scope`: `PIPIA`, `CACFILE`, `TC260RA` and `AILABEL`, all draft only.

**Charters** (`.straymark/charters/NN-slug.md`) are units of work, not a document type: `straymark charter new`.

---

## When to Document

| Situation | Action |
|-----------|--------|
| Complex code (`straymark analyze <changed-files>`; fallback: >20 lines) | AILOG |
| Decision between alternatives | AIDEC |
| Auth, authorization or personal data (PII) | AILOG (`risk_level: high`) + ETH |
| External integration | AILOG |
| API/DB change | AILOG |
| ML model or prompt change | AILOG + human review |
| Work of more than a day or 5 tasks | Charter |

**DO NOT document**: whitespace, typos, credentials.

---

## Minimum Metadata

```yaml
---
id: AILOG-2025-01-27-001
title: Brief description
status: accepted
created: 2025-01-27
agent: agent-name-v1.0
confidence: high | medium | low
review_required: true | false
risk_level: low | medium | high | critical
---
```

---

## Human Review Required

Mark `review_required: true` when:

- `confidence: low`
- `risk_level: high | critical`
- Security decisions
- Irreversible changes
- ETH, ADR, REQ documents

---

## Folder Structure

```
.straymark/
├── 00-governance/           ← Policies
├── 01-requirements/         ← REQ
├── 02-design/decisions/     ← ADR
├── 03-implementation/       ← Guides
├── 04-testing/              ← TES
├── 05-operations/incidents/ ← INC
├── 06-evolution/technical-debt/ ← TDE
├── 07-ai-audit/             ← SBOM
│   ├── agent-logs/          ← AILOG
│   ├── decisions/           ← AIDEC
│   └── ethical-reviews/     ← ETH, DPIA
├── 08-security/             ← SEC
├── 09-ai-models/            ← MCARD
├── charters/                ← Charters
└── templates/               ← Templates
```

---

## Workflow

```
1. EVALUATE → Does it require documentation?
       ↓
2. LOAD → Corresponding template
       ↓
3. CREATE → With correct naming
       ↓
4. MARK → review_required if applicable
```

---

## Levels

### Confidence
| Level | Action |
|-------|--------|
| `high` | Proceed |
| `medium` | Document alternatives |
| `low` | `review_required: true` |

### Risk
| Level | Examples |
|-------|----------|
| `low` | Docs, formatting |
| `medium` | New functionality |
| `high` | Security, APIs |
| `critical` | Production, irreversible |

---

## Skills

| Command | Purpose |
|---------|---------|
| `/straymark-status` | Check documentation status and compliance |
| `/straymark-new` | Create any document type (AI suggests) |
| `/straymark-ailog` | Quick AILOG creation |
| `/straymark-aidec` | Quick AIDEC creation |
| `/straymark-adr` | Quick ADR creation |
| `/straymark-sec`, `/straymark-mcard` | Guided SEC and MCARD |
| `/straymark-charter-new` | Declare a Charter |
| `/straymark-followups` | Pending work registry |
| `/straymark-audit-prompt`, `-execute`, `-review` | External audit of a Charter |
| `/straymark-architecture`, `-architecture-sync`, `/straymark-loom` | Architecture model and visualization (experimental) |

---

## Quick Scenarios

| I just... | Create |
|-----------|--------|
| Implemented complex logic | AILOG |
| Chose between options | AIDEC |
| Fixed security issue | AILOG + `risk_level: high` |
| Found tech debt | TDE |
| Handled PII data | AILOG + ETH |

---

*StrayMark | [GitHub](https://github.com/StrangeDaysTech/straymark) | [Strange Days Tech](https://strangedays.tech)*
