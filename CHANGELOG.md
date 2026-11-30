# Changelog

Todas las versiones publicadas de Solace. Las notas completas de cada una están en [GitHub Releases](https://github.com/angeldqr/solace/releases).

## 1.3.0 — 2026-11-30

**Novedades**

- **Panel Equipo:** nueva pestaña en el panel derecho (botón de personas en la barra superior). Muestra cada lote como una conversación: qué CLI trabaja en qué, preguntas de los workers con caja de respuesta, comprobaciones, fallos con «Reintentar con…», «Revisión cruzada» y «Limpiar».
- **Avisos al agente central por evento:** pregunta de un worker, worker detenido, CLI sin cupo o lote terminado, juntos en un solo mensaje `[Solace]`. Nunca se escribe sobre un borrador tuyo sin enviar; si el agente central ya no está, recibes una notificación de escritorio.
- **Los workers pueden preguntar:** `solace task ask` y `solace task reply`.
- **Reintentar con otro CLI:** `solace tasks retry` sigue una tarea con otra marca en el mismo worktree y rama, conservando sus commits. Si a un CLI se le acaba el cupo, el agente central lo sabe.
- **Revisión cruzada en un comando:** `solace tasks review` hace que otro CLI revise cada tarea terminada.
- **Comprobaciones en segundo plano:** `solace task done` responde al instante y el worker termina su turno; si algo falla, Solace le escribe el error en su panel.
- **`solace tasks clean --orphans`:** borra los worktrees sobrantes de lotes que ya no existen.

**Correcciones**

- Los agentes arrancan con su primer encargo en la propia línea de comandos (Claude, Codex, Antigravity, OpenCode, Copilot, Cursor): Antigravity ya no pierde el primer encargo.
- Un aviso al agente central ya no puede enviar un mensaje tuyo a medio escribir: espera a que lo envíes o lo borres.
- Si falta el CLI de una tarea, `solace tasks start` lo dice al momento en vez de esperar 10 minutos.
- `--kind auto` ya no elige un CLI instalado del que no hay datos de uso (puede que ni hayas iniciado sesión) mientras otro tenga margen.
- Un fallo interno ya no deja Solace sin responder hasta reiniciarlo.

**Conocido**

- Si tienes activo el servicio en segundo plano de OpenCode, la carpeta del worktree de una tarea de OpenCode puede quedar en uso hasta que ese servicio se cierre. «Limpiar» te lo avisa; la rama siempre se conserva.

## 1.2.0 — 2026-11-28

**Novedades**

- **Los agentes se abren en pestañas:** cuando un agente abre otro (`solace agent start`, Solace Tasks o «Continuar en…»), aparece en una pestaña nueva arriba, en segundo plano. Ya no divide tu terminal ni te quita el foco.
- **Repartir tareas es más rápido:** los worktrees heredan la confianza que ya diste al repositorio en Claude Code, Antigravity y Kimi Code, así los workers empiezan sin quedarse en el diálogo de «¿confías en esta carpeta?». Cuando el lote termina, Solace escribe un aviso en el panel del agente que lo lanzó: puede terminar su turno en lugar de quedarse esperando.
- **Uso de todos tus CLIs:** el medidor de arriba muestra los límites de Claude Code, Codex, Antigravity (cuota por modelo), Kimi Code y OpenCode Go. Sigue al agente que tienes delante, y en el popover eliges el proveedor con sus iconos. Para Kimi Code y OpenCode Go, Solace consulta el servidor de ese proveedor cada 5 minutos, solo mientras el agente corre en Solace con su integración activada, con la sesión que el CLI ya guardó.
- **README nuevo** con capturas reales de la app.

**Correcciones**

- «Limpiar» un lote ya no falla con _"The process cannot access the file… (os error 32)"_: cierra el árbol de procesos de cada tarea antes de borrar su worktree, también el de las tareas cuyo agente ya salió. Si algo externo sigue usando los archivos, te lo dice con claridad.
- Si un CLI se traga el Enter justo después de pegar un encargo, Solace lo reenvía una vez (nunca si estás escribiendo en ese panel).

**Conocido**

- Antigravity CLI a veces no recibe el primer encargo cuando lo abre otro agente o una tarea. Si su caja de texto queda vacía, reenvíalo con `solace agent prompt <nombre> "…"` o escríbelo en su pestaña.
- Si tienes activo el servicio en segundo plano de OpenCode, la carpeta del worktree de una tarea de OpenCode puede quedar en uso hasta que ese servicio se cierre. «Limpiar» te lo avisa; la rama siempre se conserva.

## 1.1.0 — 2026-11-28

**Novedades**

- **Integración con Codex, Kimi Code y Antigravity CLI:** en _Ajustes > Agentes_ hay un interruptor por CLI. Con él, cada agente le dice a Solace exactamente qué está haciendo, incluso cuando te pide permiso, y aprende a usar el comando `solace`. OpenCode recibe la skill. Tu configuración se conserva y se guarda una copia antes del primer cambio. Para Codex, después de activarlo, ábrelo y escribe `/hooks` una vez para aprobarlo.
- **Continuar en otro CLI (⇄):** cuando un agente se acerca a su límite de uso o de contexto, el botón ⇄ junto a él se resalta. Escribe una nota de dónde quedó, y el CLI que elijas arranca a su lado en la misma carpeta y sigue desde esa nota.
- **Verificación automática en Solace Tasks:** antes de dar una tarea por terminada, Solace corre los tests, el lint y el typecheck del proyecto en su carpeta. Si algo falla, el agente recibe el error para corregirlo. El tablero muestra ✓ o ✗.
- **Aviso de choques:** si dos tareas en paralelo tocan los mismos archivos, Solace te avisa a tiempo y sugiere en qué orden fusionarlas.
- **Ayuda (F1):** una guía paso a paso de todo Solace, en español e inglés, con frases de ejemplo para pedirle cosas a tu agente. Se abre sola la primera vez.
- **Nueve temas nuevos:** Catppuccin, Rosé Pine, Tokyo Night, Kanagawa, Everforest, Flexoki, GitHub, Nord y Dracula.
- **Sonido de aviso** cuando un agente te necesita (y, si quieres, también cuando termina), con control de volumen.
- **Nuevo logo:** el monograma SL en blanco y negro con relieve.

**Correcciones**

- El anillo de contexto de Claude ya no marca 0 % después de `/compact`: muestra "—" hasta la siguiente respuesta, o el valor real al momento si escribes `/context`.
- Discord muestra el logo nuevo.
- OpenCode ya recibe su primer mensaje cuando lo abre otro agente o una tarea.

**Nota:** Windows puede seguir mostrando el ícono anterior en la barra de tareas hasta que reinicies el equipo.

## 1.0.0 — 2026-11-27

**Novedades**

- **Contexto de cada agente:** un anillo junto a cada agente muestra cuánto contexto lleva usado y su límite (Claude Code, Codex y OpenCode). Las sesiones activas aparecen también en el medidor de uso; un clic te lleva a su panel.
- **Abre cualquier CLI desde "+":** la flecha junto al botón "+" lista los agentes instalados (Claude Code, Codex, Antigravity CLI, OpenCode…) y abre una pestaña con el que elijas.
- **Antigravity CLI** reemplaza a Gemini CLI.
- **Revisión cruzada en Solace Tasks:** después de repartir tareas en paralelo, los agentes pueden revisar la rama de otro (por ejemplo, Codex revisa lo de Claude) y corregir lo que encuentren.
- **Shift+Enter** inserta un salto de línea en Claude Code, Codex y OpenCode.
- **Imágenes en Cambios:** vista Antes / Después.
- **Clic derecho en la terminal:** copia lo seleccionado o pega; se quitó el menú del navegador.
- **Pantalla de error y registros:** si la interfaz falla, puedes recargarla sin perder tus terminales. _Ajustes > Acerca de > Abrir carpeta de registros._

**Seguridad**

- Cada terminal tiene un token propio para el CLI `solace`: los agentes de una tarea solo pueden informar su resultado y nadie escribe en tus terminales sin permiso.
- Los worktrees de las tareas no pueden salir de la carpeta del repositorio, y abrir archivos ya no sigue enlaces fuera del espacio.

**Instalador**

- Refresca el ícono de Windows al instalar.
- Al desinstalar quita de `~/.claude` los hooks, la status line y la skill de Solace, y restaura tu status line.

**Actualización:** si tienes la 0.0.3 o posterior en Windows o macOS, o el AppImage en Linux, Solace la descargará sola y te ofrecerá "Reiniciar para actualizar", o búscala en _Ajustes > Acerca de_. El `.deb` se actualiza a mano.

## 0.0.17 — 2026-11-27

**Novedades**

- **Nuevo logo:** Solace estrena ícono, un sol con el prompt de la terminal. Lo verás en la barra de tareas, el instalador, la barra lateral y Discord.

**Nota:** Windows puede seguir mostrando el ícono anterior en la barra de tareas hasta que reinicies el equipo.

## 0.0.16 — 2026-11-27

**Novedades**

- **Actividad en Discord activada por defecto:** con Discord abierto, tus amigos ven qué agente usas, por ejemplo "Programando con Claude Code", con el ícono de Solace y el del agente. Nunca se envían nombres de carpetas ni proyectos. Puedes desactivarla en _Ajustes > General > Discord_.
- **Buscar actualizaciones:** en _Ajustes > Acerca de_ hay un botón para buscar una versión nueva al momento.

**Consejo:** si Discord muestra solo "Jugando Solace" sin detalles, quita Solace de _Ajustes de Discord > Juegos registrados_.

## 0.0.15 — 2026-11-27

**Novedades**

- **Estado de Discord en Ajustes:** debajo de _Mostrar actividad en Discord_ ves si la actividad está visible, si Discord no está abierto o si la rechazó.

**Consejo:** si Discord muestra solo "Jugando Solace" sin detalles, quita Solace de _Ajustes de Discord > Juegos registrados_.

## 0.0.14 — 2026-11-27

**Novedades**

- **Actividad en Discord:** activa _Ajustes > General > Mostrar actividad en Discord_ y tus amigos verán qué agente usas, por ejemplo "Programando con Claude Code", con el ícono de Solace y el del agente. Nunca se envían nombres de carpetas ni de proyectos. Está desactivado por defecto y necesita Discord abierto.

## 0.0.13 — 2026-11-27

Solace ahora reparte trabajo en paralelo, muestra tu uso de Claude y Codex, y abre archivos sin salir de la app.

**Novedades**

- **Tareas en paralelo (Solace Tasks):** dile a Claude Code "tengo estas 4 tareas" y las reparte entre varios agentes. Cada uno trabaja en su propio git worktree y rama, revisa primero las skills que tienes y te sugiere otras de skills.sh sin instalarlas. Al terminar hace commit y deja un resumen. Un tablero en la barra lateral muestra el progreso. También funciona desde Codex y otros CLIs.
- **Medidor de uso:** junto a Files y Changes ves tu uso de Claude (5 horas y semanal) con cuenta atrás hasta el reinicio, los límites de Codex y los tokens de hoy. Requiere la integración con Claude Code activada (Ajustes > Agentes), que ahora también envuelve tu status line sin perderla.
- **Visor de archivos:** un clic en un archivo del panel Files lo abre ahí mismo. Markdown renderizado, código con resaltado y números de línea, e imágenes.
- **Personalización:** color de acento, fuentes de interfaz y de código, editor de tema con exportar e importar, CSS propio (con confirmación y el atajo Ctrl+Alt+Shift+Backspace para deshacerlo) y velocidad de animación.
- **Página Diffs en Ajustes:** vista unificada o dividida, colores rojo/verde o azul/naranja, ajuste de línea e ignorar espacios.
- **Interfaz:** el panel derecho ya no repite pestañas, la sección Agentes empieza a media altura y los espacios usan un punto de color en vez de la letra.

## 0.0.12 — 2026-11-26

Solace estrena una interfaz renovada.

**Novedades**

- **Temas claros y oscuros:** cada tema (Solace, Graphite, Grove y Ember) tiene ahora variante clara y oscura, y puedes elegir el modo Sistema, Claro u Oscuro. Si usabas Daylight, pasas a Solace en modo claro.
- **Ajustes rediseñados:** navegación por secciones, búsqueda (tecla `/`), vista previa de los temas y botón para restaurar los valores por defecto. Nuevos controles para el tamaño de la interfaz, el contraste y la opacidad del vidrio.
- **Panel de Archivos y Cambios más amplio:** pestañas propias, íconos a color por tipo de archivo, colores según el estado de git y un botón para ampliar el panel.
- **Diffs con resaltado de sintaxis:** números de línea y vista unificada o dividida.
- **Barra lateral redimensionable**, pestañas más claras y una paleta de comandos agrupada con íconos y atajos.
- Tipografía algo más grande y consistente en toda la app.

## 0.0.11 — 2026-11-26

Solace llega a macOS y Linux.

**Novedades**

- **macOS (Apple Silicon) y Linux:** descarga el `.dmg` para Mac, o el `.AppImage` o el `.deb` para Linux. Es la primera versión para estas plataformas: si algo falla, abre un issue con tu sistema.
- **Reiniciar un panel:** cuando el shell termina, el panel lo indica y Enter abre uno nuevo en el mismo sitio.
- **Divisiones con el teclado:** Alt+Shift+flechas mueve la división más cercana.
- **Archivos renombrados:** el panel Cambios muestra lo que cambió respecto al original, en vez del archivo entero como nuevo.

**Seguridad**

- Abrir el panel Cambios en un repositorio descargado ya no ejecuta los filtros de git que ese repositorio define.

**Notas**

- En macOS la app no está notarizada: la primera vez ábrela con clic derecho > Abrir, o ejecuta `xattr -dr com.apple.quarantine /Applications/Solace.app`.
- El `.deb` no se actualiza solo; el AppImage, el Mac y Windows sí.
- Los atajos usan Ctrl también en macOS.

## 0.0.10 — 2026-11-26

Agentes también dentro de WSL.

**Novedades**

- **Detección en WSL (experimental):** si abres WSL en un panel y lanzas Claude Code, Codex, Gemini u otro agente dentro de Linux, Solace ahora lo reconoce y muestra su estado igual que en Windows, también los instalados con npm.
- Comandos como `wsl --shutdown` o `wsl -l` ya no se confunden con una sesión.

Si algo no se detecta bien dentro de WSL, abre un issue con la distribución y el agente que usas.

## 0.0.9 — 2026-11-26

Terminal más fiel.

**Novedades**

- **ConPTY actualizada:** Solace incluye la ConPTY 1.24 de Microsoft, la capa que conecta la terminal con la shell, en lugar de usar la versión más antigua que trae Windows. Menos fallos al dibujar y mejor soporte de las aplicaciones de terminal modernas.
- Los agentes que Solace abre sin mostrar arrancan al instante.
- **Seguridad:** Solace ya no carga bibliotecas desde el `PATH`.

Si notas algún problema en la terminal, puedes volver a la ConPTY de Windows definiendo la variable de entorno `SOLACE_WINDOWS_CONPTY=system`.

## 0.0.8 — 2026-11-26

Integración con Claude Code.

**Novedades**

- **Estado exacto de Claude Code:** activa _Ajustes › Agentes › Integración con Claude Code_ y Claude le dirá a Solace cuándo trabaja, cuándo te necesita y cuándo termina, en lugar de que Solace lo deduzca de la pantalla. Los avisos llegan antes y sin falsos positivos.
- La integración también instala el skill que enseña a Claude a usar el comando `solace` para abrir paneles y coordinar otros agentes.
- Tus hooks y ajustes de Claude Code se conservan, y antes del primer cambio se guarda una copia de `settings.json`. Fuera de Solace, los hooks no hacen nada.

## 0.0.7 — 2026-11-25

Notificaciones de agentes y preparación de la firma de código.

**Novedades**

- **Notificaciones:** Solace te avisa cuando un agente que no estás mirando te necesita (un permiso o una pregunta) o termina una tarea. Si te necesita, el botón de la barra de tareas parpadea hasta que vuelvas. Funciona aunque Solace esté minimizado, y se activa o desactiva en Ajustes.
- **Privacidad:** en Ajustes › Acerca de puedes desactivar la búsqueda de actualizaciones, la única conexión que Solace hace por su cuenta.
- El CLI `solace` muestra producto y versión en sus propiedades de Windows.

## 0.0.6 — release no

## 0.0.5 — 2026-11-25

Ajustes, temas y personalización.

**Novedades**

- **Ajustes** (Ctrl+, o el botón _Settings_ abajo a la izquierda).
- **Temas:** Solace, Graphite, Grove, Ember y Daylight (claro). Se aplican al instante a la interfaz y a todas las terminales.
- **Importar temas de VS Code:** pega el JSON del tema y listo.
- **Terminal:** fuente (incluida una propia), tamaño, interlineado y estilo de cursor.
- **Shell para terminales nuevas:** PowerShell, cmd, Git Bash o WSL.
- **Idioma:** automático, español o inglés.

## 0.0.4 — 2026-11-25

Paneles de archivos y cambios, y la primera actualización automática.

**Novedades**

- **Panel Archivos** (Ctrl+Shift+B o el botón _Files_): árbol del proyecto que carga cada carpeta al abrirla, con lo ignorado por git atenuado. Doble clic abre documentos y código; los ejecutables solo se muestran en el Explorador.
- **Panel Cambios** (Ctrl+Shift+G o el botón _Changes_): archivos modificados con líneas añadidas y quitadas, conflictos marcados y vista del diff con colores.
- Ambos se actualizan solos al guardar archivos, hacer commit o cambiar de rama.
- git se ejecuta sin confiar en la configuración del repositorio abierto, para que una carpeta descargada no pueda ejecutar programas al abrirla.

## 0.0.3 — 2026-11-25

Solace ya entiende a tus agentes y les permite trabajar en equipo.

**Novedades**

- **Detección de agentes:** reconoce Claude Code, Codex, Gemini CLI, Qwen Code, Kimi Code, OpenCode, Copilot, Cursor Agent y Amp en cada panel, y muestra si están trabajando, si te necesitan (un permiso o una pregunta) o si terminaron mientras mirabas otra cosa.
- **Orquestación:** desde cualquier terminal de Solace, el comando `solace` permite que un agente abra paneles, lance otros agentes, les envíe tareas y lea sus respuestas (`solace agent start`, `solace agent prompt --wait`, …). Instala la guía para Claude Code con `solace skill install`.
- **Actualizaciones automáticas:** a partir de esta versión Solace descarga las nuevas versiones en segundo plano y te ofrece "Reiniciar para actualizar" en la barra de estado. Nunca reinicia por su cuenta.
- Más robusto: recargar la interfaz conserva la pantalla de los agentes y Ctrl+C funciona siempre.

**Instalación:** descarga `Solace_0.0.3_x64-setup.exe`. Si tienes la 0.0.2, instala esta encima una vez; desde aquí las actualizaciones llegan solas. El instalador aún no está firmado con certificado, así que SmartScreen puede pedir confirmación ("Más información" → "Ejecutar de todas formas").

## 0.0.2 — 2026-11-25

Primera versión usable de Solace como terminal.

**Novedades**

- Terminales reales (PowerShell) sobre ConPTY con xterm.js y renderizado WebGL.
- Espacios por carpeta, con la rama git visible.
- Pestañas y divisiones redimensionables; la sesión se guarda y se restaura al reabrir.
- Paleta de comandos (Ctrl+Shift+P) y atajos: Ctrl+Shift+O abrir carpeta, Ctrl+Shift+T nueva terminal, Ctrl+Shift+D / Ctrl+Shift+E dividir, Ctrl+Shift+W cerrar.
- Interfaz en español e inglés según el idioma del sistema.

**Instalación:** descarga `Solace_0.0.2_x64-setup.exe` (recomendado) o el `.msi`. El instalador aún no está firmado, así que Windows SmartScreen puede pedir confirmación ("Más información" → "Ejecutar de todas formas").

Versión temprana: todavía no detecta agentes (llega en la próxima versión).

## 0.0.1 — Download `
