<p align="center"><img src="public/solace.png" alt="Monograma SL" width="96" height="96"></p>

<h1 align="center">Solace</h1>

<p align="center">Una terminal de escritorio para trabajar con varios agentes de programación de IA en un mismo proyecto.</p>

<p align="center">
  <a href="https://github.com/angeldqr/solace/releases/latest"><strong>Descargar Solace</strong></a>
  · <a href="#instalación">Instalación</a>
  · <a href="#solace-tasks">Solace Tasks</a>
  · <a href="README.en.md">English</a>
</p>

Abre tus agentes en pestañas o paneles divididos. La barra lateral te dice cuál está trabajando, cuál te pide permiso y cuál ya terminó. Si tienes varias tareas independientes, puedes repartirlas con **Solace Tasks**: cada agente trabaja en su propia rama de Git y tú decides qué integrar.

<p align="center"><img src="assets/readme/appearance-rose-pine.png" alt="Ajustes de apariencia de Solace con el tema Rosé Pine seleccionado en modo oscuro" width="820"></p>

## Instalación

Descarga el instalador de la [última versión](https://github.com/angeldqr/solace/releases/latest).

| Sistema | Instalador |
| --- | --- |
| Windows 10/11 (x64) | `.exe` o `.msi` |
| macOS 11 o posterior (Apple Silicon) | `.dmg` |
| Linux (x86_64) | `.AppImage` o `.deb` |

1. Pulsa **+** junto a **Espacios** y elige la carpeta de tu proyecto.
2. Abre una terminal o elige un agente instalado desde la flecha junto al **+** de las pestañas. Instala y configura por separado los CLI que quieras usar.
3. En **Ajustes → Agentes**, activa las integraciones que uses. Pulsa **F1** en cualquier momento para consultar la guía integrada en español o inglés.

Los instaladores de Windows pueden mostrar un aviso de SmartScreen; consulta el [estado de la firma](docs/code-signing.md). La app de macOS no está notarizada; si Gatekeeper la bloquea, consulta la [guía de Apple para abrir una app de un desarrollador no identificado](https://support.apple.com/es-es/102445). En Linux, el AppImage admite actualizaciones automáticas y el `.deb` se actualiza manualmente.

[Vista de la guía integrada](assets/readme/getting-started.png) · [Solución de problemas](src/features/help/content/es/10-problemas.md)

## El espacio de trabajo

- **Terminales por proyecto.** Cada espacio recuerda sus pestañas, divisiones y carpeta; si usas Git, la rama activa aparece en la barra lateral. Puedes cambiar de shell, ajustar el tamaño de los paneles y usar la paleta de comandos (`Ctrl+Shift+P`).
- **Estados y avisos.** Los agentes se agrupan en **Trabajando**, **Te necesita**, **Terminó** e **Inactivo**. Configura notificaciones de Windows y sonidos cuando un agente pida tu atención o termine fuera del panel activo.
- **Uso y contexto.** Cuando el CLI proporciona los datos, Solace muestra cuánto contexto ocupa cada sesión. El medidor reúne los límites disponibles de Claude y Codex, los tiempos de reinicio y los tokens de hoy. Selecciona una sesión para ir a su panel.
- **Relevo entre agentes.** Usa **Continuar en…** para abrir otro CLI en la misma carpeta con una nota sobre el objetivo, lo que se hizo y lo que falta. El botón se resalta al acercarse a ciertos límites de uso o de contexto.
- **Archivos y cambios de Git.** Explora el proyecto y abre Markdown renderizado, código con resaltado e imágenes. Revisa diferencias unificadas o divididas, ignora espacios en blanco y compara imágenes en vistas de antes y después.

[Ver el panel Archivos con el repositorio de Solace abierto](assets/readme/project-files.png)

## Solace Tasks

En un proyecto Git con al menos un commit, prueba a pedirle a tu agente:

> Reparte estas dos tareas en paralelo con Solace: añade pruebas al parser de fechas y actualiza la guía de instalación. Usa Codex para las pruebas y explícame cómo quedó cada rama.

1. Cada tarea abre su propio panel, rama y *worktree* (una carpeta de trabajo separada). Los agentes parten del último commit: los cambios sin confirmar no se incluyen.
2. El tablero muestra el progreso y la verificación de cada tarea. Solace ejecuta las comprobaciones que detecta en el proyecto, o las que definas en `.solace/checks.toml`. Si fallan, el agente recibe el error.
3. Si dos tareas modifican los mismos archivos, Solace avisa y sugiere un orden de fusión. Puedes pedir una segunda ronda para que un agente revise la rama de otro. **La fusión queda en tus manos.**

![Tablero real de Solace Tasks: dos tareas de este README completadas con las comprobaciones en verde.](assets/readme/task-board.png)

Solace incluye el [comando `solace`](src/features/help/content/es/05-comando-solace.md) para abrir paneles, lanzar agentes y supervisar lotes. La [guía de Tasks](src/features/help/content/es/06-tasks.md) explica cómo elegir un CLI por tarea y cuándo conviene trabajar en paralelo.

## Agentes e integraciones

Puedes abrir **Claude Code, Codex, Antigravity CLI, Kimi Code, OpenCode, Qwen Code, GitHub Copilot CLI, Cursor Agent y Amp** si están instalados. La detección de agentes dentro de WSL en Windows es experimental.

| Agente | Datos de la integración |
| --- | --- |
| Claude Code | Estado mediante hooks; contexto y límites de 5 horas y semanal mediante la línea de estado. |
| Codex | Estado mediante hooks, incluidas solicitudes de aprobación. Tras activar la integración, ejecuta `/hooks` en Codex para aprobarlos. |
| Antigravity CLI | Estado y contexto mediante la línea de estado. |
| Kimi Code | Estado y solicitudes de permiso mediante hooks. |
| OpenCode | Estado y contexto a partir de la pantalla; la integración instala la skill de Solace. |

Las integraciones añaden sus propias entradas, hacen una copia de la configuración antes del primer cambio e instalan la skill que enseña al agente a usar `solace`. Sin señales directas, Solace estima el estado a partir de lo que sucede en la terminal.

[Ver Ajustes → Agentes](assets/readme/agent-integrations.png)

## Apariencia y Discord

Elige entre 13 familias de temas, como **Catppuccin**, **Rosé Pine** y **Tokyo Night**, con paletas para la interfaz y la terminal. Puedes usar el modo claro, oscuro o del sistema, y ajustar el acento, las fuentes, la escala, el contraste, la opacidad del vidrio y la velocidad de las animaciones. También puedes importar un tema de VS Code, editar uno o aplicar CSS propio. La terminal tiene ajustes independientes de tipografía, interlineado y cursor.

**Discord Rich Presence** muestra qué agente usas, por ejemplo «Programando con Claude Code», y cuántos agentes están trabajando. Necesita que Discord esté abierto y se puede desactivar en [Ajustes → General → Discord](assets/readme/discord-settings.png). No muestra nombres de proyectos ni rutas de carpetas.

Solace no recopila telemetría de uso. Puedes desactivar las comprobaciones automáticas de GitHub en **Ajustes → General** o buscar actualizaciones manualmente en **Acerca de**. Los agentes que ejecutes siguen sus propias políticas de privacidad.

## Reportar un problema o sugerir una mejora

**Solace sigue en desarrollo.** Si encuentras un fallo o tienes una idea, busca primero en [GitHub Issues](https://github.com/angeldqr/solace/issues) y, si no existe, [abre un issue](https://github.com/angeldqr/solace/issues/new/choose). No hace falta abrir un pull request para enviar comentarios.

Para un fallo, incluye tu versión de Solace, sistema operativo, CLI afectado y pasos para reproducirlo. Los registros están en **Ajustes → Acerca de → Abrir carpeta de registros**. Borra claves, tokens, correos y rutas personales antes de adjuntarlos. Para contribuir con código, abre el pull request contra `develop`.

<details>
<summary>Compilar desde el código</summary>

Necesitas Node.js 24+, pnpm 10, Rust (según `rust-toolchain.toml`) y los [requisitos de Tauri](https://tauri.app/start/prerequisites/) de tu sistema.

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
pnpm tauri build --no-bundle
```

Para verificar cambios en la interfaz, usa `pnpm lint` y `pnpm test`. Para las pruebas de Rust, primero ejecuta `pnpm build` y `node scripts/build-cli.mjs`; luego, `cargo test --locked --workspace`. La [automatización de releases](.github/workflows/release.yml) documenta el empaquetado de los instaladores.

</details>

[Historial de versiones](CHANGELOG.md) · [Licencia Apache-2.0](LICENSE)
