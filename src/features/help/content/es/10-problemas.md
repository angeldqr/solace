# Problemas comunes

**Un agente aparece como "Trabajando" pero está esperando.** Activa su integración en _Ajustes > Agentes_. Sin ella, Solace adivina el estado mirando la pantalla.

**Codex no informa su estado.** Abre Codex y escribe `/hooks` para aprobar los hooks de Solace.

**El anillo de contexto muestra —.** Pasa justo después de `/compact`: se actualiza con la próxima respuesta, o al momento si escribes `/context`.

**Una tarea queda en "Te necesita".** Su agente espera tu respuesta (casi siempre _confiar en la carpeta_ o un permiso). Haz clic en la tarea, responde en su panel y seguirá sola.

**"Fallaron las comprobaciones".** El agente recibió el error y debería corregirlo. Si las comprobaciones de tu proyecto no aplican, ajústalas en `.solace/checks.toml`.

**No se puede limpiar un lote.** Solace se niega mientras alguna tarea sigue trabajando o tiene cambios sin commit, para no perder trabajo. Las ramas siempre se conservan. Si dice que algo sigue usando los archivos de una tarea, cierra el editor, la terminal o el servidor que tengas abierto en esa carpeta y vuelve a limpiar.

**Quedan worktrees de un lote tras reiniciar Solace.** Ejecuta `solace tasks clean --orphans`: borra los worktrees de `.solace/worktrees` que no son de ningún lote activo y conserva las ramas. Si alguno está ocupado, te lo indica.

**Discord no muestra nada.** Discord debe estar abierto y la opción activa en _Ajustes > General_. Ahí mismo ves si Solace está conectado.

**Algo falló en la interfaz.** Pulsa _Recargar_: tus terminales siguen vivas. Los registros están en _Ajustes > Acerca de > Abrir carpeta de registros_.
