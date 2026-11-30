# Solace Tasks: varios agentes a la vez

Cuando tienes varias tareas **independientes**, en vez de hacerlas una tras otra, tu agente puede lanzar **un agente por tarea**, cada uno en su propia rama y carpeta (un _worktree_ de git), para que no se pisen.

## Cómo pedirlo

Solo díselo a tu agente con tus palabras:

> _"Tengo estas 4 tareas: (1) arregla la redirección del login en src/auth/login.ts, (2) sube el contraste del modo oscuro, (3) añade tests al parser de fechas, (4) actualiza el README. Repártelas en paralelo con Solace."_

Algunas variantes útiles:

- _"…usa Codex para la 2 y la 4"_: elige el CLI por tarea.
- _"…elige el CLI con más cupo libre"_: usa `--kind auto`.
- _"…y luego que se revisen entre ellos"_: añade una ronda de revisión.

## Qué pasa

1. En **Agentes** aparece un grupo `Tasks · <lote>` con una fila por tarea y una barra de progreso.
2. Cada tarea abre en su propia **pestaña en segundo plano** (tu pantalla no se mueve), con su rama `solace/<lote>-<n>-…` en `.solace/worktrees/` (ignorado por git).
3. Antes de empezar, cada agente busca skills que le ayuden. Solo **sugiere** instalar nuevas; nunca instala nada.
4. Al terminar, Solace **verifica** cada tarea (tests, lint, typecheck) en segundo plano y marca ✓ o ✗. El trabajador termina su turno mientras tanto; si algo falla, Solace le escribe el error en su panel y él lo corrige, hace commit y reporta otra vez.
5. Si dos tareas tocan los mismos archivos, verás **⚠** y un aviso.
6. Tu agente te resume lo que hizo cada una. **Nada se fusiona sin que lo pidas.**
7. Solace **escribe un aviso en el panel de tu agente** por cada novedad (varias, juntas, en un mensaje que empieza por `[Solace]`): un trabajador le hace una pregunta, uno se detuvo (falló o salió), a uno se le acabó el cupo de su CLI, o todas terminaron. Así informa sin estar consultando. Solace nunca escribe en un panel donde tienes un borrador sin enviar: el aviso espera (el panel Equipo lo indica) hasta que lo envíes o lo borres con Ctrl+C. Si el agente central ya no está, recibes una notificación de escritorio.
8. Al final: _"Fusiona en el orden sugerido y limpia"_.

## El panel Equipo

Es una pestaña del panel derecho: el botón con el icono de personas en la barra superior, "Abrir en el panel Equipo" en el tablero de tareas de la barra lateral, o la paleta de comandos. Muestra cada lote como una conversación: qué CLI trabaja en qué, las preguntas de los trabajadores con una caja para responder ahí mismo, las comprobaciones, y los fallos con **Reintentar con…**. También tiene los botones **Revisión cruzada** y **Limpiar**.

## Preguntas, reintentos y sobrantes

- Un trabajador puede preguntar con `solace task ask` y terminar su turno; el agente central (o tú, en el panel Equipo) responde y la respuesta se escribe en su panel cuando está libre.
- Si un trabajador falla o se queda sin cupo, **tú decides** si seguir con otro CLI (`solace tasks retry`): Solace nunca mueve trabajo por su cuenta.
- Si al reiniciar Solace quedan worktrees de un lote, `solace tasks clean --orphans` los borra (las ramas se conservan).

## Requisitos

- La carpeta debe ser un repositorio git con al menos un commit. Los agentes parten del último commit, así que tus cambios sin commit no entran.
- Si el repositorio ya es de confianza en ese CLI (Claude Code, Antigravity, Kimi Code), sus worktrees **heredan la confianza** y arrancan sin preguntar. Si no, el agente puede pedirte que **confíes en la carpeta** la primera vez: responde en su pestaña y sigue solo.

## ¿Un proyecto o varios?

Funciona muy bien **dentro de un mismo proyecto**, siempre que las tareas sean **independientes**: que no editen los mismos archivos ni dependan una de otra. Para tareas encadenadas ("primero el modelo, luego la API que lo usa"), es mejor pedirlas en orden o en un solo agente. Si dos tareas acaban tocando lo mismo, Solace te avisa y sugiere en qué orden fusionar.
