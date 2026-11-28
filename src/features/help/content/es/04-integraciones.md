# Integraciones

En _Ajustes > Agentes_ hay un interruptor por CLI. Al activarlo, Solace:

1. Hace que el CLI le informe su **estado exacto** (no solo lo que se ve en pantalla).
2. Instala la **skill de Solace**, que le enseña al agente a usar el comando `solace` para abrir paneles, lanzar otros agentes y repartir tareas.

| CLI                 | Qué instala                                                  | Qué gana                                               |
| ------------------- | ------------------------------------------------------------ | ------------------------------------------------------ |
| **Claude Code**     | Hooks y línea de estado en `~/.claude/settings.json`         | Estado exacto, contexto y tus límites de 5 h y semanal |
| **Codex**           | Hooks en `~/.codex/hooks.json`                               | Estado exacto, incluido cuando pide aprobación         |
| **Antigravity CLI** | Línea de estado en `~/.gemini/antigravity-cli/settings.json` | Estado exacto y contexto                               |
| **Kimi Code**       | Hooks en `~/.kimi-code/config.toml`                          | Estado exacto, incluidos los permisos                  |
| **OpenCode**        | La skill en `~/.config/opencode/skills`                      | El estado y el contexto se leen de su pantalla         |

Antigravity informa su cuota por la línea de estado. Con **Kimi Code** y **OpenCode Go**, mientras el agente se ejecuta en un panel de Solace con su integración activada, Solace pregunta al servidor del propio proveedor por los límites de tu plan cada 5 minutos, con la sesión que el CLI ya guardó.

**Tu configuración se respeta:** Solace añade solo sus entradas, guarda una copia del archivo antes del primer cambio, nunca reescribe un archivo que no puede leer y lo deja como estaba al desactivar el interruptor o al desinstalar.

> **Codex:** por seguridad, Codex no ejecuta hooks nuevos hasta que los apruebas. Ábrelo una vez y escribe `/hooks` para aprobarlos.
