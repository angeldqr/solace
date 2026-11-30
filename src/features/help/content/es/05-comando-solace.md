# El comando `solace`

Dentro de cualquier terminal de Solace existe el comando `solace`. Lo usan sobre todo **tus agentes** (gracias a la skill), pero tú también puedes. Todo responde en JSON.

## Agentes

| Comando                                                | Qué hace                                                                                                             |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------- |
| `solace agent start revisor --kind codex`              | Abre Codex en una pestaña nueva en segundo plano, con el nombre "revisor". `--prompt "..."` le da una primera tarea. |
| `solace agent prompt revisor "Revisa src/auth" --wait` | Le envía un mensaje y espera a que termine; devuelve su pantalla.                                                    |
| `solace agent wait revisor`                            | Espera a que quede inactivo o te necesite.                                                                           |
| `solace agent list`                                    | Todos los agentes: panel, nombre, tipo y estado.                                                                     |
| `solace agent handoff <panel> --to codex`              | Pasa el trabajo a otro CLI (mira _Relevo_).                                                                          |

Tipos: `claude`, `codex`, `antigravity`, `kimi`, `opencode`, `qwen`, `copilot`, `cursor`, `amp`.

## Paneles

| Comando                         | Qué hace                                                           |
| ------------------------------- | ------------------------------------------------------------------ |
| `solace pane list`              | Lista los paneles.                                                 |
| `solace pane split --down`      | Abre una shell vacía junto a la tuya.                              |
| `solace pane read 4 --lines 40` | Lee la pantalla de un panel como texto.                            |
| `solace pane send 4 "npm test"` | Escribe en un panel y pulsa Enter (`--no-enter` para no pulsarlo). |
| `solace pane close 4`           | Cierra un panel.                                                   |

## Tareas en paralelo

| Comando                                   | Qué hace                                                                              |
| ----------------------------------------- | ------------------------------------------------------------------------------------- |
| `solace tasks start`                      | Lanza un agente por tarea (lee un JSON). Mira _Solace Tasks_.                         |
| `solace tasks wait`                       | Espera a que terminen y devuelve su resumen.                                          |
| `solace tasks list`                       | Muestra cómo van, sin esperar.                                                        |
| `solace tasks clean <lote>`               | Cierra los paneles y borra los worktrees; conserva las ramas.                         |
| `solace tasks clean --orphans`            | Borra los worktrees sobrantes que no son de ningún lote activo.                       |
| `solace tasks retry <tarea>`              | Sigue una tarea con otro CLI (`--kind <tipo>` o `auto`), en el mismo worktree y rama. |
| `solace tasks review [<lote>]`            | Ronda de revisión cruzada: cada tarea la revisa otro CLI (`--kind <tipo>` o `auto`).  |
| `solace task done --summary '...'`        | Lo usa un agente trabajador para reportar.                                            |
| `solace task ask "<pregunta>"`            | Un trabajador le pregunta algo al agente central.                                     |
| `solace task reply <tarea> "<respuesta>"` | El agente central (o tú, desde el panel Equipo) responde a un trabajador.             |

> **Seguridad:** solo los paneles de Solace pueden usar el comando (cada uno con su token). Un agente trabajador de una tarea solo puede reportar o hacerle una pregunta a su líder; no puede escribir en tus terminales.
