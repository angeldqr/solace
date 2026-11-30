# Revisión, relevo y verificación

Tres cosas que hacen a Solace distinto.

## Revisión cruzada

Cuando terminan las tareas, puedes pedir que **se revisen entre ellas con otro CLI**: Codex revisa lo de Claude y al revés.

> _"Ahora que Codex revise las ramas de Claude y Claude las de Codex."_

Con un solo comando (`solace tasks review <lote>`, o el botón **Revisión cruzada** del panel Equipo), cada tarea terminada y con commits la revisa un CLI **distinto** (con `--kind auto`, el que más cupo tenga). Cada revisor parte de la rama a revisar, corrige lo que encuentre con commits propios y reporta sus hallazgos. Si no hay nada que corregir, lo dice. Fusiona la rama de la revisión: ya contiene los commits originales.

## Reintentar con otra marca

Si un trabajador falla o a su CLI se le acaba el cupo, `solace tasks retry <tarea> --kind auto` (o **Reintentar con…** en el panel Equipo) cierra su panel y arranca otro CLI en el **mismo worktree y rama**, conservando sus commits y con una nota del intento anterior. Con `auto` elige el CLI instalado con más cupo, nunca el mismo. No sirve para tareas terminadas (para eso, la revisión). Lo decide el agente central o tú; Solace nunca mueve el trabajo por su cuenta.

## Aviso de límite de uso

Cuando el CLI de un trabajador llega al 100 % de una ventana de uso, Solace avisa al agente central (con la hora de reinicio si la conoce) y le recuerda cómo reintentar con otro CLI.

## Relevo entre CLIs (⇄ Continuar en…)

¿Se acaba tu límite de Claude, o el contexto está a punto de llenarse? No empieces de cero.

1. Pasa el ratón sobre el agente en la barra izquierda y pulsa **⇄** (se resalta solo cuando está cerca del límite).
2. Elige con qué CLI seguir.
3. Solace le pide al agente actual una **nota de relevo** en `.solace/handoff-<panel>.md` con el objetivo, lo hecho, lo que falta y cómo comprobarlo. Si ya no responde, Solace la escribe a partir de git.
4. El nuevo CLI se abre en una pestaña nueva, en la misma carpeta, lee la nota y continúa.

También puedes decírselo al agente: _"Sigue con Codex, se me acaba Claude"_.

## Verificación automática

Antes de dar una tarea por terminada, Solace ejecuta en su worktree las comprobaciones del proyecto:

- las de `.solace/checks.toml` si existe, por ejemplo `commands = ["pnpm test", "pnpm lint"]`;
- si no, las que detecta: los scripts `typecheck`, `lint` y `test` de package.json, `cargo test` o pytest.

Si algo falla, el agente recibe el error y lo corrige antes de reportar. Para desactivarlas, escribe `commands = []`.

## Aviso de choques

Mientras las tareas trabajan, Solace compara qué archivos toca cada una. Si dos coinciden, lo verás en el tablero (⚠) y con un aviso, a tiempo para corregir el rumbo. Al final, `tasks wait` sugiere un **orden de fusión**: primero lo que menos se cruza.
