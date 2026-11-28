<p align="center">
  <img src="public/solace.png" alt="Logotipo de Solace, el monograma SL" width="88" height="88">
</p>

<h1 align="center">Solace</h1>

<p align="center">
  <strong>La terminal para trabajar con varios agentes de IA a la vez.</strong><br>
  Claude Code, Codex, Antigravity, Kimi Code, OpenCode y más en pestañas. Solace sabe qué hace cada uno, cuánto límite te queda y reparte el trabajo entre ellos.
</p>

<p align="center">
  <a href="https://github.com/angeldqr/solace/releases/latest"><strong>Descargar</strong></a> ·
  <a href="#instalación">Instalación</a> ·
  <a href="#solace-tasks">Solace Tasks</a> ·
  <a href="#reportar-un-problema">Reportar un problema</a> ·
  <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="assets/readme/workspace.png" alt="Ventana de Solace con cuatro agentes en pestañas (dos Claude Code, Antigravity CLI y OpenCode), la barra lateral con el estado de cada uno y el panel de archivos del proyecto" width="100%">
</p>

> [!NOTE]
> Solace sigue en desarrollo. Si algo falla o se te ocurre una mejora, [abre un issue](https://github.com/angeldqr/solace/issues/new/choose): cada reporte se lee.

## Qué hace

- **Sabe qué hace cada agente.** La barra lateral los agrupa en _Trabajando_, _Te necesita_, _Terminó_ e _Inactivo_, con un anillo del contexto que lleva cada sesión. Si uno te pide permiso mientras miras otro, Solace te avisa con una notificación y un sonido.
- **El uso de todos tus CLIs en un medidor.** Arriba a la derecha ves los límites de 5 horas, semanales o mensuales de Claude Code, Codex, Antigravity, Kimi Code y OpenCode Go, con la hora a la que se reinician. Muestra primero el del agente que tienes delante.
- **Reparte el trabajo.** Pídele a tu agente que divida las tareas: cada una corre en su propia pestaña, rama y _worktree_, con el CLI que elijas. Cuando terminan, Solace le avisa al agente que las lanzó.
- **Relevo entre marcas.** Si a Claude se le acaba el límite, **Continuar en…** abre Codex, Antigravity u OpenCode en la misma carpeta con una nota de lo hecho y lo pendiente.
- **Archivos y cambios de Git.** Explora el proyecto, lee Markdown y código con resaltado, y revisa los diffs unificados o lado a lado.

## Solace Tasks

Escríbele a tu agente algo así:

> Reparte esto en paralelo con Solace: que Codex añada pruebas al parser de fechas, que OpenCode actualice la guía de instalación y que Antigravity revise los textos de la web.

1. Cada tarea se abre en una pestaña nueva, con su rama y su _worktree_ (una copia de trabajo aparte). Tu terminal no se divide y no pierdes el foco.
2. Si ya confiaste en el repositorio desde ese CLI, el _worktree_ hereda esa confianza y el agente empieza sin volver a preguntarte.
3. Al terminar cada tarea, Solace ejecuta las comprobaciones del proyecto (tests, lint, tipos) o las que definas en `.solace/checks.toml`. Avisa si dos ramas tocan los mismos archivos y sugiere un orden de fusión.
4. Cuando todas acaban, el agente que repartió el trabajo recibe un aviso en su pestaña. No se queda esperando. **La fusión siempre la decides tú.**

Detrás está el comando `solace`, que viene incluido y que los agentes aprenden a usar con su skill: abrir agentes de cualquier marca, enviarles un encargo, esperar su resultado o pasarle el trabajo a otro. La [guía de Tasks](src/features/help/content/es/06-tasks.md) explica cuándo conviene trabajar en paralelo.

## Agentes compatibles

Solace abre **Claude Code, Codex, Antigravity CLI, Kimi Code, OpenCode, Qwen Code, GitHub Copilot CLI, Cursor Agent y Amp** si están instalados. Activa la integración de cada uno en **Ajustes → Agentes** para que Solace lea su estado exacto.

<p align="center">
  <img src="assets/readme/integrations.png" alt="Ajustes, sección Agentes, con los interruptores de integración de Claude Code, Codex, Antigravity CLI, Kimi Code y OpenCode" width="760">
</p>

| Agente          | Estado                                                  | Límites de uso                 |
| --------------- | ------------------------------------------------------- | ------------------------------ |
| Claude Code     | Hooks y línea de estado, con el contexto de cada sesión | 5 horas y semanal              |
| Codex           | Hooks, incluidas las solicitudes de aprobación          | 5 horas y semanal              |
| Antigravity CLI | Línea de estado, con el contexto                        | Cuota de cada grupo de modelos |
| Kimi Code       | Hooks, incluidos los permisos que pide                  | 5 horas, semanal y mensual\*   |
| OpenCode        | Lectura de la pantalla, con el contexto                 | Plan OpenCode Go\*             |

\* Solace consulta estos límites al servidor del proveedor con la sesión que su CLI ya guardó, solo mientras ese agente está abierto en Solace y su integración está activada.

Las integraciones guardan una copia de tu configuración antes del primer cambio e instalan la skill que enseña al agente a usar `solace`. Sin integración, Solace deduce el estado a partir de lo que pasa en la terminal.

## A tu gusto

<table>
  <tr>
    <td width="50%"><img src="assets/readme/themes.png" alt="Ajustes, sección Apariencia: modo oscuro y los temas Solace, Graphite, Grove, Ember, Catppuccin, Rosé Pine, Tokyo Night, Kanagawa y Everforest"></td>
    <td width="50%"><img src="assets/readme/settings-general.png" alt="Ajustes, sección General: idioma, notificaciones, sonidos y la actividad en Discord"></td>
  </tr>
</table>

- 13 familias de temas, como Catppuccin, Rosé Pine o Tokyo Night, en modo claro, oscuro o el del sistema. Ajusta el acento, las fuentes, la escala, el contraste, el vidrio y la velocidad de las animaciones; importa un tema de VS Code o escribe tu propio CSS.
- Notificaciones del sistema y sonidos cuando un agente te necesita o termina.
- **Discord Rich Presence** opcional: muestra «Programando con Claude Code» y cuántos agentes trabajan, nunca nombres de proyectos ni carpetas.
- Interfaz y guía en español e inglés.

## Instalación

Descarga el instalador de la [última versión](https://github.com/angeldqr/solace/releases/latest):

| Sistema                              | Instalador           |
| ------------------------------------ | -------------------- |
| Windows 10/11 (x64)                  | `.exe` o `.msi`      |
| macOS 11 o posterior (Apple Silicon) | `.dmg`               |
| Linux (x86_64)                       | `.AppImage` o `.deb` |

1. Pulsa **+** junto a **Espacios** y elige la carpeta de tu proyecto.
2. Abre un agente desde la flecha junto al **+** de las pestañas. Cada CLI se instala por separado.
3. En **Ajustes → Agentes**, activa las integraciones de los CLIs que uses.

Pulsa **F1** cuando quieras: la guía integrada lo explica todo paso a paso.

<p align="center">
  <img src="assets/readme/guide.png" alt="Guía integrada de Solace abierta en Primeros pasos" width="760">
</p>

> [!TIP]
> Windows puede mostrar un aviso de SmartScreen ([estado de la firma](docs/code-signing.md)) y la app de macOS no está notarizada ([cómo abrirla](https://support.apple.com/es-es/102445)). En Linux, el AppImage se actualiza solo y el `.deb` se actualiza a mano.

## Reportar un problema

Busca primero en los [issues abiertos](https://github.com/angeldqr/solace/issues). Si no está, elige una plantilla:

- [Reportar un bug](https://github.com/angeldqr/solace/issues/new?template=bug.yml): versión de Solace, sistema, CLI afectado y pasos para reproducirlo.
- [Sugerir una mejora](https://github.com/angeldqr/solace/issues/new?template=mejora.yml): el problema que quieres resolver y cómo lo imaginas.

Los registros están en **Ajustes → Acerca de → Abrir carpeta de registros**. Antes de adjuntarlos, borra claves, tokens, correos y rutas personales. Si quieres aportar código, abre el pull request contra `develop`.

## Privacidad

Solace no recopila telemetría. Se conecta a GitHub para buscar actualizaciones (puedes desactivarlo en **Ajustes → General**) y, solo para leer los límites de Kimi Code y OpenCode Go, al servidor de esos proveedores. Los agentes que ejecutes siguen sus propias políticas.

<details>
<summary><strong>Compilar desde el código</strong></summary>

Necesitas Node.js 24+, pnpm 10, Rust (según `rust-toolchain.toml`) y los [requisitos de Tauri](https://tauri.app/start/prerequisites/) de tu sistema.

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

Para la interfaz: `pnpm lint` y `pnpm test`. Para Rust: `pnpm build`, `node scripts/build-cli.mjs` y `cargo test --locked --workspace`. El empaquetado de los instaladores está en la [automatización de releases](.github/workflows/release.yml).

</details>

<p align="center"><sub><a href="CHANGELOG.md">Historial de versiones</a> · <a href="LICENSE">Licencia Apache-2.0</a></sub></p>
