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
4. Al terminar, Solace **verifica** cada tarea (tests, lint, typecheck) y marca ✓ o ✗.
5. Si dos tareas tocan los mismos archivos, verás **⚠** y un aviso.
6. Tu agente te resume lo que hizo cada una. **Nada se fusiona sin que lo pidas.**
7. Cuando todas terminan, Solace **escribe un aviso en el panel de tu agente** para que informe sin estar consultando. Si estás escribiendo, espera a que envíes tu mensaje.
8. Al final: _"Fusiona en el orden sugerido y limpia"_.

## Requisitos

- La carpeta debe ser un repositorio git con al menos un commit. Los agentes parten del último commit, así que tus cambios sin commit no entran.
- Si el repositorio ya es de confianza en ese CLI (Claude Code, Antigravity, Kimi Code), sus worktrees **heredan la confianza** y arrancan sin preguntar. Si no, el agente puede pedirte que **confíes en la carpeta** la primera vez: responde en su pestaña y sigue solo.

## ¿Un proyecto o varios?

Funciona muy bien **dentro de un mismo proyecto**, siempre que las tareas sean **independientes**: que no editen los mismos archivos ni dependan una de otra. Para tareas encadenadas ("primero el modelo, luego la API que lo usa"), es mejor pedirlas en orden o en un solo agente. Si dos tareas acaban tocando lo mismo, Solace te avisa y sugiere en qué orden fusionar.
